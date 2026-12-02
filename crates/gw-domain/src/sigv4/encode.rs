//! The URL's parts as SigV4 encodes them: the path URI-encoded once per
//! segment, the query decoded, encoded again and sorted.

use gw_core::url_code::decode;

/// A URL taken apart: authority (when absolute), path and query.
pub struct Target<'a> {
    scheme: &'a str,
    authority: Option<&'a str>,
    pub path: &'a str,
    pub query: &'a str,
}

impl<'a> Target<'a> {
    pub fn parse(url: &'a str) -> Target<'a> {
        let url = url.split_once('#').map_or(url, |(before, _)| before);
        let (scheme, authority, rest) = match url.split_once("://") {
            Some((scheme, rest)) => {
                let end = rest.find(['/', '?']).unwrap_or(rest.len());
                (scheme, Some(&rest[..end]), &rest[end..])
            }
            None => ("", None, url),
        };
        let (path, query) = rest.split_once('?').unwrap_or((rest, ""));
        Target {
            scheme,
            authority,
            path,
            query,
        }
    }

    /// The `Host` header a client sends for this URL: the authority
    /// without user information, and without a port that is the
    /// scheme's default.
    pub fn host_header(&self) -> Option<String> {
        let authority = self.authority?;
        let authority = authority.rsplit_once('@').map_or(authority, |(_, a)| a);
        let default = match self.scheme.to_ascii_lowercase().as_str() {
            "https" => ":443",
            "http" => ":80",
            _ => return Some(authority.to_string()),
        };
        let host = authority.strip_suffix(default).unwrap_or(authority);
        Some(host.to_string())
    }
}

fn unreserved(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'~')
}

/// Every byte but the unreserved ones as `%XX`, upper case; `/` is kept
/// when `keep_slash`.
pub fn uri_encode(text: &str, keep_slash: bool) -> String {
    let mut out = String::with_capacity(text.len());
    for byte in text.bytes() {
        if unreserved(byte) || (keep_slash && byte == b'/') {
            out.push(byte as char);
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}

/// The path without `.`, `..` and empty segments; a trailing slash stays.
fn normalized(path: &str) -> String {
    let mut kept: Vec<&str> = Vec::new();
    for segment in path.split('/') {
        match segment {
            "" | "." => {}
            ".." => {
                kept.pop();
            }
            other => kept.push(other),
        }
    }
    let mut out = format!("/{}", kept.join("/"));
    if path.ends_with('/') && out != "/" {
        out.push('/');
    }
    out
}

/// The canonical URI: the path as sent, encoded once.
pub fn canonical_path(path: &str, normalize: bool) -> String {
    let path = if path.is_empty() { "/" } else { path };
    match normalize {
        true => uri_encode(&normalized(path), true),
        false => uri_encode(path, true),
    }
}

/// The canonical query string: each name and value decoded and encoded
/// again, sorted by name and then value; a name alone has an empty value.
pub fn canonical_query(query: &str) -> String {
    let mut pairs: Vec<(String, String)> = query
        .split('&')
        .filter(|pair| !pair.is_empty())
        .map(|pair| {
            let (name, value) = pair.split_once('=').unwrap_or((pair, ""));
            let encoded = |text: &str| uri_encode(&decode(text), false);
            (encoded(name), encoded(value))
        })
        .collect();
    pairs.sort();
    let pairs: Vec<String> = pairs.iter().map(|(n, v)| format!("{n}={v}")).collect();
    pairs.join("&")
}
