//! Message templates: literal text with `{variable}`, `{variable:default}`
//! and `{function(args)}` references.
//!
//! Text in braces that is not a variable reference or a function call (for
//! example a JSON object) is kept as literal text.

use crate::value::Variables;
use base64::Engine;
use sha2::Digest;

#[derive(Debug, thiserror::Error, PartialEq)]
#[error("invalid template `{template}`: {message}")]
pub struct TemplateError {
    pub template: String,
    pub message: String,
}

#[derive(Debug, Clone, PartialEq)]
enum Segment {
    Literal(String),
    Var { name: String, default: Option<String> },
    Func { name: String, args: Vec<Arg> },
}

#[derive(Debug, Clone, PartialEq)]
enum Arg {
    Literal(String),
    Var(String),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Template {
    segments: Vec<Segment>,
}

const FUNCTIONS: &[&str] = &[
    "toUpperCase", "toLowerCase", "substring", "replaceAll", "replaceFirst", "encodeBase64",
    "decodeBase64", "md5Hex", "sha1Hex", "sha256Hex", "sha384Hex", "sha512Hex", "md5Base64",
    "sha1Base64", "sha256Base64", "sha384Base64", "sha512Base64", "escapeJSON", "escapeXML",
    "escapeXML11", "encodeHTML", "createUuid", "randomLong",
];

impl Template {
    pub fn parse(src: &str) -> Result<Template, TemplateError> {
        let mut segments = Vec::new();
        let mut literal = String::new();
        let mut rest = src;
        while let Some(open) = rest.find('{') {
            literal.push_str(&rest[..open]);
            let after = &rest[open + 1..];
            let reference = after.find('}').and_then(|close| {
                parse_reference(&after[..close]).map(|seg| (seg, close))
            });
            match reference {
                Some((seg, close)) => {
                    if let Segment::Func { name, .. } = &seg {
                        if !FUNCTIONS.contains(&name.as_str()) {
                            return Err(TemplateError {
                                template: src.to_string(),
                                message: format!("unknown function `{name}`"),
                            });
                        }
                    }
                    if !literal.is_empty() {
                        segments.push(Segment::Literal(std::mem::take(&mut literal)));
                    }
                    segments.push(seg);
                    rest = &after[close + 1..];
                }
                None => {
                    literal.push('{');
                    rest = after;
                }
            }
        }
        literal.push_str(rest);
        if !literal.is_empty() {
            segments.push(Segment::Literal(literal));
        }
        Ok(Template { segments })
    }

    /// True when the template has no variable or function references.
    pub fn is_literal(&self) -> bool {
        self.segments.iter().all(|s| matches!(s, Segment::Literal(_)))
    }

