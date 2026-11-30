//! MessageLogging's buffer: the policy never waits for its destination.
//! Apigee: reference/policies/message-logging-policy#usage-notes ("the
//! response is returned while the logs are still being written").

use crate::message_logging::{ctx, logging};
use tokio::io::AsyncReadExt;
use tokio::net::TcpListener;

/// A server that accepts connections and never reads or answers: the
/// TLS handshake with it never finishes.
#[tokio::test]
async fn a_destination_that_stalls_does_not_delay_the_request() {
    let stalled = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = stalled.local_addr().unwrap().port().to_string();
    let policy = logging("tls", &[("PORT", port.as_str())]);
    let started = std::time::Instant::now();
    for _ in 0..50 {
        policy.execute(&mut ctx()).await.unwrap();
    }
    let took = started.elapsed();
    assert!(took.as_millis() < 500, "50 executions took {took:?}");
}

#[tokio::test]
async fn a_full_buffer_drops_messages_instead_of_waiting() {
    let stalled = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = stalled.local_addr().unwrap().port().to_string();
    let policy = logging("tls", &[("PORT", port.as_str())]);
    let started = std::time::Instant::now();
    // More than the buffer holds (2500), while nothing is being written.
    for _ in 0..3000 {
        policy.execute(&mut ctx()).await.unwrap();
    }
    let took = started.elapsed();
    assert!(took.as_secs() < 3, "3000 executions took {took:?}");
}

#[tokio::test]
async fn several_messages_share_one_tcp_connection_in_order() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port().to_string();
    let policy = logging("payload_only_tcp", &[("PORT", port.as_str())]);
    for n in 1..=3 {
        let mut ctx = ctx();
        ctx.set("n", n as i64);
        policy.execute(&mut ctx).await.unwrap();
    }
    drop(policy);
    let (mut stream, _) = listener.accept().await.unwrap();
    let mut received = String::new();
    stream.read_to_string(&mut received).await.unwrap();
    assert_eq!(received, "message 1\nmessage 2\nmessage 3\n");
}
