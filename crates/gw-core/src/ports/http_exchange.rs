//! The fuller form of an outbound call: per-connection options (timeouts,
//! TLS) and bodies that are streamed instead of buffered. A client that
//! only implements [`HttpClient::send`](super::HttpClient::send) still
//! works: the default `exchange` buffers and ignores the options.

use super::http_client::{HttpError, OutboundRequest};
use crate::message::Message;
use async_trait::async_trait;
use std::time::Duration;

/// TLS to one backend, resolved from Apigee's `<SSLInfo>`: PEM text, no
/// store names.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash)]
pub struct TlsOptions {
    /// Trusted certificates (`TrustStore`); the public web roots when absent.
    pub trust_pem: Option<String>,
    /// The client certificate chain and key (`KeyStore` + `KeyAlias`).
    pub client_cert_pem: Option<String>,
    pub client_key_pem: Option<String>,
    pub ignore_validation_errors: bool,
    /// Strict validation; `ignore_validation_errors` then has no effect.
    pub enforce: bool,
    /// Cipher suite names as Java writes them; empty allows all.
    pub ciphers: Vec<String>,
    /// `TLSv1.2`, `TLSv1.3`; empty allows all.
    pub protocols: Vec<String>,
    /// Checked against the peer certificate instead of the host name.
    pub common_name: Option<String>,
    /// `common_name` is a pattern such as `*.example.com`.
    pub wildcard_match: bool,
    /// Every connection makes a full handshake (no session resumption).
    pub no_session_resumption: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Hash)]
pub struct ConnectOptions {
    /// `connect.timeout.millis`; the client's default when absent.
    pub connect_timeout: Option<Duration>,
    /// `keepalive.timeout.millis`: how long an idle connection is kept.
    pub keepalive_timeout: Option<Duration>,
    pub tls: Option<TlsOptions>,
    /// A buffered response larger than this fails with
    /// [`HttpError::too_big`].
    pub max_response_bytes: Option<usize>,
    /// Send the request as HTTP/1.0 (`supports.http11` false, or a
    /// client that sent HTTP/1.0); HTTP/1.1 otherwise.
    pub http10: bool,
}

/// A body read piece by piece. `None` is the end.
#[async_trait]
pub trait BodyReader: Send {
    async fn chunk(&mut self) -> Option<Result<Vec<u8>, String>>;
}

pub type BodyStream = Box<dyn BodyReader>;

/// Read a stream to its end, refusing more than `limit` bytes.
pub async fn read_all(mut body: BodyStream, limit: usize) -> Result<Vec<u8>, HttpError> {
    let mut all = Vec::new();
    while let Some(chunk) = body.chunk().await {
        all.extend(chunk.map_err(HttpError::Io)?);
        if all.len() > limit {
            return Err(HttpError::too_big());
        }
    }
    Ok(all)
}

pub struct Exchange {
    pub request: OutboundRequest,
    pub options: ConnectOptions,
    /// Sent as the request body instead of `request.message.body`.
    pub body: Option<BodyStream>,
    /// Hand the response body back as a stream instead of buffering it.
    pub stream_response: bool,
}

pub struct Answer {
    pub message: Message,
    /// The response body when it was asked for as a stream.
    pub body: Option<BodyStream>,
    /// The address the answer came from, when the client knows it.
    pub peer: Option<std::net::SocketAddr>,
}

impl HttpError {
    /// The TLS handshake with the backend failed.
    pub fn tls(reason: &str) -> HttpError {
        HttpError::Tls(reason.to_string())
    }

    /// The reason given to [`tls`](Self::tls), when this is such an error.
    pub fn tls_reason(&self) -> Option<&str> {
        match self {
            HttpError::Tls(reason) => Some(reason),
            _ => None,
        }
    }

    /// A buffered body went over its limit.
    pub fn too_big() -> HttpError {
        HttpError::TooBig
    }

    pub fn is_too_big(&self) -> bool {
        matches!(self, HttpError::TooBig)
    }
}