    /// Render the template. Unresolved variables become an empty string
    /// unless a default was given.
    pub fn render(&self, vars: &dyn Variables) -> String {
        let mut out = String::new();
        for seg in &self.segments {
            match seg {
                Segment::Literal(s) => out.push_str(s),
                Segment::Var { name, default } => match vars.get(name).filter(|v| !v.is_null()) {
                    Some(v) => out.push_str(&v.to_string()),
                    None => out.push_str(default.as_deref().unwrap_or("")),
                },
                Segment::Func { name, args } => {
                    let args: Vec<String> = args
                        .iter()
                        .map(|a| match a {
                            Arg::Literal(s) => s.clone(),
                            Arg::Var(v) => vars.get(v).map(|v| v.to_string()).unwrap_or_default(),
                        })
                        .collect();
                    out.push_str(&call(name, &args));
                }
            }
        }
        out
    }
}

fn is_var_name(s: &str) -> bool {
    let mut chars = s.chars();
    matches!(chars.next(), Some(c) if c.is_ascii_alphabetic() || c == '_')
        && chars.all(|c| c.is_ascii_alphanumeric() || "._-".contains(c))
}

fn parse_reference(inner: &str) -> Option<Segment> {
    if let Some(open) = inner.find('(') {
        let name = &inner[..open];
        if is_var_name(name) && !name.contains('.') && inner.ends_with(')') {
            let args = split_args(&inner[open + 1..inner.len() - 1])?;
            return Some(Segment::Func { name: name.to_string(), args });
        }
        return None;
    }
    let (name, default) = match inner.split_once(':') {
        Some((n, d)) => (n, Some(d.to_string())),
        None => (inner, None),
    };
    is_var_name(name).then(|| Segment::Var { name: name.to_string(), default })
}

/// Arguments are comma separated; string literals are in single quotes.
/// Spaces are not allowed outside literals.
fn split_args(s: &str) -> Option<Vec<Arg>> {
    let mut args = Vec::new();
    if s.is_empty() {
        return Some(args);
    }
    let mut cur = String::new();
    let mut quoted = false;
    let mut was_literal = false;
    for c in s.chars() {
        match c {
            '\'' => {
                quoted = !quoted;
                was_literal = true;
            }
            ',' if !quoted => {
                args.push(make_arg(std::mem::take(&mut cur), was_literal)?);
                was_literal = false;
            }
            c if c.is_whitespace() && !quoted => return None,
            c => cur.push(c),
        }
    }
    if quoted {
        return None;
    }
    args.push(make_arg(cur, was_literal)?);
    Some(args)
}

fn make_arg(text: String, literal: bool) -> Option<Arg> {
    if literal || text.parse::<f64>().is_ok() {
        Some(Arg::Literal(text))
    } else if is_var_name(&text) {
        Some(Arg::Var(text))
    } else {
        None
    }
}

fn call(name: &str, a: &[String]) -> String {
    let arg = |i: usize| a.get(i).map(String::as_str).unwrap_or("");
    let b64 = base64::engine::general_purpose::STANDARD;
    let digest = |algo: &str, input: &str| -> Vec<u8> {
        match algo {
            "md5" => md5::Md5::digest(input).to_vec(),
            "sha1" => sha1::Sha1::digest(input).to_vec(),
            "sha256" => sha2::Sha256::digest(input).to_vec(),
            "sha384" => sha2::Sha384::digest(input).to_vec(),
            _ => sha2::Sha512::digest(input).to_vec(),
        }
    };
    if let Some(algo) = name.strip_suffix("Hex") {
        return hex::encode(digest(algo, arg(0)));
    }
    if let Some(algo) = name.strip_suffix("Base64").filter(|a| !a.is_empty() && *a != "encode" && *a != "decode") {
        return b64.encode(digest(algo, arg(0)));
    }
    match name {
        "toUpperCase" => arg(0).to_uppercase(),
        "toLowerCase" => arg(0).to_lowercase(),
        "substring" => {
            let chars: Vec<char> = arg(0).chars().collect();
            let len = chars.len() as i64;
            // Negative indexes count from the end of the string.
            let idx = |s: &str, default: i64| -> usize {
                let n = s.parse::<i64>().unwrap_or(default);
                (if n < 0 { len + n } else { n }).clamp(0, len) as usize
            };
            let start = idx(arg(1), 0);
            let end = if a.len() > 2 { idx(arg(2), len) } else { len as usize };
            if start >= end { String::new() } else { chars[start..end].iter().collect() }
        }
        "replaceAll" | "replaceFirst" => match regex::Regex::new(arg(1)) {
            Ok(re) if name == "replaceAll" => re.replace_all(arg(0), arg(2)).into_owned(),
            Ok(re) => re.replace(arg(0), arg(2)).into_owned(),
            Err(_) => arg(0).to_string(),
        },
        "encodeBase64" => b64.encode(arg(0)),
        "decodeBase64" => b64
            .decode(arg(0))
            .ok()
            .and_then(|b| String::from_utf8(b).ok())
            .unwrap_or_default(),
        "escapeJSON" => arg(0).replace('\\', "\\\\").replace('"', "\\\""),
        "escapeXML" | "escapeXML11" => arg(0)
            .replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;")
            .replace('"', "&quot;")
            .replace('\'', "&apos;"),
        "encodeHTML" => arg(0)
            .replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;")
            .replace('\'', "&#39;"),
        "createUuid" => uuid::Uuid::new_v4().to_string(),
        "randomLong" => {
            use rand::Rng;
            let min = a.first().and_then(|s| s.parse::<i64>().ok()).unwrap_or(0);
            let max = a.get(1).and_then(|s| s.parse::<i64>().ok()).unwrap_or(i64::MAX);
            if min >= max { min.to_string() } else { rand::thread_rng().gen_range(min..max).to_string() }
        }
        _ => String::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::value::Value;
    use std::collections::HashMap;

    fn render(t: &str, pairs: &[(&str, &str)]) -> String {
        let v: HashMap<String, Value> = pairs.iter().map(|(k, v)| (k.to_string(), Value::from(*v))).collect();
        Template::parse(t).unwrap().render(&v)
    }

    #[test]
    fn variables_and_defaults() {
        assert_eq!(render("You entered an invalid username: {user.name}", &[("user.name", "jdoe")]),
            "You entered an invalid username: jdoe");
        assert_eq!(render("id = {request.header.id:Unknown}", &[]), "id = Unknown");
        assert_eq!(render("id = {request.header.id}", &[]), "id = ");
        assert!(Template::parse("plain").unwrap().is_literal());
    }

    #[test]
    fn json_braces_stay_literal() {
        assert_eq!(render(r#"{"name": "{n}", "nested": {"a": 1}}"#, &[("n", "x")]),
            r#"{"name": "x", "nested": {"a": 1}}"#);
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
        assert_eq!(render("{sha256Hex(b)}", &v),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
        assert_eq!(render("{md5Hex(b)}", &v), "900150983cd24fb0d6963f7d28e17f72");
        assert_eq!(render("{sha1Base64(b)}", &v), "qZk+NkcGgWq6PiVxeFDCbJzQ2J0=");
        assert_eq!(render(r#"{escapeJSON(q)}"#, &[("q", r#"say "hi""#)]), r#"say \"hi\""#);
        assert_eq!(render("{createUuid()}", &v).len(), 36);
        assert!(render("{randomLong(5,10)}", &v).parse::<i64>().unwrap() < 10);
    }

    #[test]
    fn unknown_function_is_an_error() {
        assert!(Template::parse("{nope(x)}").is_err());
        // Spaces make it literal text rather than a function call.
        assert_eq!(render("{toLowerCase( foo )}", &[]), "{toLowerCase( foo )}");
    }
}
