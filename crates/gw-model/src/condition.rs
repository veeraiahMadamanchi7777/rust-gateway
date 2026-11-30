//! The Apigee condition language.
//!
//! Follows the Apigee conditions reference: symbol and word operators, the
//! null-operand table, operand type adaptation, and glob / regex / path
//! pattern matching. As documented for conditional flows, `||` binds tighter
//! than `&&`, so `A && B || C && D` is `A && (B || C) && D`.

use crate::value::{Value, Variables};
use regex::Regex;
use std::cmp::Ordering;

#[derive(Debug, thiserror::Error, PartialEq)]
#[error("invalid condition `{source_text}`: {message}")]
pub struct ConditionError {
    pub source_text: String,
    pub message: String,
}

/// A parsed condition.
#[derive(Debug, Clone)]
pub struct Condition {
    source: String,
    expr: Expr,
}

impl PartialEq for Condition {
    fn eq(&self, other: &Self) -> bool {
        self.source == other.source
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Op {
    Eq,
    Ne,
    EqIgnoreCase,
    Gt,
    Ge,
    Lt,
    Le,
    Matches,
    JavaRegex,
    MatchesPath,
    StartsWith,
}

#[derive(Debug, Clone)]
enum Operand {
    Var(String),
    Lit(Value),
}

#[derive(Debug, Clone)]
enum Expr {
    And(Box<Expr>, Box<Expr>),
    Or(Box<Expr>, Box<Expr>),
    Not(Box<Expr>),
    /// The regex is compiled at parse time when the right side is a literal.
    Cmp(Operand, Op, Operand, Option<Regex>),
    Truthy(Operand),
}

#[derive(Debug, Clone, PartialEq)]
enum Tok {
    LParen,
    RParen,
    And,
    Or,
    Not,
    Op(Op),
    Str(String),
    Lit(Value),
    Var(String),
}

impl Condition {
    pub fn parse(source: &str) -> Result<Condition, ConditionError> {
        let err = |message: String| ConditionError { source_text: source.to_string(), message };
        let toks = tokenize(source).map_err(&err)?;
        if toks.is_empty() {
            return Err(err("empty condition".into()));
        }
        let mut p = Parser { toks, pos: 0 };
        let expr = p.and_expr().map_err(&err)?;
        if p.pos != p.toks.len() {
            return Err(err(format!("unexpected token {:?}", p.toks[p.pos])));
        }
        Ok(Condition { source: source.trim().to_string(), expr })
    }

    pub fn source(&self) -> &str {
        &self.source
    }

    pub fn evaluate(&self, vars: &dyn Variables) -> bool {
        eval(&self.expr, vars)
    }
}

fn tokenize(src: &str) -> Result<Vec<Tok>, String> {
    let chars: Vec<char> = src.chars().collect();
    let mut i = 0;
    let mut out = Vec::new();
    const SYMBOLS: &[(&str, Tok)] = &[
        ("~~", Tok::Op(Op::JavaRegex)),
        ("~/", Tok::Op(Op::MatchesPath)),
        (":=", Tok::Op(Op::EqIgnoreCase)),
        ("=|", Tok::Op(Op::StartsWith)),
        ("==", Tok::Op(Op::Eq)),
        ("!=", Tok::Op(Op::Ne)),
        (">=", Tok::Op(Op::Ge)),
        ("<=", Tok::Op(Op::Le)),
        ("&&", Tok::And),
        ("||", Tok::Or),
        ("=", Tok::Op(Op::Eq)),
        (">", Tok::Op(Op::Gt)),
        ("<", Tok::Op(Op::Lt)),
        ("~", Tok::Op(Op::Matches)),
        ("!", Tok::Not),
    ];
    'outer: while i < chars.len() {
        let c = chars[i];
        if c.is_whitespace() {
            i += 1;
            continue;
        }
        if c == '(' {
            out.push(Tok::LParen);
            i += 1;
            continue;
        }
        if c == ')' {
            out.push(Tok::RParen);
            i += 1;
            continue;
        }
        if c == '"' || c == '\'' {
            let mut s = String::new();
            i += 1;
            loop {
                match chars.get(i) {
                    None => return Err("unterminated quoted string".into()),
                    Some('\\') if chars.get(i + 1) == Some(&c) => {
                        s.push(c);
                        i += 2;
                    }
                    Some(&ch) if ch == c => {
                        i += 1;
                        break;
                    }
                    Some(&ch) => {
                        s.push(ch);
                        i += 1;
                    }
                }
            }
            // Single quotes enclose a variable name that contains operator characters.
            out.push(if c == '"' { Tok::Str(s) } else { Tok::Var(s) });
            continue;
        }
        for (sym, tok) in SYMBOLS {
            let n = sym.chars().count();
            if chars[i..].iter().take(n).copied().eq(sym.chars()) {
                out.push(tok.clone());
                i += n;
                continue 'outer;
            }
        }
        let start = i;
        while i < chars.len() && !chars[i].is_whitespace() && !"()=!<>~&|\"':".contains(chars[i]) {
            i += 1;
        }
        if i == start {
            return Err(format!("unexpected character `{c}`"));
        }
        let word: String = chars[start..i].iter().collect();
        out.push(classify(&word));
    }
    Ok(out)
}

fn classify(word: &str) -> Tok {
    match word.to_ascii_lowercase().as_str() {
        "and" => Tok::And,
        "or" => Tok::Or,
        "not" => Tok::Not,
        "equals" | "is" => Tok::Op(Op::Eq),
        "notequals" | "isnot" => Tok::Op(Op::Ne),
        "equalscaseinsensitive" => Tok::Op(Op::EqIgnoreCase),
        "greaterthan" => Tok::Op(Op::Gt),
        "greaterthanorequals" => Tok::Op(Op::Ge),
        "lesserthan" => Tok::Op(Op::Lt),
        "lesserthanorequals" => Tok::Op(Op::Le),
        "javaregex" => Tok::Op(Op::JavaRegex),
        "matches" | "like" => Tok::Op(Op::Matches),
        "matchespath" | "likepath" => Tok::Op(Op::MatchesPath),
        "startswith" => Tok::Op(Op::StartsWith),
        "null" => Tok::Lit(Value::Null),
        "true" => Tok::Lit(Value::Bool(true)),
        "false" => Tok::Lit(Value::Bool(false)),
        _ => number(word).map(Tok::Lit).unwrap_or_else(|| Tok::Var(word.to_string())),
    }
}

/// Integer unless it has a decimal point or an `f`/`d` suffix; `l` marks a long.
fn number(word: &str) -> Option<Value> {
    let first = word.chars().next()?;
    if !(first.is_ascii_digit() || first == '-' || first == '+') {
        return None;
    }
    let (body, suffix) = match word.chars().last()? {
        s @ ('f' | 'F' | 'd' | 'D' | 'l' | 'L') => (&word[..word.len() - 1], Some(s.to_ascii_lowercase())),
        _ => (word, None),
    };
    match suffix {
        Some('f') | Some('d') => body.parse().ok().map(Value::Float),
        Some(_) => body.parse().ok().map(Value::Int),
        None => body.parse().ok().map(Value::Int).or_else(|| body.parse().ok().map(Value::Float)),
    }
}

struct Parser {
    toks: Vec<Tok>,
    pos: usize,
}

impl Parser {
    fn peek(&self) -> Option<&Tok> {
        self.toks.get(self.pos)
    }

