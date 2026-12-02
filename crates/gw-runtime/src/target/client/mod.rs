//! The hyper adapter for the `HttpClient` port. Connections are pooled
//! and reused per backend host, with one pool per distinct set of
//! connection options (timeouts, TLS), so every target keeps its own.

mod errors;
mod profile;
mod tls;
mod verify;

use crate::body::{outgoing, IncomingReader, Outgoing};
use async_trait::async_trait;
use gw_core::ports::{
    Answer, BodyStream, ConnectOptions, Exchange, HttpClient, HttpError, OutboundRequest,
};
use gw_core::Message;
use http_body_util::{BodyExt, Limited};
use hyper::body::Incoming;
use hyper_util::client::legacy::connect::HttpInfo;
use profile::Pooled;
use std::collections::HashMap;
use std::sync::Mutex;
use std::time::Duration;

/// More distinct option sets than this and the pools start over.
const MAX_PROFILES: usize = 256;

pub struct HyperClient {
    connect_timeout: Duration,
    profiles: Mutex<HashMap<ConnectOptions, Pooled>>,
}

impl Default for HyperClient {
    fn default() -> Self {
        HyperClient::with_connect_timeout(Duration::from_secs(3))
    }
}

impl HyperClient {
    pub fn new() -> Self {
        HyperClient::default()
    }

    /// `timeout` applies to calls that bring no connect timeout of their own.
    pub fn with_connect_timeout(timeout: Duration) -> Self {
        HyperClient {
            connect_timeout: timeout,
            profiles: Mutex::default(),
        }
    }

    fn pooled(&self, options: &ConnectOptions) -> Result<Pooled, HttpError> {
        let mut key = options.clone();
        key.max_response_bytes = None;
        let mut profiles = self.profiles.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(found) = profiles.get(&key) {
            return Ok(found.clone());
        }
        let built = profile::build(&key, self.connect_timeout)?;
        if profiles.len() >= MAX_PROFILES {
            profiles.clear();
        }
        profiles.insert(key, built.clone());
        Ok(built)
    }
}

fn head(parts: &http::response::Parts) -> Message {
    let mut message = Message::response(parts.status.as_u16());
    let reason = parts.status.canonical_reason();
    message.reason = reason.unwrap_or_default().to_string();
    for (name, value) in &parts.headers {
        let value = String::from_utf8_lossy(value.as_bytes());
        message.headers.add(name.as_str(), &value);
    }
    message
}

async fn receive(
    response: http::Response<Incoming>,
    stream: bool,
    limit: usize,
) -> Result<Answer, HttpError> {
    let (parts, body) = response.into_parts();
    let mut message = head(&parts);
    let info = parts.extensions.get::<HttpInfo>();
    let peer = info.map(HttpInfo::remote_addr);
    if stream {
        let body: BodyStream = Box::new(IncomingReader(body));
        let body = Some(body);
        return Ok(Answer {
            message,
            body,
            peer,
        });
    }
    let collected = Limited::new(body, limit).collect().await;
    message.body = collected.map_err(errors::of_body)?.to_bytes().to_vec();
    Ok(Answer {
        message,
        body: None,
        peer,
    })
}

fn to_request(
    outbound: OutboundRequest,
    body: Option<BodyStream>,
    http10: bool,
) -> Result<http::Request<Outgoing>, HttpError> {
    let message = outbound.message;
    let verb = if message.verb.is_empty() {
        "GET"
    } else {
        &message.verb
    };
    let mut request = http::Request::builder().method(verb).uri(&outbound.url);
    if http10 {
        request = request.version(http::Version::HTTP_10);
    }
    for (name, value) in message.headers.iter() {
        request = request.header(name, value);
    }
    request
        .body(outgoing(message.body, body))
        .map_err(|e| HttpError::Io(format!("bad request for {}: {e}", outbound.url)))
}

#[async_trait]
impl HttpClient for HyperClient {
    async fn send(&self, request: OutboundRequest) -> Result<Message, HttpError> {
        let exchange = Exchange {
            request,
            options: ConnectOptions::default(),
            body: None,
            stream_response: false,
        };
        self.exchange(exchange).await.map(|answer| answer.message)
    }

    /// The timeout covers everything up to the response head, and the
    /// body too unless it is handed back as a stream.
    async fn exchange(&self, exchange: Exchange) -> Result<Answer, HttpError> {
        let timeout = exchange.request.timeout;
        let client = self.pooled(&exchange.options)?;
        let limit = exchange.options.max_response_bytes.unwrap_or(usize::MAX);
        let stream = exchange.stream_response;
        let request = to_request(exchange.request, exchange.body, exchange.options.http10)?;
        let call = async {
            let response = client.request(request).await.map_err(errors::of_call)?;
            receive(response, stream, limit).await
        };
        match tokio::time::timeout(timeout, call).await {
            Ok(result) => result,
            Err(_) => Err(HttpError::Timeout(timeout)),
        }
    }
}
