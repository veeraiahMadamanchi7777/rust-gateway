//! An HTTP integration's URI as the route's destination: the URI less
//! the resource path it ends with, which the rest of the path follows as
//! it does on AWS; or, when the URI has a path of its own, the whole URI
//! built at call time from the method's path parameters.

use super::pattern::as_uri_path;
use crate::model::Destination;

/// The query string is not passed on to a URL built at call time.
const NO_QUERY: &str = "the integration URI's path differs from the resource path, so the \
                        URL is built at call time and the request's query string is not \
                        passed on to it (the gateway has no `request.querystring`)";

/// The names of the `{placeholders}` of a URI.
fn placeholders(uri: &str) -> Vec<String> {
    let opened = uri.split('{').skip(1);
    opened
        .filter_map(|part| part.split_once('}').map(|(name, _)| name.to_string()))
        .collect()
}

/// The non-greedy path parameters of a resource path.
fn parameters(resource: &str) -> Vec<String> {
    let segments = resource.split('/');
    let names = segments.filter_map(|s| s.strip_prefix('{')?.strip_suffix('}'));
    names
        .filter(|n| !n.ends_with('+'))
        .map(str::to_string)
        .collect()
}

fn template(uri: &str, resource: &str) -> Result<(Destination, Vec<String>), String> {
    let known = parameters(resource);
    if let Some(unknown) = placeholders(uri).into_iter().find(|p| !known.contains(p)) {
        return Err(format!(
            "the integration URI `{uri}` uses `{{{unknown}}}`, which no path parameter of \
             `{resource}` fills (a greedy parameter cannot be moved)"
        ));
    }
    let destination = Destination::Template(uri.to_string());
    Ok((destination, vec![NO_QUERY.to_string()]))
}

/// Where the calls of a method on `resource` go, given its integration
/// URI with the method's own parameter names; the differences to report.
pub fn destination(uri: &str, resource: &str) -> Result<(Destination, Vec<String>), String> {
    if !uri.starts_with("http://") && !uri.starts_with("https://") {
        return Err(format!("the integration URI `{uri}` is not an http(s) URL"));
    }
    if resource == "/$default" || resource == "$default" || resource == "/" {
        let url = uri.trim_end_matches('/').to_string();
        return Ok((Destination::Url(url), Vec::new()));
    }
    let path = as_uri_path(resource);
    match uri.strip_suffix(&path) {
        Some(prefix) if prefix.contains("://") && !prefix.contains('{') => {
            Ok((Destination::Url(prefix.to_string()), Vec::new()))
        }
        _ => template(uri, resource),
    }
}
