//! The DataWeave expressions MuleSoft policies take (`#[...]`), read only
//! where one names a single request value with an Apigee flow variable.
//! Anything else is DataWeave, which the kit never translates.

/// `attributes.headers['x-user']`, `attributes.headers."x-user"` or
/// `attributes.headers.user`: the name after `prefix`.
fn named<'a>(text: &'a str, prefix: &str) -> Option<&'a str> {
    let rest = text.strip_prefix(prefix)?;
    let name = if let Some(dotted) = rest.strip_prefix('.') {
        dotted.trim_matches(|c| c == '\'' || c == '"')
    } else {
        let inner = rest.strip_prefix('[')?.strip_suffix(']')?;
        inner.trim_matches(|c| c == '\'' || c == '"')
    };
    let fine = |c: char| c.is_ascii_alphanumeric() || "-_.".contains(c);
    (!name.is_empty() && name.chars().all(fine)).then_some(name)
}

/// The predefined DataWeave values with a flow variable of the same
/// meaning (policies-flex-dataweave-support.adoc).
const ATTRIBUTES: &[(&str, &str)] = &[
    ("attributes.remoteAddress", "client.ip"),
    ("attributes.method", "request.verb"),
    ("attributes.requestPath", "request.path"),
    ("attributes.requestUri", "request.uri"),
    ("attributes.scheme", "client.scheme"),
    ("attributes.statusCode", "response.status.code"),
    ("payload", "message.content"),
];

/// The flow variable a whole `#[...]` expression reads, if it reads one
/// request value: a header, a query parameter, the caller's address, the
/// verb or the path.
pub fn variable(expression: &str) -> Option<String> {
    let inner = expression
        .trim()
        .strip_prefix("#[")?
        .strip_suffix(']')?
        .trim();
    let known = ATTRIBUTES.iter().find(|(name, _)| *name == inner);
    if let Some((_, variable)) = known {
        return Some(variable.to_string());
    }
    if let Some(name) = named(inner, "attributes.headers") {
        return Some(format!("request.header.{}", name.to_lowercase()));
    }
    named(inner, "attributes.queryParams").map(|name| format!("request.queryparam.{name}"))
}

/// A value as an Apigee message template: literal text as it is, an
/// expression that reads one request value as `{variable}`. Why not,
/// for anything else.
pub fn template(value: &str) -> Result<String, String> {
    if !value.contains("#[") {
        return match value.contains(['{', '}']) {
            true => Err(format!(
                "the value `{value}` has braces, which Apigee reads as a variable"
            )),
            false => Ok(value.to_string()),
        };
    }
    let found = variable(value).map(|v| format!("{{{v}}}"));
    found.or_else(|| joined(value)).ok_or(format!(
        "the DataWeave expression `{value}` is not translated; write it as a flow variable by hand"
    ))
}

/// One part of a `++` concatenation: a quoted text or one value.
#[derive(Debug, PartialEq, Eq)]
pub enum Piece {
    Text(String),
    /// A flow variable (`request.verb`); `prefix` comes before it.
    Value {
        prefix: &'static str,
        variable: String,
    },
}

fn piece(text: &str) -> Option<Piece> {
    let text = text.trim();
    let quoted = |q: char| text.strip_prefix(q).and_then(|t| t.strip_suffix(q));
    if let Some(inner) = quoted('\'').or_else(|| quoted('"')) {
        let plain = !inner.contains(['\'', '"', '{', '}', '\\']);
        return plain.then(|| Piece::Text(inner.to_string()));
    }
    if text == "attributes.version" {
        let variable = "request.version".to_string();
        return Some(Piece::Value {
            prefix: "HTTP/",
            variable,
        });
    }
    let variable = variable(&format!("#[{text}]"))?;
    Some(Piece::Value {
        prefix: "",
        variable,
    })
}

/// `#['> ' ++ attributes.method ++ attributes.requestUri]`: the quoted
/// texts and single values joined with `++`, in order.
pub fn pieces(value: &str) -> Option<Vec<Piece>> {
    let inner = value.trim().strip_prefix("#[")?.strip_suffix(']')?;
    let mut parts = Vec::new();
    let (mut start, mut quote) = (0, None);
    for (at, c) in inner.char_indices() {
        match (quote, c) {
            (None, '\'' | '"') => quote = Some(c),
            (Some(q), c) if c == q => quote = None,
            (None, '+') if inner[at..].starts_with("++") && at >= start => {
                parts.push(&inner[start..at]);
                start = at + 2;
            }
            _ => {}
        }
    }
    parts.push(&inner[start..]);
    parts.into_iter().map(piece).collect()
}

/// The pieces as one message template.
fn joined(value: &str) -> Option<String> {
    let each = |p: Piece| match p {
        Piece::Text(text) => text,
        Piece::Value { prefix, variable } => format!("{prefix}{{{variable}}}"),
    };
    pieces(value).map(|all| all.into_iter().map(each).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn expressions() {
        let header = variable("#[attributes.headers['X-User']]");
        assert_eq!(header.as_deref(), Some("request.header.x-user"));
        let query = variable("#[attributes.queryParams.id]");
        assert_eq!(query.as_deref(), Some("request.queryparam.id"));
        assert_eq!(variable("#[upper(attributes.method)]"), None);
        assert_eq!(template("plain").as_deref(), Ok("plain"));
        assert!(template("#[now()]").is_err());
        let line = template(
            "#['> ' ++ attributes.version ++ ' ' ++ attributes.method ++ attributes.requestUri]",
        );
        assert_eq!(
            line.as_deref(),
            Ok("> HTTP/{request.version} {request.verb}{request.uri}")
        );
        assert!(template("#['a' ++ upper(attributes.method)]").is_err());
    }
}
