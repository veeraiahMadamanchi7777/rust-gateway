//! The two ports a test may replace when it starts an [`Instance`]: the
//! clock and the outbound HTTP client. `rust-gateway run` uses the
//! defaults.
//!
//! [`Instance`]: crate::Instance

use gw_core::ports::{Clock, HttpClient, SystemClock};
use gw_runtime::HyperClient;
use std::sync::Arc;

#[derive(Clone)]
pub struct Wiring {
    pub clock: Arc<dyn Clock>,
    pub http: Arc<dyn HttpClient>,
}

impl Default for Wiring {
    fn default() -> Self {
        Wiring {
            clock: Arc::new(SystemClock),
            http: Arc::new(HyperClient::new()),
        }
    }
}