    // and_expr := or_expr (AND or_expr)*      -- AND binds loosest
    fn and_expr(&mut self) -> Result<Expr, String> {
        let mut left = self.or_expr()?;
        while self.peek() == Some(&Tok::And) {
            self.pos += 1;
            let right = self.or_expr()?;
            left = Expr::And(Box::new(left), Box::new(right));
        }
        Ok(left)
    }

    // or_expr := unary (OR unary)*
    fn or_expr(&mut self) -> Result<Expr, String> {
        let mut left = self.unary()?;
        while self.peek() == Some(&Tok::Or) {
            self.pos += 1;
            let right = self.unary()?;
            left = Expr::Or(Box::new(left), Box::new(right));
        }
        Ok(left)
    }

    fn unary(&mut self) -> Result<Expr, String> {
        match self.peek() {
            Some(Tok::Not) => {
                self.pos += 1;
                Ok(Expr::Not(Box::new(self.unary()?)))
            }
            Some(Tok::LParen) => {
                self.pos += 1;
                let e = self.and_expr()?;
                if self.peek() != Some(&Tok::RParen) {
                    return Err("missing `)`".into());
                }
                self.pos += 1;
                Ok(e)
            }
            _ => self.comparison(),
        }
    }

    fn operand(&mut self) -> Result<Operand, String> {
        let tok = self.toks.get(self.pos).cloned();
        self.pos += 1;
        match tok {
            Some(Tok::Str(s)) => Ok(Operand::Lit(Value::Str(s))),
            Some(Tok::Lit(v)) => Ok(Operand::Lit(v)),
            Some(Tok::Var(v)) => Ok(Operand::Var(v)),
            Some(t) => Err(format!("expected a variable or literal, found {t:?}")),
            None => Err("unexpected end of condition".into()),
        }
    }

