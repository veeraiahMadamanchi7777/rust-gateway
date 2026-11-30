//! The listener speaks HTTP/1.1 and HTTP/2, in the clear and over TLS.

mod support;

use gw_runtime::{serve, tls_acceptor, Gateway};
use http_body_util::{BodyExt, Empty};
use hyper::body::Bytes;
use hyper_util::client::legacy::Client;
use hyper_util::rt::{TokioExecutor, TokioIo};
use std::sync::Arc;
use support::*;
use tokio_rustls::rustls::pki_types::{CertificateDer, ServerName};
use tokio_rustls::rustls::{ClientConfig, RootCertStore};
use tokio_rustls::TlsConnector;

async fn gateway_to(backend: &Backend) -> Gw {
    let proxy = proxy("l", "/l")
        .target(target("default", &backend.url()))
        .build();
    start(spec(vec![proxy])).await
}

#[tokio::test]
async fn http2_without_tls_is_served_on_the_same_port() {
    let backend = Backend::start("b").await;
    let gw = gateway_to(&backend).await;
    let client: Client<_, Empty<Bytes>> = Client::builder(TokioExecutor::new())
        .http2_only(true)
        .build_http();

    let response = client.get(gw.url("/l/x").parse().unwrap()).await.unwrap();

    assert_eq!(response.version(), http::Version::HTTP_2);
    assert_eq!(response.status(), 200);
    assert_eq!(response.headers()["x-seen-uri"], "/x");
}

#[tokio::test]
async fn the_verb_reaches_the_backend() {
    let backend = Backend::start("b").await;
    let gw = gateway_to(&backend).await;

    let reply = call("PUT", &gw.url("/l"), &[("content-type", "text/plain")]).await;

    assert_eq!(reply.header("x-seen-verb"), "PUT");
}

fn tls_client(cert: CertificateDer<'static>) -> TlsConnector {
    let mut roots = RootCertStore::empty();
    roots.add(cert).unwrap();
    let mut config = ClientConfig::builder()
        .with_root_certificates(roots)
        .with_no_client_auth();
    config.alpn_protocols = vec![b"h2".to_vec()];
    TlsConnector::from(Arc::new(config))
}

#[tokio::test]
async fn tls_with_http2_by_alpn() {
    let backend = Backend::start("secure").await;
    let gw = gateway_to(&backend).await;
    let key = rcgen::generate_simple_self_signed(vec!["localhost".to_string()]).unwrap();
    let acceptor = tls_acceptor(
        key.cert.pem().as_bytes(),
        key.key_pair.serialize_pem().as_bytes(),
    );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let server = serve(
        listener,
        Arc::new(Gateway::new(gw.handle.clone())),
        Some(acceptor.unwrap()),
    );

    let tcp = tokio::net::TcpStream::connect(server.addr).await.unwrap();
    let name = ServerName::try_from("localhost").unwrap();
    let stream = tls_client(key.cert.der().clone())
        .connect(name, tcp)
        .await
        .unwrap();
    let handshake =
        hyper::client::conn::http2::handshake(TokioExecutor::new(), TokioIo::new(stream));
    let (mut sender, connection) = handshake.await.unwrap();
    tokio::spawn(connection);
    let request = http::Request::get("https://localhost/l/tls")
        .body(Empty::<Bytes>::new())
        .unwrap();
    let response = sender.send_request(request).await.unwrap();

    assert_eq!(response.status(), 200);
    let body = response.into_body().collect().await.unwrap().to_bytes();
    assert_eq!(body, "secure");
}

#[test]
fn a_bad_certificate_is_reported() {
    assert!(tls_acceptor(b"not a certificate", b"not a key").is_err());
}
