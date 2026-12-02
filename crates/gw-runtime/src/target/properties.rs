//! The `<HTTPTargetConnection>` transport properties the runtime applies,
//! with Apigee's defaults.

use super::codes::CodeSet;
use super::compression::Compression;
use crate::limits::{flag, millis, parse_limit};
use gw_core::Element;
use std::time::Duration;

const SUCCESS_CODES: &str = "1xx,2xx,3xx";
const IO_TIMEOUT: Duration = Duration::from_millis(55_000);
const CONNECT_TIMEOUT: Duration = Duration::from_millis(3_000);
const KEEPALIVE_TIMEOUT: Duration = Duration::from_millis(60_000);

/// `*.retain.*`: everything is kept unless `enabled` is false; the
/// listed names are kept either way.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Retain {
    enabled: bool,
    listed: Vec<String>,
}

impl Retain {
    fn all() -> Retain {
        Retain {
            enabled: true,
            listed: Vec::new(),
        }
    }

    pub fn keeps(&self, name: &str) -> bool {
        self.enabled || self.listed.iter().any(|l| l.eq_ignore_ascii_case(name))
    }
}

pub struct TargetProperties {
    /// `io.timeout.millis`: how long to wait for the response.
    pub io_timeout: Duration,
    pub connect_timeout: Duration,
    /// `keepalive.timeout.millis`: how long an idle connection is kept.
    pub keepalive_timeout: Duration,
    /// `success.codes`: any other status puts the request in the error flow.
    pub success: CodeSet,
    pub request_headers: Retain,
    pub response_headers: Retain,
    pub query: Retain,
    pub request_streaming: bool,
    pub response_streaming: bool,
    /// `response.payload.parse.limit`, in bytes.
    pub response_limit: usize,
    /// `allow.tls.session.resumption`.
    pub tls_resumption: bool,
    /// `use.proxy.host.header.with.target.uri`: the Host header names
    /// the target; when false the client's Host header is sent on.
    pub target_host_header: bool,
    /// `ignore.allow.header.for.405`: a backend's 405 reaches the client
    /// as 405; when false, as 502.
    pub pass_405: bool,
    /// `compression.algorithm`: how the request body is sent.
    pub compression: Option<Compression>,
    /// `supports.http11`: when false the target gets HTTP/1.0.
    pub http11: bool,
}

struct Reader<'a>(Option<&'a Element>);

impl<'a> Reader<'a> {
    fn get(&self, name: &str) -> Option<&'a str> {
        let properties = self.0?.child("Properties")?;
        let mut all = properties.children_named("Property");
        all.find(|p| p.attr("name") == Some(name))
            .map(|p| p.text.as_str())
    }

    fn retain(&self, prefix: &str) -> Retain {
        let names = self.get(prefix).unwrap_or_default().split(',');
        let listed = names.map(str::trim).filter(|n| !n.is_empty());
        Retain {
            enabled: flag(self.get(&format!("{prefix}.enabled")), true),
            listed: listed.map(str::to_string).collect(),
        }
    }

    fn timeout(&self, name: &str, default: Duration) -> Result<Duration, String> {
        Ok(millis(name, self.get(name))?.unwrap_or(default))
    }
}

impl TargetProperties {
    pub fn defaults() -> TargetProperties {
        TargetProperties {
            io_timeout: IO_TIMEOUT,
            connect_timeout: CONNECT_TIMEOUT,
            keepalive_timeout: KEEPALIVE_TIMEOUT,
            success: CodeSet::parse(SUCCESS_CODES).expect("the default codes"),
            request_headers: Retain::all(),
            response_headers: Retain::all(),
            query: Retain::all(),
            request_streaming: false,
            response_streaming: false,
            response_limit: crate::limits::DEFAULT_LIMIT,
            tls_resumption: true,
            target_host_header: true,
            pass_405: true,
            compression: None,
            http11: true,
        }
    }

    pub fn parse(connection: &Element) -> Result<TargetProperties, String> {
        let read = Reader(Some(connection));
        let codes = read.get("success.codes").unwrap_or(SUCCESS_CODES);
        let limit = "response.payload.parse.limit";
        Ok(TargetProperties {
            io_timeout: read.timeout("io.timeout.millis", IO_TIMEOUT)?,
            connect_timeout: read.timeout("connect.timeout.millis", CONNECT_TIMEOUT)?,
            keepalive_timeout: read.timeout("keepalive.timeout.millis", KEEPALIVE_TIMEOUT)?,
            success: CodeSet::parse(codes).map_err(|e| format!("success.codes: {e}"))?,
            request_headers: read.retain("request.retain.headers"),
            response_headers: read.retain("response.retain.headers"),
            query: read.retain("retain.queryparams"),
            request_streaming: flag(read.get("request.streaming.enabled"), false),
            response_streaming: flag(read.get("response.streaming.enabled"), false),
            response_limit: parse_limit(limit, read.get(limit))?,
            tls_resumption: flag(read.get("allow.tls.session.resumption"), true),
            target_host_header: flag(read.get("use.proxy.host.header.with.target.uri"), true),
            pass_405: flag(read.get("ignore.allow.header.for.405"), true),
            compression: Compression::parse(read.get("compression.algorithm"))?,
            http11: flag(read.get("supports.http11"), true),
        })
    }
}
