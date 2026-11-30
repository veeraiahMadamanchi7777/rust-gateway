use crate::script::Script;
use gw_core::Message;
use http_body_util::{BodyExt, Full};
use hyper::body::{Bytes, Incoming};
use hyper::service::service_fn;
use hyper::{Request, Response};
use hyper_util::rt::TokioIo;
use std::convert::Infallible;
use std::net::SocketAddr;
use std::sync::Arc;
use tokio::net::TcpListener;
use tokio::task::JoinHandle;

type Shared = Arc<Script<Message, Message>>;

/// A real HTTP/1.1 server on a random local port, standing in for a
/// backend. It answers from a script (queued responses in order, then
/// the fallback, an empty 200 unless changed) and logs every request it
/// receives. Dropping it closes the listener.
pub struct MockBackend {
    addr: SocketAddr,
    script: Shared,
    server: JoinHandle<()>,
}

impl MockBackend {
    pub async fn start() -> Self {
        let listener = TcpListener::bind(("127.0.0.1", 0))
            .await
            .expect("bind a local port");
        let addr = listener.local_addr().expect("local address");
        let script: Shared = Arc::new(Script::new(Message::response(200)));
        let server = tokio::spawn(accept(listener, script.clone()));
        MockBackend {
            addr,
            script,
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

    /// Every request received so far, oldest first. Query parameters are
    /// kept as sent, without percent-decoding.
    pub fn requests(&self) -> Vec<Message> {
        self.script.seen()
    }

    pub fn last_request(&self) -> Option<Message> {
        self.requests().pop()
    }
}

impl Drop for MockBackend {
    fn drop(&mut self) {
        self.server.abort();
    }
}

async fn accept(listener: TcpListener, script: Shared) {
    while let Ok((stream, _)) = listener.accept().await {
        let script = script.clone();
        tokio::spawn(async move {
            let service = service_fn(move |request| handle(request, script.clone()));
            let connection = hyper::server::conn::http1::Builder::new();
            let _ = connection
                .serve_connection(TokioIo::new(stream), service)
                .await;
        });
    }
}

async fn handle(
    request: Request<Incoming>,
    script: Shared,
) -> Result<Response<Full<Bytes>>, Infallible> {
    let (head, body) = request.into_parts();
    let mut received = Message::request(head.method.as_str(), head.uri.path());
    received.query = parse_query(head.uri.query().unwrap_or(""));
    for (name, value) in &head.headers {
        let value = String::from_utf8_lossy(value.as_bytes());
        received.headers.add(name.as_str(), &value);
    }
    if let Ok(collected) = body.collect().await {
        received.body = collected.to_bytes().to_vec();
    }
    Ok(to_response(script.answer(received)))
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
