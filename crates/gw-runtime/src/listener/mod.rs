//! The HTTP listener: hyper 1 on tokio, HTTP/1.1 and HTTP/2 on the same
//! port, optionally behind TLS.

mod convert;
mod tls;

pub use tls::tls_acceptor;

use crate::engine::Gateway;
use bytes::Bytes;
use http_body_util::{BodyExt, Full};
use hyper::body::Incoming;
use hyper::service::service_fn;
use hyper::{Request, Response};
use hyper_util::rt::{TokioExecutor, TokioIo};
use hyper_util::server::conn::auto::Builder;
use std::convert::Infallible;
use std::net::SocketAddr;
use std::sync::Arc;
use tokio::io::{AsyncRead, AsyncWrite};
use tokio::net::TcpListener;
use tokio::task::JoinHandle;
use tokio_rustls::TlsAcceptor;

/// A running listener. Dropping it stops accepting connections.
pub struct ServerHandle {
    pub addr: SocketAddr,
    task: JoinHandle<()>,
}

impl ServerHandle {
    pub fn shutdown(&self) {
        self.task.abort();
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
    let task = tokio::spawn(accept(listener, gateway, tls));
    ServerHandle { addr, task }
}

async fn accept(listener: TcpListener, gateway: Arc<Gateway>, tls: Option<TlsAcceptor>) {
    loop {
        let Ok((stream, peer)) = listener.accept().await else {
            continue;
        };
        let _ = stream.set_nodelay(true);
        let gateway = gateway.clone();
        match tls.clone() {
            None => drop(tokio::spawn(connection(stream, peer, gateway, "http"))),
            Some(acceptor) => drop(tokio::spawn(async move {
                if let Ok(stream) = acceptor.accept(stream).await {
                    connection(stream, peer, gateway, "https").await;
                }
            })),
        }
    }
}

async fn connection<S>(stream: S, peer: SocketAddr, gateway: Arc<Gateway>, scheme: &'static str)
where
    S: AsyncRead + AsyncWrite + Unpin + Send + 'static,
{
    let service = service_fn(move |request| respond(request, peer, gateway.clone(), scheme));
    let builder = Builder::new(TokioExecutor::new());
    let _ = builder
        .serve_connection(TokioIo::new(stream), service)
        .await;
}

async fn respond(
    request: Request<Incoming>,
    peer: SocketAddr,
    gateway: Arc<Gateway>,
    scheme: &'static str,
) -> Result<Response<Full<Bytes>>, Infallible> {
    let (parts, body) = request.into_parts();
    let body = match body.collect().await {
        Ok(collected) => collected.to_bytes(),
        Err(_) => return Ok(convert::bad_request()),
    };
    let client = convert::client_info(&parts, peer, scheme);
    let handled = gateway
        .handle(convert::to_message(&parts, body), client)
        .await;
    if let Some(after) = handled.after {
        tokio::spawn(after.run());
    }
    Ok(convert::to_response(handled.response))
}
