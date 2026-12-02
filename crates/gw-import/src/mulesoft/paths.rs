//! URLs and the regular expressions MuleSoft writes for paths and
//! methods, read only in the forms that have an Apigee path pattern.

/// True for `""` or `/a/b-c`: whole literal segments.
pub fn literal(path: &str) -> bool {
    let segment = |s: &str| {
        !s.is_empty()
            && s.chars()
                .all(|c| c.is_ascii_alphanumeric() || "-_.~".contains(c))
    };
    path.is_empty() || (path.starts_with('/') && path[1..].split('/').all(segment))
}

/// `base` followed by `rest`, both paths; `/` when both are empty.
pub fn join(base: &str, rest: &str) -> String {
    let joined = format!("{}{rest}", base.trim_end_matches('/'));
    match joined.is_empty() {
        true => "/".into(),
        false => joined,
    }
}

/// An `http(s)` URL without query, user or fragment, split into the
/// scheme and host part and the path (`""` when none).
pub fn url(text: &str) -> Option<(String, String)> {
    let (scheme, rest) = text.split_once("://")?;
    if !matches!(scheme, "http" | "https") || text.contains(['?', '#', '@', ' ']) {
        return None;
    }
    let (host, path) = match rest.find('/') {
        Some(at) => (&rest[..at], &rest[at..]),
        None => (rest, ""),
    };
    let path = path.trim_end_matches('/');
    (!host.is_empty() && literal(path)).then(|| (format!("{scheme}://{host}"), path.into()))
}

/// A route rule's path: `/api(/v1/.*)` is matched after the listener's
/// path as `/api/v1`, and the part in parentheses (`/v1`) is put after
/// the service's address and `destinationPath`. Returns both.
pub fn forwarded(regex: &str) -> Option<(String, String)> {
    let (prefix, rest) = regex.split_once('(')?;
    let kept = rest.strip_suffix(")")?.strip_suffix("/.*")?;
    (literal(prefix) && literal(kept)).then(|| (format!("{prefix}{kept}"), kept.into()))
}

/// Where a route rule's path sends a call: the prefix it matches after
/// the listener's path, the part of it put after `destinationPath`, and
/// whether it takes only the prefix itself.
#[derive(Debug, PartialEq, Eq)]
pub struct Forward {
    pub prefix: String,
    pub kept: String,
    pub exact: bool,
}

/// A route rule's path, in the forms MuleSoft documents: `/api(/.*)`
/// (the captured part follows `destinationPath`), `/api/.*` and `.*`
/// (no group: the whole path follows), `(.*)` and `/checkout()` (an
/// empty group: nothing follows, and only that path matches).
pub fn routed(regex: &str) -> Option<Forward> {
    let forward = |prefix: &str, kept: &str, exact| {
        (literal(prefix) && literal(kept)).then(|| Forward {
            prefix: prefix.into(),
            kept: kept.into(),
            exact,
        })
    };
    if let Some(prefix) = regex.strip_suffix("()") {
        return forward(prefix, "", true);
    }
    if regex == "(.*)" || regex == ".*" {
        return forward("", "", false);
    }
    if let Some((prefix, kept)) = forwarded(regex) {
        return forward(&prefix, &kept, false);
    }
    let prefix = regex.strip_suffix("/.*")?;
    forward(prefix, prefix, false)
}

/// The path prefix a policy rule's path selects: `/admin/.*`,
/// `/admin(/.*)`, `/admin(/.*)?` and the forms of [`forwarded`]; `.*`
/// and `/.*` select every path (`""`).
pub fn selected(regex: &str) -> Option<String> {
    if let Some((prefix, _)) = forwarded(regex) {
        return Some(prefix);
    }
    let stripped = ["(/.*)?", "/.*", ".*"]
        .iter()
        .find_map(|tail| regex.strip_suffix(tail));
    stripped.filter(|p| literal(p)).map(str::to_string)
}

/// `GET|POST`, `(GET|POST)` or `GET`: the verbs, upper case. `.*`
/// means every verb (an empty list).
pub fn methods(regex: &str) -> Option<Vec<String>> {
    let inner = regex.trim().trim_start_matches('(').trim_end_matches(')');
    if inner == ".*" || inner.is_empty() {
        return Some(Vec::new());
    }
    let verb = |v: &str| !v.is_empty() && v.chars().all(|c| c.is_ascii_alphabetic());
    let verbs: Vec<String> = inner.split('|').map(|v| v.trim().to_uppercase()).collect();
    verbs.iter().all(|v| verb(v)).then_some(verbs)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paths() {
        assert_eq!(forwarded("/api(/.*)"), Some(("/api".into(), "".into())));
        assert_eq!(
            forwarded("/a(/v1/.*)"),
            Some(("/a/v1".into(), "/v1".into()))
        );
        assert_eq!(forwarded("(/.*)"), Some(("".into(), "".into())));
        assert_eq!(forwarded("/items/[0-9]+"), None);
        assert_eq!(selected("/admin/.*"), Some("/admin".into()));
        assert_eq!(selected(".*"), Some("".into()));
        assert_eq!(selected("/admin"), None);
        assert_eq!(join("/", "/api"), "/api");
        assert_eq!(join("", ""), "/");
        assert_eq!(methods("GET|post"), Some(vec!["GET".into(), "POST".into()]));
        assert_eq!(methods("G.T"), None);
        let found = url("https://h.example.com:8443/v1/");
        assert_eq!(
            found,
            Some(("https://h.example.com:8443".into(), "/v1".into()))
        );
    }

    #[test]
    fn routes() {
        let whole = routed("/api/.*").expect("a whole path");
        assert_eq!(
            (whole.prefix.as_str(), whole.kept.as_str()),
            ("/api", "/api")
        );
        assert!(routed("/checkout()").expect("an empty group").exact);
        assert_eq!(routed("(.*)").map(|f| f.prefix), Some("".into()));
        assert_eq!(routed("/v1(/.)/items(/.)"), None);
    }
}
