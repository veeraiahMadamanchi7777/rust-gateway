use crate::script::Script;
use async_trait::async_trait;
use gw_core::ports::{HttpClient, HttpError, OutboundRequest};
use gw_core::Message;

/// An `HttpClient` that makes no network calls. It records each request
/// and answers from a script: queued replies in order, then the fallback
/// (an empty 200 unless changed).
pub struct FakeHttpClient {
    script: Script<OutboundRequest, Result<Message, HttpError>>,
}

impl Default for FakeHttpClient {
    fn default() -> Self {
        FakeHttpClient {
            script: Script::new(Ok(Message::response(200))),
        }
    }
}

impl FakeHttpClient {
    /// Queues a response for the next unanswered request.
    pub fn respond_with(&self, response: Message) {
        self.script.queue(Ok(response));
    }

    /// Queues a failure for the next unanswered request.
    pub fn fail_with(&self, error: HttpError) {
        self.script.queue(Err(error));
    }

    /// The response given once the queue is empty.
    pub fn set_fallback(&self, response: Message) {
        self.script.set_fallback(Ok(response));
    }

    /// Every request sent so far, oldest first.
    pub fn requests(&self) -> Vec<OutboundRequest> {
        self.script.seen()
    }

    pub fn last_request(&self) -> Option<OutboundRequest> {
        self.requests().pop()
    }
}

#[async_trait]
impl HttpClient for FakeHttpClient {
    async fn send(&self, request: OutboundRequest) -> Result<Message, HttpError> {
        self.script.answer(request)
    }
}
