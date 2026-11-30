//! The hyper adapter for the `HttpClient` port. Connections are pooled
//! and reused per backend host. `https` URLs are verified against the
//! bundled web PKI roots.

use async_trait::async_trait;
use bytes::Bytes;
use gw_core::ports::{HttpClient, HttpError, OutboundRequest};
use gw_core::Message;
use http_body_util::{BodyExt, Full};
use hyper_rustls::{HttpsConnector, HttpsConnectorBuilder};
use hyper_util::client::legacy::connect::HttpConnector;
use hyper_util::client::legacy::Client;
use hyper_util::rt::TokioExecutor;
use std::time::Duration;

pub struct HyperClient {
    client: Client<HttpsConnector<HttpConnector>, Full<Bytes>>,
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

    pub fn with_connect_timeout(timeout: Duration) -> Self {
        let mut connector = HttpConnector::new();
        connector.set_connect_timeout(Some(timeout));
        connector.set_nodelay(true);
        connector.enforce_http(false);
        let builder = HttpsConnectorBuilder::new()
            .with_webpki_roots()
            .https_or_http();
        let connector = builder.enable_all_versions().wrap_connector(connector);
        let client = Client::builder(TokioExecutor::new()).build(connector);
        HyperClient { client }
    }

    async fn exchange(&self, request: http::Request<Full<Bytes>>) -> Result<Message, HttpError> {
        let response = self.client.request(request).await.map_err(|e| {
            if e.is_connect() {
                HttpError::Connect(e.to_string())
            } else {
                HttpError::Io(e.to_string())
            }
        })?;
        let (parts, body) = response.into_parts();
        let body = body
            .collect()
            .await
            .map_err(|e| HttpError::Io(e.to_string()))?;
        let mut message = Message::response(parts.status.as_u16());
        message.reason = parts
            .status
            .canonical_reason()
            .unwrap_or_default()
            .to_string();
        for (name, value) in &parts.headers {
            let value = String::from_utf8_lossy(value.as_bytes());
            message.headers.add(name.as_str(), &value);
        }
        message.body = body.to_bytes().to_vec();
        Ok(message)
    }
}

fn to_request(outbound: OutboundRequest) -> Result<http::Request<Full<Bytes>>, HttpError> {
    let message = outbound.message;
    let verb = if message.verb.is_empty() {
        "GET"
    } else {
        &message.verb
    };
    let mut request = http::Request::builder().method(verb).uri(&outbound.url);
    for (name, value) in message.headers.iter() {
        request = request.header(name, value);
    }
    let body = Full::new(Bytes::from(message.body));
    request
        .body(body)
        .map_err(|e| HttpError::Io(format!("bad request for {}: {e}", outbound.url)))
}

#[async_trait]
impl HttpClient for HyperClient {
    async fn send(&self, outbound: OutboundRequest) -> Result<Message, HttpError> {
        let timeout = outbound.timeout;
        let request = to_request(outbound)?;
        match tokio::time::timeout(timeout, self.exchange(request)).await {
            Ok(result) => result,
            Err(_) => Err(HttpError::Timeout(timeout)),
        }
    }
}
