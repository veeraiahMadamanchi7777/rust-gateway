//! The outbound HTTP client of a scenario's gateway. A call to a real
//! host (`https://api.example.com/...`, as an unchanged Apigee bundle
//! names it) is sent to the scenario's mock backend instead; a call to a
//! loopback address is left alone, so a scenario may run backends of its
//! own. Once the scenario has started a TLS backend, `https` calls to a
//! real host go to that one, still over TLS. Every original URL is
//! recorded.

use async_trait::async_trait;
use gw_core::ports::{Answer, Exchange, HttpClient, HttpError, OutboundRequest};
use gw_core::Message;
use gw_runtime::HyperClient;
use std::net::SocketAddr;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;

pub struct Reroute {
    inner: HyperClient,
    backend: SocketAddr,
    /// A local port nothing listens on.
    dead: SocketAddr,
    down: AtomicBool,
    /// The scenario's TLS backend, once it has one.
    tls_backend: Mutex<Option<SocketAddr>>,
    called: Mutex<Vec<String>>,
}

/// `(host[:port], path and query)` of an absolute URL.
fn split(url: &str) -> (&str, &str) {
    let rest = url.split_once("://").map_or(url, |(_, rest)| rest);
    let end = rest.find(['/', '?']).unwrap_or(rest.len());
    rest.split_at(end)
}

fn is_loopback(authority: &str) -> bool {
    let host = authority.rsplit_once(':').map_or(authority, |(h, _)| h);
    matches!(host, "127.0.0.1" | "localhost" | "[::1]")
}

impl Reroute {
    pub fn new(backend: SocketAddr, dead: SocketAddr) -> Self {
        Reroute {
            inner: HyperClient::new(),
            backend,
            dead,
            down: AtomicBool::new(false),
            tls_backend: Mutex::default(),
            called: Mutex::default(),
        }
    }

    /// From now on calls meant for the mock backend are refused.
    pub fn take_backend_down(&self) {
        self.down.store(true, Ordering::SeqCst);
    }

    /// From now on `https` calls to a real host go to this TLS backend,
    /// addressed as `localhost`.
    pub fn send_https_to(&self, backend: SocketAddr) {
        *self.tls_backend.lock().unwrap() = Some(backend);
    }

    /// Every URL the gateway called, as the bundle named it.
    pub fn called(&self) -> Vec<String> {
        self.called.lock().unwrap().clone()
    }

    fn destination(&self, url: &str) -> String {
        let (authority, rest) = split(url);
        let to_backend = !is_loopback(authority) || authority == self.backend.to_string();
        let tls = *self.tls_backend.lock().unwrap();
        if let (Some(tls), true) = (tls, url.starts_with("https://") && !is_loopback(authority)) {
            return format!("https://localhost:{}{rest}", tls.port());
        }
        match (to_backend, self.down.load(Ordering::SeqCst)) {
            (true, true) => format!("http://{}{rest}", self.dead),
            (true, false) => format!("http://{}{rest}", self.backend),
            (false, _) => url.to_string(),
        }
    }
}

#[async_trait]
impl HttpClient for Reroute {
    async fn send(&self, mut request: OutboundRequest) -> Result<Message, HttpError> {
        self.called.lock().unwrap().push(request.url.clone());
        request.url = self.destination(&request.url);
        self.inner.send(request).await
    }

    async fn exchange(&self, mut exchange: Exchange) -> Result<Answer, HttpError> {
        let url = &mut exchange.request.url;
        self.called.lock().unwrap().push(url.clone());
        *url = self.destination(url);
        self.inner.exchange(exchange).await
    }
}
