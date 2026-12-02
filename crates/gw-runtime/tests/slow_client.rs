//! A client that stops sending its request body: Apigee answers 408
//! Request Timeout when a timeout happens while reading the request
//! from ingress.
//! Apigee: reference/endpoint-properties-reference (`io.timeout.millis`).
//! The proxy endpoint's own `io.timeout.millis` bounding the read is
//! @assumed: the page lists the property for target endpoints only.

mod support;

use std::time::Duration;
use support::*;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;

const HEAD: &str = "POST /slow HTTP/1.1\r\nHost: localhost\r\nContent-Length: 10\r\n\r\n";

async fn gateway(io_timeout: Option<&str>) -> Gw {
    let target = target("default", "http://127.0.0.1:9/unreachable");
    let proxy = proxy("slow", "/slow").target(target).endpoint(|endpoint| {
        if let Some(millis) = io_timeout {
            let name = "io.timeout.millis".to_string();
            endpoint.properties.insert(name, millis.to_string());
        }
    });
    start(spec(vec![proxy.build()])).await
}

/// The status line of the answer, or None when nothing came within `wait`.
async fn answer(client: &mut TcpStream, wait: Duration) -> Option<String> {
    let mut buffer = [0u8; 1024];
    let read = tokio::time::timeout(wait, client.read(&mut buffer)).await;
    let read = read.ok()?.ok()?;
    let text = String::from_utf8_lossy(&buffer[..read]).to_string();
    text.lines().next().map(str::to_string)
}

#[tokio::test]
async fn a_client_that_stops_sending_its_body_gets_408() {
    let gw = gateway(Some("300")).await;
    let mut client = TcpStream::connect(gw.addr).await.unwrap();
    client.write_all(HEAD.as_bytes()).await.unwrap();
    client.write_all(b"abc").await.unwrap();
    let status = answer(&mut client, Duration::from_secs(3)).await;
    assert_eq!(status.as_deref(), Some("HTTP/1.1 408 Request Timeout"));
}

#[tokio::test]
async fn a_slow_client_within_the_timeout_is_not_cut_off() {
    let gw = gateway(Some("2000")).await;
    let mut client = TcpStream::connect(gw.addr).await.unwrap();
    client.write_all(HEAD.as_bytes()).await.unwrap();
    client.write_all(b"abc").await.unwrap();
    tokio::time::sleep(Duration::from_millis(300)).await;
    client.write_all(b"defghij").await.unwrap();
    let status = answer(&mut client, Duration::from_secs(5)).await;
    let status = status.unwrap_or_default();
    assert!(!status.contains("408"), "{status}");
}
