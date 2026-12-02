//! A real HTTPS server on a random local port, standing in for a TLS
//! backend. It answers every request with 200 and records the request
//! and what the TLS handshake negotiated. Each connection carries one
//! request, so every request comes with its own handshake.

use crate::test_ca::Issued;
use gw_core::Message;
use http_body_util::{BodyExt, Full};
use hyper::body::{Bytes, Incoming};
use hyper::service::service_fn;
use hyper::{Request, Response};
use hyper_util::rt::TokioIo;
use std::convert::Infallible;
use std::net::SocketAddr;
use std::sync::{Arc, Mutex};
use tokio::net::TcpListener;
use tokio::task::JoinHandle;
use tokio_rustls::rustls::pki_types::pem::PemObject;
use tokio_rustls::rustls::pki_types::{CertificateDer, PrivateKeyDer};
use tokio_rustls::rustls::server::WebPkiClientVerifier;
use tokio_rustls::rustls::{version, HandshakeKind, RootCertStore, ServerConfig};
use tokio_rustls::TlsAcceptor;

#[derive(Debug, Clone, Default)]
pub struct TlsBackendOptions {
    /// PEM of the CA whose client certificates are required; none asked
    /// for when absent.
    pub client_ca_pem: Option<String>,
    /// Accept TLS 1.2 only.
    pub tls12_only: bool,
}

/// One request and the handshake of the connection it came on.
#[derive(Debug, Clone)]
pub struct TlsSeen {
    pub request: Message,
    pub client_cert_der: Option<Vec<u8>>,
    /// `TLSv1.2` or `TLSv1.3`.
    pub protocol: String,
    /// As Java names it, such as `TLS_AES_128_GCM_SHA256`.
    pub cipher: String,
    /// The handshake resumed an earlier session.
    pub resumed: bool,
}

type Log = Arc<Mutex<Vec<TlsSeen>>>;

pub struct TlsBackend {
    addr: SocketAddr,
    log: Log,
    server: JoinHandle<()>,
}

fn certs(pem: &str) -> Vec<CertificateDer<'static>> {
    let certs: Result<Vec<_>, _> = CertificateDer::pem_slice_iter(pem.as_bytes()).collect();
    certs.expect("valid certificates")
}

/// The server configuration of a TLS backend: `identity` as its
/// certificate, `options` for client certificates and versions.
pub fn server_config(identity: &Issued, options: &TlsBackendOptions) -> ServerConfig {
    let versions: &[&_] = match options.tls12_only {
        true => &[&version::TLS12],
        false => &[&version::TLS12, &version::TLS13],
    };
    let builder = ServerConfig::builder_with_protocol_versions(versions);
    let builder = match &options.client_ca_pem {
        None => builder.with_no_client_auth(),
        Some(pem) => {
            let mut roots = RootCertStore::empty();
            roots.add_parsable_certificates(certs(pem));
            let verifier = WebPkiClientVerifier::builder(Arc::new(roots)).build();
            builder.with_client_cert_verifier(verifier.expect("a client verifier"))
        }
    };
    let key = PrivateKeyDer::from_pem_slice(identity.key_pem.as_bytes()).expect("a key");
    let config = builder.with_single_cert(certs(&identity.cert_pem), key);
    config.expect("a server configuration")
}

impl TlsBackend {
    /// Serve with `identity` as the server certificate.
    pub async fn start(identity: &Issued, options: &TlsBackendOptions) -> TlsBackend {
        let listener = TcpListener::bind(("127.0.0.1", 0)).await;
        let listener = listener.expect("bind a local port");
        let addr = listener.local_addr().expect("local address");
        let acceptor = TlsAcceptor::from(Arc::new(server_config(identity, options)));
        let log = Log::default();
        let server = tokio::spawn(accept(listener, acceptor, log.clone()));
        TlsBackend { addr, log, server }
    }

    pub fn addr(&self) -> SocketAddr {
        self.addr
    }

    /// Every request received so far, oldest first.
    pub fn seen(&self) -> Vec<TlsSeen> {
        self.log.lock().unwrap_or_else(|e| e.into_inner()).clone()
    }
}

impl Drop for TlsBackend {
    fn drop(&mut self) {
        self.server.abort();
    }
}

async fn accept(listener: TcpListener, acceptor: TlsAcceptor, log: Log) {
    while let Ok((stream, _)) = listener.accept().await {
        let (acceptor, log) = (acceptor.clone(), log.clone());
        tokio::spawn(async move {
            let Ok(stream) = acceptor.accept(stream).await else {
                return;
            };
            let (_, session) = stream.get_ref();
            let peer = session.peer_certificates().and_then(|c| c.first());
            let cipher = session.negotiated_cipher_suite();
            let seen = TlsSeen {
                request: Message::default(),
                client_cert_der: peer.map(|c| c.to_vec()),
                protocol: format!("{:?}", session.protocol_version().expect("a version"))
                    .replace("TLSv1_", "TLSv1."),
                cipher: format!("{:?}", cipher.expect("a cipher suite").suite())
                    .replace("TLS13_", "TLS_"),
                resumed: session.handshake_kind() == Some(HandshakeKind::Resumed),
            };
            let service = service_fn(move |request| handle(request, seen.clone(), log.clone()));
            // One request per connection, so each request shows a handshake.
            let mut connection = hyper::server::conn::http1::Builder::new();
            connection.keep_alive(false);
            let _ = connection
                .serve_connection(TokioIo::new(stream), service)
                .await;
        });
    }
}

async fn handle(
    request: Request<Incoming>,
    mut seen: TlsSeen,
    log: Log,
) -> Result<Response<Full<Bytes>>, Infallible> {
    let (head, body) = request.into_parts();
    let mut received = Message::request(head.method.as_str(), head.uri.path());
    for (name, value) in &head.headers {
        let value = String::from_utf8_lossy(value.as_bytes());
        received.headers.add(name.as_str(), &value);
    }
    if let Ok(collected) = body.collect().await {
        received.body = collected.to_bytes().to_vec();
    }
    seen.request = received;
    log.lock().unwrap_or_else(|e| e.into_inner()).push(seen);
    Ok(Response::new(Full::new(Bytes::from_static(b"tls backend"))))
}
