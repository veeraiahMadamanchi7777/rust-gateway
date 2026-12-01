//! The HTTP listener: hyper 1 on tokio, HTTP/1.1 and HTTP/2 on the same
//! port, optionally behind TLS.

mod accept;
mod convert;
mod tls;

pub use tls::tls_acceptor;

use crate::body::{IncomingReader, Outgoing};
use crate::engine::Gateway;
use gw_core::ports::BodyStream;
use hyper::body::Incoming;
use hyper::{Request, Response};
use std::convert::Infallible;
use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;
use tokio::net::TcpListener;
use tokio::sync::watch;
use tokio::task::JoinHandle;
use tokio_rustls::TlsAcceptor;

/// A running listener. Dropping it stops accepting connections.
pub struct ServerHandle {
    pub addr: SocketAddr,
    task: JoinHandle<()>,
    stop: watch::Sender<Option<Duration>>,
    done: watch::Receiver<bool>,
}

impl ServerHandle {
    /// Stop at once: nothing more is accepted and open connections close.
    pub fn shutdown(&self) {
        self.task.abort();
    }

    /// Stop accepting, let the requests in flight finish for up to
    /// `grace`, then close the connections that are left. Returns when
    /// the listener has stopped.
    pub async fn shutdown_gracefully(&self, grace: Duration) {
        let _ = self.stop.send(Some(grace));
        let mut done = self.done.clone();
        let _ = done.wait_for(|stopped| *stopped).await;
    }
}

impl Drop for ServerHandle {
    fn drop(&mut self) {
        self.task.abort();
    }
}

/// Serve the gateway on an already bound listener. With an acceptor the
/// port speaks TLS (HTTP/2 by ALPN); without, plain HTTP/1.1 and h2c.
pub fn serve(
    listener: TcpListener,
    gateway: Arc<Gateway>,
    tls: Option<TlsAcceptor>,
) -> ServerHandle {
    let addr = listener
        .local_addr()
        .expect("a bound listener has an address");
    let (stop, stopping) = watch::channel(None);
    let (finished, done) = watch::channel(false);
    let accepting = accept::Accepting {
        listener,
        gateway,
        tls,
        stop: stopping,
        done: finished,
        after: accept::AfterTasks::new(),
    };
    let task = tokio::spawn(accept::run(accepting));
    ServerHandle {
        addr,
        task,
        stop,
        done,
    }
}

/// The body is handed on unread: the proxy endpoint that takes the
/// request decides whether to buffer or stream it.
async fn respond(
    request: Request<Incoming>,
    serving: accept::Serving,
    scheme: &'static str,
) -> Result<Response<Outgoing>, Infallible> {
    let (parts, body) = request.into_parts();
    let client = convert::client_info(&parts, serving.peer, scheme);
    let body: BodyStream = Box::new(IncomingReader(body));
    let message = convert::to_message(&parts);
    let handled = serving
        .gateway
        .handle_stream(message, Some(body), client)
        .await;
    if let Some(after) = handled.after {
        serving.after.spawn(after.run());
    }
    Ok(convert::to_response(handled.response, handled.body))
}
