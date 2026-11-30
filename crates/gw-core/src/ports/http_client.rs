use super::http_exchange::{read_all, Answer, Exchange};
use crate::message::Message;
use async_trait::async_trait;
use std::time::Duration;

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum HttpError {
    #[error("could not connect: {0}")]
    Connect(String),
    #[error("timed out after {0:?}")]
    Timeout(Duration),
    #[error("i/o error: {0}")]
    Io(String),
}

/// One outbound HTTP call. `url` is absolute; the message supplies the
/// verb, headers and body.
#[derive(Debug, Clone)]
pub struct OutboundRequest {
    pub url: String,
    pub message: Message,
    pub timeout: Duration,
}

/// Outbound HTTP, used by target endpoints, ServiceCallout, health
/// monitors and the JavaScript `httpClient`.
#[async_trait]
pub trait HttpClient: Send + Sync {
    async fn send(&self, request: OutboundRequest) -> Result<Message, HttpError>;

    /// As [`send`](Self::send), with connection options and streamed
    /// bodies. The default buffers the body and ignores the options.
    async fn exchange(&self, exchange: Exchange) -> Result<Answer, HttpError> {
        let mut request = exchange.request;
        if let Some(body) = exchange.body {
            request.message.body = read_all(body, usize::MAX).await?;
        }
        let message = self.send(request).await?;
        Ok(Answer {
            message,
            body: None,
        })
    }
}