    fn comparison(&mut self) -> Result<Expr, String> {
        let left = self.operand()?;
        let op = match self.peek() {
            Some(Tok::Op(op)) => *op,
            _ => return Ok(Expr::Truthy(left)),
        };
        self.pos += 1;
        let right = self.operand()?;
        let compiled = match (&right, op) {
            (Operand::Lit(v), Op::Matches | Op::JavaRegex | Op::MatchesPath) if !v.is_null() => {
                Some(compile(op, &v.to_string())?)
            }
            _ => None,
        };
        Ok(Expr::Cmp(left, op, right, compiled))
    }
}

fn compile(op: Op, pattern: &str) -> Result<Regex, String> {
    let body = match op {
        Op::JavaRegex => pattern.to_string(),
        Op::Matches => glob_to_regex(pattern),
        Op::MatchesPath => path_to_regex(pattern),
        _ => unreachable!("not a pattern operator"),
    };
    // Java's `matches()` tests the whole input, so anchor both ends.
    Regex::new(&format!("^(?:{body})$")).map_err(|e| format!("bad pattern `{pattern}`: {e}"))
}

/// Glob pattern for `Matches`: `*` is any run of characters, `%` escapes.
fn glob_to_regex(p: &str) -> String {
    let mut out = String::new();
    let mut chars = p.chars();
    while let Some(c) = chars.next() {
        match c {
            '*' => out.push_str(".*"),
            '%' => match chars.next() {
                Some(n) => out.push_str(&regex::escape(&n.to_string())),
                None => out.push('%'),
            },
            c => out.push_str(&regex::escape(&c.to_string())),
        }
    }
    out
}

/// Path expression for `MatchesPath`: `*` and `{name}` match one path
/// element, `**` matches any number of levels, `%` escapes.
pub(crate) fn path_to_regex(p: &str) -> String {
    let chars: Vec<char> = p.chars().collect();
    let mut out = String::new();
    let mut i = 0;
    while i < chars.len() {
        match chars[i] {
            '*' if chars.get(i + 1) == Some(&'*') => {
                out.push_str(".*");
                i += 2;
            }
            '*' => {
                out.push_str("[^/]+");
                i += 1;
            }
            '{' => match chars[i..].iter().position(|&c| c == '}') {
                Some(end) => {
                    out.push_str("[^/]+");
                    i += end + 1;
                }
                None => {
                    out.push_str("\\{");
                    i += 1;
                }
            },
            '%' if i + 1 < chars.len() => {
                out.push_str(&regex::escape(&chars[i + 1].to_string()));
                i += 2;
            }
            c => {
                out.push_str(&regex::escape(&c.to_string()));
                i += 1;
            }
        }
    }
    out
}

fn resolve(o: &Operand, vars: &dyn Variables) -> Value {
    match o {
        Operand::Lit(v) => v.clone(),
        Operand::Var(name) => vars.get(name).unwrap_or(Value::Null),
    }
}

fn eval(e: &Expr, vars: &dyn Variables) -> bool {
    match e {
        Expr::And(a, b) => eval(a, vars) && eval(b, vars),
        Expr::Or(a, b) => eval(a, vars) || eval(b, vars),
        Expr::Not(a) => !eval(a, vars),
        Expr::Truthy(o) => resolve(o, vars).as_bool().unwrap_or(false),
        Expr::Cmp(l, op, r, compiled) => {
            let (l, r) = (resolve(l, vars), resolve(r, vars));
            compare(&l, *op, &r, compiled.as_ref())
        }
    }
}

fn compare(l: &Value, op: Op, r: &Value, compiled: Option<&Regex>) -> bool {
    // Null-operand table from the conditions reference.
    match (l.is_null(), r.is_null()) {
        (true, true) => return matches!(op, Op::Eq | Op::EqIgnoreCase | Op::Ge | Op::Le),
        (true, false) => return matches!(op, Op::Ne | Op::Gt | Op::Lt | Op::Le),
        (false, true) => return matches!(op, Op::Ne | Op::Ge),
        (false, false) => {}
    }
    match op {
        Op::Eq => equal(l, r),
        Op::Ne => !equal(l, r),
        Op::EqIgnoreCase => l.to_string().eq_ignore_ascii_case(&r.to_string()),
        Op::Gt => order(l, r) == Ordering::Greater,
        Op::Ge => order(l, r) != Ordering::Less,
        Op::Lt => order(l, r) == Ordering::Less,
        Op::Le => order(l, r) != Ordering::Greater,
        Op::StartsWith => l.to_string().starts_with(&r.to_string()),
        Op::Matches | Op::JavaRegex | Op::MatchesPath => {
            let text = l.to_string();
            match compiled {
                Some(re) => re.is_match(&text),
                // Pattern came from a variable; an invalid pattern matches nothing.
                None => compile(op, &r.to_string()).map(|re| re.is_match(&text)).unwrap_or(false),
            }
        }
    }
}

fn equal(l: &Value, r: &Value) -> bool {
    if matches!(l, Value::Bool(_)) || matches!(r, Value::Bool(_)) {
        return matches!((l.as_bool(), r.as_bool()), (Some(a), Some(b)) if a == b);
    }
    if l.is_number() || r.is_number() {
        if let (Some(a), Some(b)) = (l.as_f64(), r.as_f64()) {
            return a == b;
        }
    }
    l.to_string() == r.to_string()
}

fn order(l: &Value, r: &Value) -> Ordering {
    if let (Some(a), Some(b)) = (l.as_f64(), r.as_f64()) {
        return a.partial_cmp(&b).unwrap_or(Ordering::Equal);
    }
    l.to_string().cmp(&r.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    fn vars(pairs: &[(&str, Value)]) -> HashMap<String, Value> {
        pairs.iter().map(|(k, v)| (k.to_string(), v.clone())).collect()
    }

    fn check(cond: &str, v: &HashMap<String, Value>) -> bool {
        Condition::parse(cond).unwrap_or_else(|e| panic!("{e}")).evaluate(v)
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
        assert!(check(r#"(proxy.pathsuffix MatchesPath "/statuses") and (request.verb = "GET")"#, &v));
        assert!(check(r#"request.header.accept = "application/json""#, &v));
        assert!(check("(response.status.code = 503) or (response.status.code = 400)", &v));
        assert!(check(r#"request.path ~ "/statuses/**""#, &v));
        assert!(check("flow.cachehit is true", &v));
        assert!(check("request.header.host is null", &v));
        assert!(!check("request.header.X-DoNothing != null", &v));
    }

    #[test]
    fn operand_adaptation() {
        let v = vars(&[("response.status.code", Value::Int(404)), ("s", "404".into())]);
        assert!(check(r#"response.status.code = "404""#, &v));
        assert!(check("response.status.code = 404", &v));
        assert!(check("s = 404", &v));
        assert!(check("response.status.code >= 400 and response.status.code < 500", &v));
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
        assert!(!check(r#"h JavaRegex "Bearer""#, &v), "JavaRegex matches the whole value");
        assert!(check(r#"h Matches "Bearer*""#, &v));
        assert!(check(r#"h Like "*abc""#, &v));
        assert!(check(r#"not (verb = "post")"#, &v));
        assert!(check(r#"!(verb = "post")"#, &v));
    }

    #[test]
    fn path_expressions() {
        let m = |pat: &str, path: &str| {
            check(&format!(r#"p ~/ "{pat}""#), &vars(&[("p", path.into())]))
        };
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
            assert_eq!(check(&format!("unset {op} set"), &v), lhs_null, "{op} with LHS null");
            assert_eq!(check(&format!("set {op} unset"), &v), rhs_null, "{op} with RHS null");
            assert_eq!(check(&format!("unset {op} unset2"), &v), both, "{op} with both null");
        }
    }

    #[test]
    fn or_binds_tighter_than_and() {
        // A && B || C && D  is  A && (B || C) && D
        let v = vars(&[("a", true.into()), ("b", false.into()), ("c", true.into()), ("d", false.into())]);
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
}
