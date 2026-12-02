//! AWS resource paths as Apigee path patterns and flow names.

/// The Apigee path pattern of a resource path: `{id}` stays one
/// segment, a greedy `{proxy+}` becomes `**`, and an HTTP API's
/// `$default` route takes every path.
pub fn pattern(resource: &str) -> String {
    if resource == "/$default" || resource == "$default" {
        return "/**".into();
    }
    let segment = |s: &str| match s.ends_with("+}") {
        true => "**".to_string(),
        false => s.to_string(),
    };
    let segments: Vec<String> = resource.split('/').map(segment).collect();
    match segments.join("/") {
        joined if joined.is_empty() => "/".into(),
        joined => joined,
    }
}

/// The resource path as an integration URI path names it: `{proxy+}`
/// is filled in as `{proxy}`.
pub fn as_uri_path(resource: &str) -> String {
    resource.replace("+}", "}")
}

/// The flow name of a method: `get-orders-id`, `any-proxy`, `get-root`.
pub fn route_name(verb: &str, resource: &str) -> String {
    let path = super::clean(&resource.to_lowercase().replace('$', ""));
    let path = if path.is_empty() { "root".into() } else { path };
    format!("{}-{path}", verb.to_lowercase())
}

/// How the report writes a method: `GET /orders/{id}`, `ANY /{proxy+}`.
pub fn method_label(verb: &str, resource: &str) -> String {
    format!("{verb} {resource}")
}
