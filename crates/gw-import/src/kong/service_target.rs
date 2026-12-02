//! Where a Kong service sends its calls: its URL (`url`, or `protocol`,
//! `host`, `port` and `path`), or the targets of the upstream its host
//! names. Only HTTP and HTTPS are proxied here (MIGRATION-KITS.md, G5).

use super::url::Url;
use super::Reading;
use crate::fields::Fields;
use crate::model::Upstream;

const PROTOCOLS: [(&str, &str); 7] = [
    ("ws", "WebSocket"),
    ("wss", "WebSocket"),
    ("grpc", "gRPC"),
    ("grpcs", "gRPC"),
    ("tcp", "TCP"),
    ("tls", "TLS"),
    ("udp", "UDP"),
];

/// Refuses a protocol other than HTTP and HTTPS, which `url` may hide
/// (Kong applies `protocol` over the URL's scheme).
fn protocol(fields: &mut Fields) -> Result<Option<String>, String> {
    let Some(protocol) = fields.string("protocol") else {
        return Ok(None);
    };
    if protocol == "http" || protocol == "https" {
        return Ok(Some(protocol));
    }
    let what = PROTOCOLS
        .iter()
        .find(|(p, _)| p.eq_ignore_ascii_case(&protocol));
    let what = what.map_or(String::new(), |(_, name)| format!(" ({name})"));
    Err(format!(
        "its protocol `{protocol}`{what} is not proxied by this gateway, which serves HTTP and \
         HTTPS only"
    ))
}

/// The service's URL, from `url` or from its parts.
pub fn url(fields: &mut Fields) -> Result<Url, String> {
    let protocol = protocol(fields)?;
    if let Some(text) = fields.string("url") {
        let mut url = Url::parse(&text).ok_or(format!("`{text}` is not an http(s) URL"))?;
        url.scheme = protocol.unwrap_or(url.scheme);
        return Ok(url);
    }
    let host = fields
        .string("host")
        .ok_or("it has no `url` and no `host`")?;
    let scheme = protocol.unwrap_or("http".into());
    let port = fields.int("port").and_then(|p| u16::try_from(p).ok());
    let path = fields.string("path").unwrap_or_default();
    let text = Url {
        scheme,
        host,
        port,
        path,
    }
    .text();
    Url::parse(&text).ok_or(format!("`{text}` is not an http(s) URL"))
}

/// A difference in how the upstream's certificate is checked.
pub fn tls_note(fields: &mut Fields, notes: &mut Vec<String>) {
    if fields.bool("tls_verify") == Some(false) {
        notes.push(
            "Kong does not check the upstream's certificate (`tls_verify: false`); this \
             gateway checks it against the public roots: give the target an SSLInfo with a \
             truststore or IgnoreValidationErrors"
                .into(),
        );
    }
}

pub fn upstream(url: &Url, cx: &mut Reading, notes: &mut Vec<String>) -> Upstream {
    let Some(found) = cx.upstreams.get(&url.host) else {
        return Upstream::Url(url.text());
    };
    cx.used_upstreams.insert(url.host.clone());
    let mut servers = found.servers.clone();
    servers.tls = url.scheme == "https";
    servers.path = if url.path.is_empty() {
        "/".into()
    } else {
        url.path.clone()
    };
    if url.port.is_some() {
        notes.push("the service port is ignored: the upstream's targets name theirs".into());
    }
    Upstream::Servers(servers)
}
