use gw_core::Value;
use gw_expr::Template;
use std::collections::HashMap;

fn render(t: &str, pairs: &[(&str, &str)]) -> String {
    let v: HashMap<String, Value> = pairs
        .iter()
        .map(|(k, v)| (k.to_string(), Value::from(*v)))
        .collect();
    Template::parse(t).unwrap().render(&v)
}

#[test]
fn variables_and_defaults() {
    assert_eq!(
        render(
            "You entered an invalid username: {user.name}",
            &[("user.name", "jdoe")]
        ),
        "You entered an invalid username: jdoe"
    );
    assert_eq!(
        render("id = {request.header.id:Unknown}", &[]),
        "id = Unknown"
    );
    assert_eq!(render("id = {request.header.id}", &[]), "id = ");
    assert!(Template::parse("plain").unwrap().is_literal());
}

#[test]
fn json_braces_stay_literal() {
    assert_eq!(
        render(r#"{"name": "{n}", "nested": {"a": 1}}"#, &[("n", "x")]),
        r#"{"name": "x", "nested": {"a": 1}}"#
    );
    assert_eq!(render("{ spaced }", &[]), "{ spaced }");
}

#[test]
fn functions() {
    let v = [("foo", "FooBar"), ("b", "abc"), ("enc", "aGVsbG8sIHdvcmxk")];
    assert_eq!(render("{toLowerCase(foo)}", &v), "foobar");
    assert_eq!(render("{toUpperCase('x y')}", &v), "X Y");
    assert_eq!(render("{encodeBase64(b)}", &v), "YWJj");
    assert_eq!(render("{decodeBase64(enc)}", &v), "hello, world");
    assert_eq!(render("{substring(foo,1,3)}", &v), "oo");
    assert_eq!(render("{substring(foo,3)}", &v), "Bar");
    assert_eq!(render("{replaceAll(foo,'[A-Z]','_')}", &v), "_oo_ar");
    assert_eq!(render("{replaceFirst(foo,'o','0')}", &v), "F0oBar");
    assert_eq!(
        render("{sha256Hex(b)}", &v),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
    assert_eq!(
        render("{md5Hex(b)}", &v),
        "900150983cd24fb0d6963f7d28e17f72"
    );
    assert_eq!(
        render("{sha1Base64(b)}", &v),
        "qZk+NkcGgWq6PiVxeFDCbJzQ2J0="
    );
    assert_eq!(
        render(r#"{escapeJSON(q)}"#, &[("q", r#"say "hi""#)]),
        r#"say \"hi\""#
    );
    assert_eq!(render("{createUuid()}", &v).len(), 36);
    assert!(render("{randomLong(5,10)}", &v).parse::<i64>().unwrap() < 10);
}

#[test]
fn unknown_function_is_an_error() {
    assert!(Template::parse("{nope(x)}").is_err());
    // Spaces make it literal text rather than a function call.
    assert_eq!(render("{toLowerCase( foo )}", &[]), "{toLowerCase( foo )}");
}
