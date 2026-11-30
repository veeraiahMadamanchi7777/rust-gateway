use crate::ports::{CacheStore, Clock, CounterStore, EntityStore, FlowInvoker, HttpClient};
use std::sync::Arc;

/// What policies may reach beyond the message: stores, time, outbound HTTP
/// and shared flows. Built once at start-up from the chosen adapters.
pub struct Services {
    pub organization: String,
    pub environment: String,
    pub entities: Arc<dyn EntityStore>,
    pub counters: Arc<dyn CounterStore>,
    pub cache: Arc<dyn CacheStore>,
    pub clock: Arc<dyn Clock>,
    pub http: Arc<dyn HttpClient>,
    pub flows: Arc<dyn FlowInvoker>,
}
