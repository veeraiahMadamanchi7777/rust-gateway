//! A proxy called through a LocalTargetConnection sees a local client
//! address, not the original client's.
//! Apigee: api-platform/fundamentals/connecting-proxies-other-proxies#chainedproxiesapiproductsandsecurity
//! ("In the case of a call made with chaining, the IP address will be local.")

mod support;

use support::*;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpSocket;

/// The response to a GET sent from the address 127.0.0.2.
async fn get_from_another_address(gw: &Gw, path: &str) -> String {
    let socket = TcpSocket::new_v4().unwrap();
    socket.bind("127.0.0.2:0".parse().unwrap()).unwrap();
    let mut stream = socket.connect(gw.addr).await.unwrap();
    let request = format!("GET {path} HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n");
    stream.write_all(request.as_bytes()).await.unwrap();
    let mut reply = String::new();
    stream.read_to_string(&mut reply).await.unwrap();
    reply.to_ascii_lowercase()
}

#[tokio::test]
async fn the_chained_proxy_sees_a_local_client_ip() {
    let backend = Backend::start("inner-backend").await;
    let inner = proxy("inner", "/inner")
        .policy(show("show", &["client.ip"]))
        .endpoint(|e| e.post_flow.response = steps(&["show"]))
        .target(target("default", &backend.url()))
        .build();
    let local = parent("LocalTargetConnection", vec![node("APIProxy", "inner")]);
    let mut endpoint = target("default", "unused");
    endpoint.connection = gw_bundle::TargetConnection::Local(local);
    let outer = proxy("outer", "/outer").target(endpoint).build();
    let direct = start(spec(vec![inner.clone()])).await;
    let chained = start(spec(vec![inner, outer])).await;

    let seen_directly = get_from_another_address(&direct, "/inner/items").await;
    let seen_chained = get_from_another_address(&chained, "/outer/items").await;

    assert!(
        seen_directly.contains("x-var-client.ip: 127.0.0.2"),
        "{seen_directly}"
    );
    assert!(
        seen_chained.contains("x-var-client.ip: 127.0.0.1"),
        "{seen_chained}"
    );
}
