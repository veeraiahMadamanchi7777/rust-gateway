//! A backend server for the gateway to call. It answers every request with
//! its own name and echoes what it received in response headers.

use http_body_util::Full;
use hyper::body::{Bytes, Incoming};
use hyper::service::service_fn;
use hyper::{Request, Response};
use hyper_util::rt::{TokioExecutor, TokioIo};
use hyper_util::server::conn::auto::Builder;
use std::convert::Infallible;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use tokio::net::TcpListener;
use tokio::task::{JoinHandle, JoinSet};

pub struct Backend {
    pub port: u16,
    hits: Arc<AtomicUsize>,
    task: JoinHandle<()>,
}

/// A local port on which nothing listens.
pub async fn dead_port() -> u16 {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    listener.local_addr().unwrap().port()
}

impl Backend {
    pub async fn start(name: &str) -> Backend {
        Backend::start_on(0, name).await
    }

    pub async fn start_on(port: u16, name: &str) -> Backend {
        let listener = TcpListener::bind(("127.0.0.1", port)).await.unwrap();
        let port = listener.local_addr().unwrap().port();
        let hits = Arc::new(AtomicUsize::new(0));
        let task = tokio::spawn(accept(listener, name.to_string(), hits.clone()));
        Backend { port, hits, task }
    }

    pub fn url(&self) -> String {
        format!("http://127.0.0.1:{}", self.port)
    }

    pub fn hits(&self) -> usize {
        self.hits.load(Ordering::SeqCst)
    }

    /// Stop listening and drop every open connection.
    pub async fn stop(self) {
        self.task.abort();
        let _ = self.task.await;
    }
}

async fn accept(listener: TcpListener, name: String, hits: Arc<AtomicUsize>) {
    let mut connections = JoinSet::new();
    loop {
        let Ok((stream, _)) = listener.accept().await else {
            return;
        };
        let (name, hits) = (name.clone(), hits.clone());
        connections.spawn(async move {
            let service = service_fn(move |request| answer(request, name.clone(), hits.clone()));
            let builder = Builder::new(TokioExecutor::new());
            let _ = builder
                .serve_connection(TokioIo::new(stream), service)
                .await;
        });
    }
}

fn header(request: &Request<Incoming>, name: &str) -> String {
    let value = request.headers().get(name).and_then(|v| v.to_str().ok());
    value.unwrap_or_default().to_string()
}

/// `/status/NNN` anywhere in the path answers with that status, and
/// `/only/NAME` with 500 on every backend but the one of that name.
fn status_for(path: &str, name: &str) -> u16 {
    if let Some(only) = path.split("/only/").nth(1) {
        return if only == name { 200 } else { 500 };
    }
    let wanted = path.split("/status/").nth(1);
    wanted.and_then(|s| s.parse().ok()).unwrap_or(200)
}

async fn answer(
    request: Request<Incoming>,
    name: String,
    hits: Arc<AtomicUsize>,
) -> Result<Response<Full<Bytes>>, Infallible> {
    hits.fetch_add(1, Ordering::SeqCst);
    let uri = request.uri().to_string();
    let response = Response::builder()
        .status(status_for(request.uri().path(), &name))
        .header("x-backend", &name)
        .header("x-seen-uri", uri)
        .header("x-seen-marks", header(&request, "x-marks"))
        .header("x-seen-verb", request.method().as_str())
        .body(Full::new(Bytes::from(name)))
        .unwrap();
    Ok(response)
}
