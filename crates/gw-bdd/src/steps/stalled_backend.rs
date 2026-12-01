//! A backend whose connections are never accepted, for connect timeouts:
//! a listener with a full queue, so a new connection attempt hangs.

use crate::GatewayWorld;
use cucumber::given;
use tokio::net::{TcpSocket, TcpStream};

/// Sets `${stalled.backend}` to its `host:port`.
#[given("a backend that never accepts connections")]
async fn stalled(world: &mut GatewayWorld) {
    let socket = TcpSocket::new_v4().expect("a socket");
    socket
        .bind("127.0.0.1:0".parse().expect("an address"))
        .expect("a local port");
    let listener = socket.listen(1).expect("a listener");
    let addr = listener.local_addr().expect("its address");
    let mut held = Vec::new();
    for _ in 0..8 {
        let attempt = TcpStream::connect(addr);
        let wait = std::time::Duration::from_millis(100);
        if let Ok(Ok(stream)) = tokio::time::timeout(wait, attempt).await {
            held.push(stream);
        }
    }
    world
        .vars
        .insert("stalled.backend".into(), addr.to_string());
    world.keep(Box::new((listener, held)));
}
