//! Streaming for real: with `request.streaming.enabled` the backend sees
//! the start of a request body while the client is still sending it, and
//! with `response.streaming.enabled` the client sees the start of the
//! response while the backend is still sending. Without, neither does.

mod support;

use std::time::Duration;
use support::*;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::mpsc;

const HEAD: &str = "POST /s HTTP/1.1\r\nHost: localhost\r\nTransfer-Encoding: chunked\r\n\r\n";
const FIRST: &str = "b\r\nfirst-chunk\r\n";
const LAST: &str = "a\r\nlast-chunk\r\n0\r\n\r\n";
const REPLY: &str = "HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n5\r\nearly\r\n";

/// Read from `stream` until `marker` has gone by.
async fn read_until(stream: &mut TcpStream, marker: &str) -> String {
    read_on(stream, String::new(), marker).await
}

/// As `read_until`, counting what was already `seen`.
async fn read_on(stream: &mut TcpStream, mut seen: String, marker: &str) -> String {
    let mut buffer = [0u8; 4096];
    while !seen.contains(marker) {
        let read = stream.read(&mut buffer).await.expect("readable");
        assert!(read > 0, "closed before `{marker}`: {seen}");
        seen.push_str(&String::from_utf8_lossy(&buffer[..read]));
    }
    seen
}

/// A backend that reports when the first chunk arrives, answers with
/// the start of a chunked response once the request is complete, and
/// finishes the response only when told to.
async fn backend(first: mpsc::Sender<()>, mut finish: mpsc::Receiver<()>) -> u16 {
    let listener = TcpListener::bind(("127.0.0.1", 0)).await.unwrap();
    let port = listener.local_addr().unwrap().port();
    tokio::spawn(async move {
        let (mut stream, _) = listener.accept().await.unwrap();
        let seen = read_until(&mut stream, "first-chunk").await;
        first.send(()).await.unwrap();
        read_on(&mut stream, seen, "last-chunk").await;
        stream.write_all(REPLY.as_bytes()).await.unwrap();
        finish.recv().await;
        let _ = stream.write_all(b"4\r\nlate\r\n0\r\n\r\n").await;
    });
    port
}

fn property(name: &str, value: &str) -> gw_core::Element {
    with_attr(node("Property", value), "name", name)
}

async fn gateway(port: u16, streaming: &str) -> Gw {
    let names = ["request.streaming.enabled", "response.streaming.enabled"];
    let properties: Vec<_> = names.iter().map(|n| property(n, streaming)).collect();
    let url = node("URL", &format!("http://127.0.0.1:{port}"));
    let mut target = target("default", "unused");
    target.connection = connection(vec![url, parent("Properties", properties)]);
    let proxy = proxy("s", "/s").target(target).endpoint(|endpoint| {
        for name in names {
            let value = streaming.to_string();
            endpoint.properties.insert(name.to_string(), value);
        }
    });
    start(spec(vec![proxy.build()])).await
}

async fn arrives(signal: &mut mpsc::Receiver<()>) -> bool {
    let wait = Duration::from_millis(400);
    matches!(
        tokio::time::timeout(wait, signal.recv()).await,
        Ok(Some(()))
    )
}

#[tokio::test]
async fn with_streaming_each_side_sees_the_body_while_it_is_still_being_sent() {
    let (first, mut first_seen) = mpsc::channel(1);
    let (finish, finishing) = mpsc::channel(1);
    let gw = gateway(backend(first, finishing).await, "true").await;
    let mut client = TcpStream::connect(gw.addr).await.unwrap();

    client.write_all(HEAD.as_bytes()).await.unwrap();
    client.write_all(FIRST.as_bytes()).await.unwrap();
    assert!(arrives(&mut first_seen).await, "the backend saw nothing");

    client.write_all(LAST.as_bytes()).await.unwrap();
    let start = read_until(&mut client, "early").await;
    assert!(start.starts_with("HTTP/1.1 200"), "{start}");

    finish.send(()).await.unwrap();
    read_until(&mut client, "late").await;
}

#[tokio::test]
async fn without_streaming_the_backend_sees_the_request_only_once_it_is_complete() {
    let (first, mut first_seen) = mpsc::channel(1);
    let (finish, finishing) = mpsc::channel(1);
    let gw = gateway(backend(first, finishing).await, "false").await;
    let mut client = TcpStream::connect(gw.addr).await.unwrap();

    client.write_all(HEAD.as_bytes()).await.unwrap();
    client.write_all(FIRST.as_bytes()).await.unwrap();
    assert!(!arrives(&mut first_seen).await, "the body was not buffered");

    client.write_all(LAST.as_bytes()).await.unwrap();
    assert!(arrives(&mut first_seen).await, "the request never arrived");
    finish.send(()).await.unwrap();
    let whole = read_until(&mut client, "late").await;
    assert!(
        whole.contains("earlylate"),
        "buffered into one body: {whole}"
    );
}
