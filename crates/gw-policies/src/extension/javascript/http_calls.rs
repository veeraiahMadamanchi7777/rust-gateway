//! The native side of `httpClient`: requests are sent on the gateway's
//! runtime as soon as the script asks, and the script collects the
//! outcomes, waiting for them only when it says so.

use gw_core::ports::{ConnectOptions, Exchange, HttpClient, OutboundRequest, TlsOptions};
use gw_core::Message;
use serde_json::{json, Value as Json};
use std::collections::HashMap;
use std::sync::mpsc::{channel, Receiver, RecvTimeoutError, Sender};
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::runtime::{Handle, RuntimeFlavor};

type Outcome = (u32, Result<Message, String>);

/// The TLS options of the policy's `<SSLInfo>` for `https` calls, or why
/// they could not be resolved (every `https` call then fails with it).
pub type CalloutTls = Result<Option<TlsOptions>, String>;

pub struct HttpCalls {
    client: Option<Arc<dyn HttpClient>>,
    sender: Sender<Outcome>,
    arrivals: Receiver<Outcome>,
    /// Outcomes that arrived and were not handed to the script yet.
    arrived: HashMap<u32, Json>,
    next_id: u32,
    timeout: Duration,
    tls: CalloutTls,
}

fn outcome_json(id: u32, outcome: Result<Message, String>) -> Json {
    match outcome {
        Err(error) => json!({"id": id, "ok": false, "error": error}),
        Ok(response) => {
            let headers: Vec<_> = response.headers.iter().collect();
            json!({
                "id": id, "ok": true, "status": response.status, "reason": response.reason,
                "headers": headers, "body": response.content(),
            })
        }
    }
}

fn request(wire: &Json) -> Option<(String, Message)> {
    let text = |name: &str| wire.get(name).and_then(Json::as_str);
    let mut message = Message::request(text("method")?, "");
    for (name, value) in wire.get("headers")?.as_object()? {
        message.headers.set(name, value.as_str()?);
    }
    message.body = text("body")?.as_bytes().to_vec();
    Some((text("url")?.to_string(), message))
}

/// One call; with TLS options it goes through `exchange`, which applies them.
async fn call(
    client: Arc<dyn HttpClient>,
    request: OutboundRequest,
    tls: Option<TlsOptions>,
) -> Result<Message, String> {
    let Some(tls) = tls else {
        return client.send(request).await.map_err(|e| e.to_string());
    };
    let exchange = Exchange {
        request,
        options: ConnectOptions {
            tls: Some(tls),
            ..ConnectOptions::default()
        },
        body: None,
        stream_response: false,
    };
    let answer = client.exchange(exchange).await.map_err(|e| e.to_string())?;
    Ok(answer.message)
}

impl HttpCalls {
    /// `timeout` bounds each request: a little over the script's time limit.
    pub fn new(client: Option<Arc<dyn HttpClient>>, timeout: Duration, tls: CalloutTls) -> Self {
        let (sender, arrivals) = channel();
        HttpCalls {
            client,
            sender,
            arrivals,
            arrived: HashMap::new(),
            next_id: 0,
            timeout,
            tls,
        }
    }

    /// Start a request (given as JSON: url, method, headers, body) and
    /// return the id of its exchange.
    pub fn send(&mut self, wire: &str) -> Result<u32, String> {
        let wire: Json = serde_json::from_str(wire).map_err(|e| e.to_string())?;
        let (url, message) = request(&wire).ok_or("httpClient: the request is not complete")?;
        let client = self.client.clone();
        let client = client.ok_or("httpClient: outbound HTTP is not available here")?;
        let handle = Handle::try_current().map_err(|e| format!("httpClient: {e}"))?;
        let tls = self.tls_for(&url)?;
        self.next_id += 1;
        let (id, sender, timeout) = (self.next_id, self.sender.clone(), self.timeout);
        let request = OutboundRequest {
            url,
            message,
            timeout,
        };
        handle.spawn(async move {
            let _ = sender.send((id, call(client, request, tls).await));
        });
        Ok(id)
    }

    /// The `<SSLInfo>` options for a call to `url`: `https` only.
    fn tls_for(&self, url: &str) -> Result<Option<TlsOptions>, String> {
        if !url.starts_with("https://") {
            return Ok(None);
        }
        self.tls.clone().map_err(|e| format!("httpClient: {e}"))
    }

    fn keep(&mut self, (id, outcome): Outcome) -> u32 {
        self.arrived.insert(id, outcome_json(id, outcome));
        id
    }

    /// The outcome of an exchange if it has arrived, without waiting.
    pub fn poll(&mut self, id: u32) -> Option<Json> {
        while let Ok(outcome) = self.arrivals.try_recv() {
            self.keep(outcome);
        }
        self.arrived.remove(&id)
    }

    /// Wait for the next outcome, until the deadline. The thread blocks
    /// (as `waitForComplete()` says it does); on the multi-threaded
    /// runtime the other tasks of this worker move away first.
    fn next(&mut self, deadline: Instant) -> Result<u32, String> {
        let left = deadline.saturating_duration_since(Instant::now());
        let arrivals = &self.arrivals;
        let wait = || arrivals.recv_timeout(left);
        let multi = Handle::try_current()
            .is_ok_and(|handle| handle.runtime_flavor() == RuntimeFlavor::MultiThread);
        let outcome = match multi {
            true => tokio::task::block_in_place(wait),
            false => wait(),
        };
        match outcome {
            Ok(outcome) => Ok(self.keep(outcome)),
            Err(RecvTimeoutError::Timeout) => Err("httpClient: the time limit was reached".into()),
            Err(RecvTimeoutError::Disconnected) => Err("httpClient: no request is pending".into()),
        }
    }

    /// Wait for one exchange.
    pub fn wait(&mut self, id: u32, deadline: Instant) -> Result<Json, String> {
        loop {
            if let Some(outcome) = self.poll(id) {
                return Ok(outcome);
            }
            self.next(deadline)?;
        }
    }

    /// Wait for whichever exchange finishes next.
    pub fn any(&mut self, deadline: Instant) -> Result<Json, String> {
        self.poll(0);
        let id = match self.arrived.keys().next() {
            Some(id) => *id,
            None => self.next(deadline)?,
        };
        self.arrived.remove(&id).ok_or_else(|| "lost".to_string())
    }
}
