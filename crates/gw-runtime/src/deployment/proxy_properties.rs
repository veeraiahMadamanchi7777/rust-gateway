//! The `<HTTPProxyConnection>` transport properties the runtime applies.

use crate::limits::{flag, millis, parse_limit, DEFAULT_LIMIT};
use std::collections::BTreeMap;
use std::time::Duration;

pub struct ProxyProperties {
    /// `api.timeout`: the longest the whole proxy may take.
    pub api_timeout: Option<Duration>,
    /// `request.streaming.enabled`: the request body is not buffered for
    /// the proxy endpoint's request flow.
    pub request_streaming: bool,
    /// `response.streaming.enabled`: the response body is not buffered
    /// for the proxy endpoint's response flow.
    pub response_streaming: bool,
    /// `request.payload.parse.limit`, in bytes.
    pub request_limit: usize,
    /// `X-Forwarded-For`: add the client's address to the request.
    pub x_forwarded_for: bool,
    /// `io.timeout.millis`: the longest the client may pause while
    /// sending its request body.
    pub io_timeout: Duration,
}

/// Apigee's default `io.timeout.millis`.
pub const IO_TIMEOUT: Duration = Duration::from_millis(55_000);

impl Default for ProxyProperties {
    fn default() -> Self {
        ProxyProperties {
            api_timeout: None,
            request_streaming: false,
            response_streaming: false,
            request_limit: DEFAULT_LIMIT,
            x_forwarded_for: false,
            io_timeout: IO_TIMEOUT,
        }
    }
}

impl ProxyProperties {
    pub fn parse(properties: &BTreeMap<String, String>) -> Result<ProxyProperties, String> {
        let get = |name: &str| properties.get(name).map(String::as_str);
        let limit = "request.payload.parse.limit";
        Ok(ProxyProperties {
            api_timeout: millis("api.timeout", get("api.timeout"))?,
            request_streaming: flag(get("request.streaming.enabled"), false),
            response_streaming: flag(get("response.streaming.enabled"), false),
            request_limit: parse_limit(limit, get(limit))?,
            x_forwarded_for: flag(get("X-Forwarded-For"), false),
            io_timeout: millis("io.timeout.millis", get("io.timeout.millis"))?
                .unwrap_or(IO_TIMEOUT),
        })
    }
}
