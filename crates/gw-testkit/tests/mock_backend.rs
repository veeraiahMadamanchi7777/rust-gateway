use gw_core::Message;
use gw_testkit::MockBackend;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;

/// Sends raw HTTP/1.1 and returns the whole reply as text.
async fn exchange(backend: &MockBackend, request: &str) -> String {
    let mut stream = TcpStream::connect(backend.addr()).await.unwrap();
    stream.write_all(request.as_bytes()).await.unwrap();
    let mut reply = String::new();
    stream.read_to_string(&mut reply).await.unwrap();
    reply
}

fn get(path: &str) -> String {
    format!("GET {path} HTTP/1.1\r\nHost: backend\r\nConnection: close\r\n\r\n")
}

#[tokio::test]
async fn serves_scripted_responses_in_order_then_the_fallback() {
    let backend = MockBackend::start().await;
    assert!(backend.url().starts_with("http://127.0.0.1:"));
    let mut teapot = Message::response(418);
    teapot.headers.add("X-Kind", "teapot");
    teapot.headers.add("Set-Cookie", "a=1");
    teapot.headers.add("Set-Cookie", "b=2");
    teapot.body = b"short and stout".to_vec();
    backend.respond_with(teapot);

    let reply = exchange(&backend, &get("/tea")).await;
    assert!(reply.starts_with("HTTP/1.1 418 "), "{reply}");
    let lower = reply.to_lowercase();
    assert!(lower.contains("x-kind: teapot\r\n"));
    assert!(lower.contains("set-cookie: a=1\r\n") && lower.contains("set-cookie: b=2\r\n"));
    assert!(reply.ends_with("\r\n\r\nshort and stout"));

    assert!(exchange(&backend, &get("/"))
        .await
        .starts_with("HTTP/1.1 200 "));
    backend.set_fallback(Message::response(500));
    assert!(exchange(&backend, &get("/"))
        .await
        .starts_with("HTTP/1.1 500 "));
}

#[tokio::test]
async fn logs_what_it_received() {
    let backend = MockBackend::start().await;
    let post = "POST /orders/7?expand=items&dry HTTP/1.1\r\nHost: backend\r\n\
                X-Trace: abc\r\nContent-Length: 5\r\nConnection: close\r\n\r\nhello";
    exchange(&backend, post).await;
    exchange(&backend, &get("/second")).await;

    let seen = backend.requests();
    assert_eq!(seen.len(), 2);
    let first = &seen[0];
    assert_eq!(
        (first.verb.as_str(), first.path.as_str()),
        ("POST", "/orders/7")
    );
    let query = [
        ("expand".to_string(), "items".to_string()),
        ("dry".to_string(), String::new()),
    ];
    assert_eq!(first.query, query);
    assert_eq!(first.headers.get("x-trace"), Some("abc"));
    assert_eq!(first.body, b"hello");
    assert_eq!(seen[1].path, "/second");
    assert_eq!(backend.last_request().unwrap().path, "/second");
}

#[tokio::test]
async fn each_backend_has_its_own_port_and_stops_when_dropped() {
    let first = MockBackend::start().await;
    let second = MockBackend::start().await;
    assert_ne!(first.addr(), second.addr());
    let addr = first.addr();
    drop(first);
    tokio::time::sleep(std::time::Duration::from_millis(50)).await;
    assert!(
        TcpStream::connect(addr).await.is_err(),
        "the listener is closed"
    );
    assert!(exchange(&second, &get("/"))
        .await
        .starts_with("HTTP/1.1 200 "));
}
