//! The deployment builder of an instance: the policy registry and the
//! ports policies run against, with the store metrics and the consumer
//! record cache (`gw_domain::entity_cache`) in front of the entity store.

use crate::config::GatewayConfig;
use crate::observability::Observability;
use crate::wiring::Wiring;
use gw_core::ports::EntityStore;
use gw_core::PolicyRegistry;
use gw_domain::entity_cache::{CachedEntities, EntityCache};
use gw_runtime::{DeploymentBuilder, Ports};
use std::sync::Arc;
use std::time::Duration;

pub fn builder(
    config: &GatewayConfig,
    stores: &gw_store::Stores,
    wiring: Wiring,
    observe: &Observability,
    records: &Arc<EntityCache>,
) -> DeploymentBuilder {
    let mut registry = PolicyRegistry::default();
    gw_policies::register_all(&mut registry);
    let ports = Ports {
        entities: stores.entities.clone(),
        counters: stores.counters.clone(),
        local: gw_store::local_state(wiring.clock.clone()),
        cache: stores.cache.clone(),
        tokens: stores.tokens.clone(),
        clock: wiring.clock,
        http: wiring.http,
    };
    let ports = observe.counted(ports);
    let entities = CachedEntities::new(ports.entities.clone(), records.clone());
    let ports = Ports {
        entities: Arc::new(entities),
        ..ports
    };
    let builder = DeploymentBuilder::new(registry, ports);
    builder
        .with_observer(Arc::new(observe.observers(config)))
        .with_response_hook(Arc::new(gw_kit::apply_cors_response_headers))
}

/// The instance's consumer record cache, and the entity store that drops
/// a record from it whenever it writes one (for the management API).
pub fn records(
    config: &GatewayConfig,
    stores: &gw_store::Stores,
    wiring: &Wiring,
) -> (Arc<EntityCache>, Arc<dyn EntityStore>) {
    let limit = Duration::from_secs(config.entity_cache_seconds);
    let records = Arc::new(EntityCache::new(wiring.clock.clone(), limit));
    let writes = CachedEntities::new(stores.entities.clone(), records.clone());
    (records, Arc::new(writes))
}
