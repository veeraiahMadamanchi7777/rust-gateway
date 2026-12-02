//! Between hyper's request and response types and the gateway's `Message`.

use crate::body::{outgoing, Outgoing};
use crate::engine::ClientInfo;
use gw_core::ports::BodyStream;
use gw_core::Message;
use http::header::{HeaderName, HeaderValue};
use http::request::Parts;
use hyper::Response;
use std::net::SocketAddr;

/// Query parameters decoded once, here: policies read them as the client
/// meant them (`reference/variables-reference`, `request.queryparam.*`).
fn query(raw: Option<&str>) -> Vec<(String, String)> {
    gw_core::url_code::decode_pairs(raw.unwrap_or_default())
}

/// The request without its body.
pub fn to_message(parts: &Parts) -> Message {
    let mut message = Message::request(parts.method.as_str(), parts.uri.path());
    message.query = query(parts.uri.query());
    // `X-Apigee-*` is reserved: a client cannot send it.
    let reserved = |name: &str| name.starts_with("x-apigee-");
    for (name, value) in parts.headers.iter().filter(|(n, _)| !reserved(n.as_str())) {
        let value = String::from_utf8_lossy(value.as_bytes());
        message.headers.add(name.as_str(), &value);
    }
    message
}

/// The Host header, or the authority of an HTTP/2 request.
fn host(parts: &Parts) -> String {
    let header = parts
        .headers
        .get(http::header::HOST)
        .and_then(|v| v.to_str().ok());
    let authority = parts.uri.authority().map(|a| a.as_str());
    header.or(authority).unwrap_or_default().to_string()
}

pub fn client_info(parts: &Parts, peer: SocketAddr, scheme: &str) -> ClientInfo {
    ClientInfo {
        ip: peer.ip().to_string(),
        port: peer.port(),
        host: host(parts),
        scheme: scheme.to_string(),
        version: version(parts.version).to_string(),
    }
}

/// `request.version`: the HTTP version without the `HTTP/` prefix.
fn version(version: http::Version) -> &'static str {
    match version {
        http::Version::HTTP_09 => "0.9",
        http::Version::HTTP_10 => "1.0",
        http::Version::HTTP_2 => "2.0",
        http::Version::HTTP_3 => "3.0",
        _ => "1.1",
    }
}

/// Headers hyper writes itself from the body it is given.
const FRAMING: [&str; 4] = [
    "content-length",
    "transfer-encoding",
    "connection",
    "keep-alive",
];

/// A streamed body keeps the `Content-Length` it came with.
fn sent(name: &str, streamed: bool) -> bool {
    let name = name.to_ascii_lowercase();
    !FRAMING.contains(&name.as_str()) || (streamed && name == "content-length")
}

pub fn to_response(mut message: Message, body: Option<BodyStream>) -> Response<Outgoing> {
    let streamed = body.is_some();
    let mut response = Response::new(outgoing(std::mem::take(&mut message.body), body));
    *response.status_mut() =
        http::StatusCode::from_u16(message.status).unwrap_or(http::StatusCode::BAD_GATEWAY);
    for (name, value) in message.headers.iter().filter(|(n, _)| sent(n, streamed)) {
        let parsed = (HeaderName::try_from(name), HeaderValue::try_from(value));
        if let (Ok(name), Ok(value)) = parsed {
            response.headers_mut().append(name, value);
        }
    }
    response
}
