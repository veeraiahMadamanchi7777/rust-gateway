use crate::local_state::LocalState;
use crate::ports::{
    CacheStore, Clock, CounterStore, EntityStore, FlowInvoker, HttpClient, TokenStore,
};
use std::sync::Arc;

/// What policies may reach beyond the message: stores, time, outbound HTTP
/// and shared flows. Built once at start-up from the chosen adapters.
pub struct Services {
    pub organization: String,
    pub environment: String,
    pub entities: Arc<dyn EntityStore>,
    pub counters: Arc<dyn CounterStore>,
    /// What this gateway instance keeps for itself: local counters and
    /// per-instance policy state.
    pub local: Arc<LocalState>,
    pub cache: Arc<dyn CacheStore>,
    /// OAuth access tokens, refresh tokens and authorization codes.
    pub tokens: Arc<dyn TokenStore>,
    pub clock: Arc<dyn Clock>,
    pub http: Arc<dyn HttpClient>,
    pub flows: Arc<dyn FlowInvoker>,
}
