use crate::script::Script;
use gw_core::Message;
use http_body_util::{BodyExt, Full};
use hyper::body::{Bytes, Incoming};
use hyper::service::service_fn;
use hyper::{Request, Response};
use hyper_util::rt::TokioIo;
use std::convert::Infallible;
use std::net::SocketAddr;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::net::TcpListener;
use tokio::task::JoinHandle;

type Shared = Arc<Script<Message, Message>>;
type Delay = Arc<Mutex<Duration>>;
type Versions = Arc<Mutex<Vec<String>>>;

/// A real HTTP/1.1 server on a random local port, standing in for a
/// backend. It answers from a script (queued responses in order, then
/// the fallback, an empty 200 unless changed) and logs every request it
/// receives. Dropping it closes the listener.
pub struct MockBackend {
    addr: SocketAddr,
    script: Shared,
    delay: Delay,
    versions: Versions,
    server: JoinHandle<()>,
}

impl MockBackend {
    pub async fn start() -> Self {
        let listener = TcpListener::bind(("127.0.0.1", 0))
            .await
            .expect("bind a local port");
        let addr = listener.local_addr().expect("local address");
        let script: Shared = Arc::new(Script::new(Message::response(200)));
        let (delay, versions) = (Delay::default(), Versions::default());
        let shared = (script.clone(), delay.clone(), versions.clone());
        let server = tokio::spawn(accept(listener, shared));
        MockBackend {
            addr,
            script,
            delay,
            versions,
            server,
        }
    }

    pub fn addr(&self) -> SocketAddr {
        self.addr
    }

    /// The base URL, such as `http://127.0.0.1:41873`, with no trailing slash.
    pub fn url(&self) -> String {
        format!("http://{}", self.addr)
    }

    /// Queues a response for the next unanswered request.
    pub fn respond_with(&self, response: Message) {
        self.script.queue(response);
    }

    /// The response given once the queue is empty.
    pub fn set_fallback(&self, response: Message) {
        self.script.set_fallback(response);
    }

    /// Wait this long before answering each request from now on.
    pub fn set_delay(&self, delay: Duration) {
        *self.delay.lock().unwrap_or_else(|e| e.into_inner()) = delay;
    }

    /// Every request received so far, oldest first. Query parameters are
    /// kept as sent, without percent-decoding.
    pub fn requests(&self) -> Vec<Message> {
        self.script.seen()
    }

    pub fn last_request(&self) -> Option<Message> {
        self.requests().pop()
    }

    /// The HTTP version of the last request, such as `HTTP/1.1`.
    pub fn last_version(&self) -> Option<String> {
        let versions = self.versions.lock().unwrap_or_else(|e| e.into_inner());
        versions.last().cloned()
    }
}

impl Drop for MockBackend {
    fn drop(&mut self) {
        self.server.abort();
    }
}

async fn accept(listener: TcpListener, shared: (Shared, Delay, Versions)) {
    while let Ok((stream, _)) = listener.accept().await {
        let shared = shared.clone();
        tokio::spawn(async move {
            let service = service_fn(move |request| handle(request, shared.clone()));
            let connection = hyper::server::conn::http1::Builder::new();
            let _ = connection
                .serve_connection(TokioIo::new(stream), service)
                .await;
        });
    }
}

async fn handle(
    request: Request<Incoming>,
    (script, delay, versions): (Shared, Delay, Versions),
) -> Result<Response<Full<Bytes>>, Infallible> {
    let (head, body) = request.into_parts();
    let version = format!("{:?}", head.version);
    versions
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .push(version);
    let mut received = Message::request(head.method.as_str(), head.uri.path());
    received.query = parse_query(head.uri.query().unwrap_or(""));
    for (name, value) in &head.headers {
        let value = String::from_utf8_lossy(value.as_bytes());
        received.headers.add(name.as_str(), &value);
    }
    if let Ok(collected) = body.collect().await {
        received.body = collected.to_bytes().to_vec();
    }
    let answer = script.answer(received);
    let wait = *delay.lock().unwrap_or_else(|e| e.into_inner());
    if !wait.is_zero() {
        tokio::time::sleep(wait).await;
    }
    Ok(to_response(answer))
}

fn parse_query(query: &str) -> Vec<(String, String)> {
    let pairs = query.split('&').filter(|pair| !pair.is_empty());
    pairs
        .map(|pair| pair.split_once('=').unwrap_or((pair, "")))
        .map(|(name, value)| (name.to_string(), value.to_string()))
        .collect()
}

/// A scripted response the server cannot send (a bad status or header)
/// is a mistake in the test, so it fails loudly.
fn to_response(message: Message) -> Response<Full<Bytes>> {
    let mut builder = Response::builder().status(message.status);
    for (name, value) in message.headers.iter() {
        builder = builder.header(name, value);
    }
    builder
        .body(Full::new(Bytes::from(message.body)))
        .expect("the scripted response is valid HTTP")
}
