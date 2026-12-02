//! The DataWeave expressions MuleSoft policies take (`#[...]`), read only
//! where one names a single request value with an Apigee flow variable.
//! Anything else is DataWeave, which the kit never translates.

/// `attributes.headers['x-user']`, `attributes.headers."x-user"` or
/// `attributes.headers.user`: the name after `prefix`.
fn named<'a>(text: &'a str, prefix: &str) -> Option<&'a str> {
    let rest = text.strip_prefix(prefix)?;
    let name = if let Some(dotted) = rest.strip_prefix('.') {
        dotted.trim_matches('"')
    } else {
        let inner = rest.strip_prefix('[')?.strip_suffix(']')?;
        inner.trim_matches(|c| c == '\'' || c == '"')
    };
    let fine = |c: char| c.is_ascii_alphanumeric() || "-_.".contains(c);
    (!name.is_empty() && name.chars().all(fine)).then_some(name)
}

/// The flow variable a whole `#[...]` expression reads, if it reads one
/// request value: a header, a query parameter, the caller's address, the
/// verb or the path.
pub fn variable(expression: &str) -> Option<String> {
    let inner = expression
        .trim()
        .strip_prefix("#[")?
        .strip_suffix(']')?
        .trim();
    match inner {
        "attributes.remoteAddress" => return Some("client.ip".into()),
        "attributes.method" => return Some("request.verb".into()),
        "attributes.requestPath" => return Some("request.path".into()),
        _ => {}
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
    found.ok_or(format!(
        "the DataWeave expression `{value}` is not translated; write it as a flow variable by hand"
    ))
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
    }
}
