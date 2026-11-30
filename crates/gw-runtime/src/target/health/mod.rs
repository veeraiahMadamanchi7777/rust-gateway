//! `<HealthMonitor>`: probes each server of a load balancer on an interval.
//! A failed check counts as a failure; a passed one resets the count and
//! puts a removed server back into the rotation.

mod http;
mod tcp;

pub use http::HttpProbe;
pub use tcp::TcpProbe;

use super::pool::Pool;
use super::server::TargetServer;
use async_trait::async_trait;
use gw_core::ports::HttpClient;
use gw_core::Element;
use std::sync::{Arc, Weak};
use std::time::Duration;

#[async_trait]
pub trait HealthProbe: Send + Sync {
    async fn healthy(&self, server: &TargetServer) -> bool;
}

pub struct Monitor {
    pub interval: Duration,
    pub probe: Arc<dyn HealthProbe>,
}

/// Seconds from a child element; Apigee reads 0 or absent as 30 seconds.
pub(crate) fn seconds(element: &Element, child: &str) -> Duration {
    let value = element
        .child_text(child)
        .and_then(|t| t.trim().parse().ok());
    Duration::from_secs(value.filter(|v| *v > 0).unwrap_or(30))
}

pub(crate) fn port(element: &Element) -> Option<u16> {
    element
        .child_text("Port")
        .and_then(|t| t.trim().parse().ok())
}

/// `None` when there is no monitor or `IsEnabled` is not true.
pub fn parse(
    element: Option<&Element>,
    http: &Arc<dyn HttpClient>,
) -> Result<Option<Monitor>, String> {
    let Some(element) = element else {
        return Ok(None);
    };
    let enabled = element.child_text("IsEnabled");
    if !enabled.is_some_and(|t| t.trim().eq_ignore_ascii_case("true")) {
        return Ok(None);
    }
    let probe: Arc<dyn HealthProbe> = if let Some(tcp) = element.child("TCPMonitor") {
        Arc::new(TcpProbe::parse(tcp))
    } else if let Some(monitor) = element.child("HTTPMonitor") {
        Arc::new(HttpProbe::parse(monitor, http.clone())?)
    } else {
        return Err("<HealthMonitor> needs a <TCPMonitor> or an <HTTPMonitor>".to_string());
    };
    let interval = element
        .child_text("IntervalInSec")
        .and_then(|t| t.trim().parse().ok());
    let interval = interval.filter(|secs| *secs > 0);
    let interval = interval.ok_or("<HealthMonitor> needs an <IntervalInSec> above 0")?;
    Ok(Some(Monitor {
        interval: Duration::from_secs(interval),
        probe,
    }))
}

/// Probe until the pool (and so its deployment) is dropped.
pub fn start(monitor: Monitor, pool: &Arc<Pool>) {
    tokio::spawn(watch(monitor, Arc::downgrade(pool)));
}

async fn watch(monitor: Monitor, pool: Weak<Pool>) {
    loop {
        tokio::time::sleep(monitor.interval).await;
        let Some(pool) = pool.upgrade() else {
            return;
        };
        for (index, member) in pool.members.iter().enumerate() {
            if !member.server.enabled {
                continue;
            }
            if monitor.probe.healthy(&member.server).await {
                pool.succeeded(index);
            } else {
                pool.failed(index);
            }
        }
    }
}
