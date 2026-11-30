use super::{port, seconds, HealthProbe};
use crate::target::server::TargetServer;
use async_trait::async_trait;
use gw_core::Element;
use std::time::Duration;
use tokio::net::TcpStream;

/// `<TCPMonitor>`: healthy when a TCP connection opens in time.
pub struct TcpProbe {
    /// The server's own port when absent.
    pub port: Option<u16>,
    pub timeout: Duration,
}

impl TcpProbe {
    pub fn parse(element: &Element) -> TcpProbe {
        TcpProbe {
            port: port(element),
            timeout: seconds(element, "ConnectTimeoutInSec"),
        }
    }
}

#[async_trait]
impl HealthProbe for TcpProbe {
    async fn healthy(&self, server: &TargetServer) -> bool {
        let address = (server.host.as_str(), self.port.unwrap_or(server.port));
        let connect = TcpStream::connect(address);
        matches!(tokio::time::timeout(self.timeout, connect).await, Ok(Ok(_)))
    }
}
