//! The accept loop and its shutdown: stop accepting, let the requests in
//! flight finish for a grace period, then close what is left.

use super::respond;
use crate::engine::Gateway;
use hyper::service::service_fn;
use hyper_util::rt::{TokioExecutor, TokioIo};
use hyper_util::server::conn::auto::Builder;
use hyper_util::server::graceful::{GracefulShutdown, Watcher};
use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;
use tokio::io::{AsyncRead, AsyncWrite};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::watch;
use tokio::task::JoinSet;
use tokio_rustls::TlsAcceptor;

/// Work left after a response was sent (PostClientFlow), which a
/// shutdown waits for within its grace period.
pub type AfterTasks = tokio_util::task::TaskTracker;

pub struct Accepting {
    pub listener: TcpListener,
    pub gateway: Arc<Gateway>,
    pub tls: Option<TlsAcceptor>,
    /// Set to the grace period when the listener is told to stop.
    pub stop: watch::Receiver<Option<Duration>>,
    pub done: watch::Sender<bool>,
    pub after: AfterTasks,
}

pub async fn run(mut accepting: Accepting) {
    let graceful = GracefulShutdown::new();
    let mut connections = JoinSet::new();
    let grace = loop {
        tokio::select! {
            accepted = accepting.listener.accept() => {
                if let Ok((stream, peer)) = accepted {
                    let serving = serve(&accepting, stream, peer, graceful.watcher());
                    connections.spawn(serving);
                }
                while connections.try_join_next().is_some() {}
            }
            _ = accepting.stop.changed() => break *accepting.stop.borrow(),
        }
    };
    drop(accepting.listener);
    let grace = grace.unwrap_or_default();
    let after = accepting.after.clone();
    let drained = async move {
        graceful.shutdown().await;
        after.close();
        after.wait().await;
    };
    let _ = tokio::time::timeout(grace, drained).await;
    connections.shutdown().await;
    let _ = accepting.done.send(true);
}

/// One connection, from the TLS handshake (if any) to its end.
fn serve(
    accepting: &Accepting,
    stream: TcpStream,
    peer: SocketAddr,
    watcher: Watcher,
) -> impl std::future::Future<Output = ()> + Send + 'static {
    let _ = stream.set_nodelay(true);
    let (tls, after) = (accepting.tls.clone(), accepting.after.clone());
    let serving = Serving {
        gateway: accepting.gateway.clone(),
        peer,
        after,
    };
    async move {
        match tls {
            None => connection(stream, serving, "http", watcher).await,
            Some(acceptor) => {
                if let Ok(stream) = acceptor.accept(stream).await {
                    connection(stream, serving, "https", watcher).await;
                }
            }
        }
    }
}

/// What every request on one connection shares.
#[derive(Clone)]
pub struct Serving {
    pub gateway: Arc<Gateway>,
    pub peer: SocketAddr,
    pub after: AfterTasks,
}

async fn connection<S>(stream: S, serving: Serving, scheme: &'static str, watcher: Watcher)
where
    S: AsyncRead + AsyncWrite + Unpin + Send + 'static,
{
    let service = service_fn(move |request| respond(request, serving.clone(), scheme));
    let builder = Builder::new(TokioExecutor::new());
    let serving = builder.serve_connection_with_upgrades(TokioIo::new(stream), service);
    let _ = watcher.watch(serving.into_owned()).await;
}
