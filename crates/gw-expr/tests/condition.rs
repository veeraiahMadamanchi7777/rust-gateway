use gw_core::Value;
use gw_expr::Condition;
use std::collections::HashMap;

fn vars(pairs: &[(&str, Value)]) -> HashMap<String, Value> {
    pairs
        .iter()
        .map(|(k, v)| (k.to_string(), v.clone()))
        .collect()
}

fn check(cond: &str, v: &HashMap<String, Value>) -> bool {
    Condition::parse(cond)
        .unwrap_or_else(|e| panic!("{e}"))
        .evaluate(v)
}

#[test]
fn examples_from_the_reference() {
    let v = vars(&[
        ("request.verb", "GET".into()),
        ("proxy.pathsuffix", "/statuses".into()),
        ("request.path", "/statuses/123/detail".into()),
        ("request.header.accept", "application/json".into()),
        ("response.status.code", Value::Int(503)),
        ("flow.cachehit", Value::Bool(true)),
    ]);
    assert!(check(r#"request.verb = "GET""#, &v));
    assert!(check(r#"request.verb="GET""#, &v));
    assert!(check(
        r#"(proxy.pathsuffix MatchesPath "/statuses") and (request.verb = "GET")"#,
        &v
    ));
    assert!(check(r#"request.header.accept = "application/json""#, &v));
    assert!(check(
        "(response.status.code = 503) or (response.status.code = 400)",
        &v
    ));
    assert!(check(r#"request.path ~ "/statuses/**""#, &v));
    assert!(check("flow.cachehit is true", &v));
    assert!(check("request.header.host is null", &v));
    assert!(!check("request.header.X-DoNothing != null", &v));
}

#[test]
fn operand_adaptation() {
    let v = vars(&[
        ("response.status.code", Value::Int(404)),
        ("s", "404".into()),
    ]);
    assert!(check(r#"response.status.code = "404""#, &v));
    assert!(check("response.status.code = 404", &v));
    assert!(check("s = 404", &v));
    assert!(check(
        "response.status.code >= 400 and response.status.code < 500",
        &v
    ));
    assert!(check("response.status.code GreaterThan 399.5f", &v));
    assert!(!check("response.status.code LesserThanOrEquals 403", &v));
}

#[test]
fn string_operators() {
    let v = vars(&[("h", "Bearer abc".into()), ("verb", "get".into())]);
    assert!(check(r#"h =| "Bearer ""#, &v));
    assert!(check(r#"h StartsWith "Bearer""#, &v));
    assert!(!check(r#"verb = "GET""#, &v));
    assert!(check(r#"verb := "GET""#, &v));
    assert!(check(r#"verb EqualsCaseInsensitive "GET""#, &v));
    assert!(check(r#"h ~~ "Bearer [a-c]+""#, &v));
    assert!(
        !check(r#"h JavaRegex "Bearer""#, &v),
        "JavaRegex matches the whole value"
    );
    assert!(check(r#"h Matches "Bearer*""#, &v));
    assert!(check(r#"h Like "*abc""#, &v));
    assert!(check(r#"not (verb = "post")"#, &v));
    assert!(check(r#"!(verb = "post")"#, &v));
}

#[test]
fn path_expressions() {
    let m =
        |pat: &str, path: &str| check(&format!(r#"p ~/ "{pat}""#), &vars(&[("p", path.into())]));
    assert!(m("/*/a/", "/x/a/"));
    assert!(m("/*/a/*", "/x/a/b"));
    assert!(!m("/*/a/*", "/x/a/b/c"));
    assert!(m("/*/a/**", "/x/a/b/c/d"));
    assert!(m("/*/a/{reader}/feed/", "/y/a/foo/feed/"));
    assert!(m("/a/**/feed/**", "/a/b/feed/rss/1234"));
    assert!(m("/%{user%}", "/{user}"));
    assert!(!m("/%{user%}", "/user"));
    assert!(!m("/reports", "/reports/1"));
}

#[test]
fn null_operand_table() {
    let v = vars(&[("set", "x".into())]);
    // (operator, LHS null, RHS null, both null)
    let table = [
        ("=", false, false, true),
        (":=", false, false, true),
        ("=|", false, false, false),
        ("!=", true, true, false),
        (">", true, false, false),
        (">=", false, true, true),
        ("<", true, false, false),
        ("<=", true, false, true),
        ("~", false, false, false),
        ("~~", false, false, false),
        ("~/", false, false, false),
    ];
    for (op, lhs_null, rhs_null, both) in table {
        assert_eq!(
            check(&format!("unset {op} set"), &v),
            lhs_null,
            "{op} with LHS null"
        );
        assert_eq!(
            check(&format!("set {op} unset"), &v),
            rhs_null,
            "{op} with RHS null"
        );
        assert_eq!(
            check(&format!("unset {op} unset2"), &v),
            both,
            "{op} with both null"
        );
    }
}

#[test]
fn or_binds_tighter_than_and() {
    // A && B || C && D  is  A && (B || C) && D
    let v = vars(&[
        ("a", true.into()),
        ("b", false.into()),
        ("c", true.into()),
        ("d", false.into()),
    ]);
    assert!(!check("a && b || c && d", &v));
    assert!(check("(a && b) || (c && a)", &v));
    assert!(check("a and b Or c", &v));
}

#[test]
fn quoted_variable_names_and_errors() {
    let v = vars(&[("request.header.help!me", "1".into())]);
    assert!(check("'request.header.help!me' = 1", &v));
    assert!(Condition::parse("").is_err());
    assert!(Condition::parse("a = ").is_err());
    assert!(Condition::parse("(a = 1").is_err());
    assert!(Condition::parse(r#"a ~~ "(""#).is_err());
    assert!(Condition::parse("a = 1 b").is_err());
}
