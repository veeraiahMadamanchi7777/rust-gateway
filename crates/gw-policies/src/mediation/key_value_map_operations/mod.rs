//! KeyValueMapOperations: read, write and delete key value map entries.

mod config;
mod record;
mod store;

use async_trait::async_trait;
use config::Operation;
use gw_core::ports::{EntityKey, EntityKind, Scope, StoreError};
use gw_core::{ConfigError, Fault, MessageContext, Policy, PolicyDef, Variables};
use gw_kit::{ElementReader, FaultDef, ValueSource};
use record::Entry;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;
use store::MapStore;

const UNSUPPORTED_OPERATION: FaultDef = FaultDef::new(
    "steps.keyvaluemapoperations.UnsupportedOperationException",
    500,
    "KeyValueMapOperations[{policy}]: mapIdentifier must not be empty",
);
/// Not in Apigee's error reference: raised when the entity store or the
/// cache fails, which Apigee's managed store does not surface this way.
const STORE_FAILED: FaultDef = FaultDef::new(
    "steps.keyvaluemapoperations.KeyValueMapStoreFailed",
    500,
    "KeyValueMapOperations[{policy}]: {0}",
);

const DEFAULT_EXPIRY_SECS: i64 = 300;

pub struct KeyValueMapOperations {
    name: String,
    map: ValueSource,
    scope: String,
    ttl: Duration,
    seeds: Vec<Entry>,
    seeded: AtomicBool,
    operations: Vec<Operation>,
}

pub fn factory(def: &PolicyDef) -> Result<Arc<dyn Policy>, ConfigError> {
    let reader = ElementReader::new(&def.name, &def.config);
    let seeds = config::initial_entries(reader)?;
    let map = match (reader.attr("mapIdentifier"), reader.child("MapName")) {
        (Some(_), Some(_)) => {
            return Err(reader.error("MapName", "cannot be used with `mapIdentifier`"))
        }
        (_, Some(name)) if !seeds.is_empty() && name.attr("ref").is_some() => {
            return Err(reader.error("InitialEntries", "is not allowed with a <MapName> ref"))
        }
        (_, Some(name)) => ValueSource::parse(name.element()),
        (identifier, None) => ValueSource::parse(&gw_core::Element {
            text: identifier.unwrap_or("kvmap").to_string(),
            ..Default::default()
        }),
    };
    let expiry = reader.integer("ExpiryTimeInSecs")?.filter(|s| *s > 0);
    Ok(Arc::new(KeyValueMapOperations {
        name: def.name.clone(),
        map,
        scope: reader.text("Scope").unwrap_or("environment").to_lowercase(),
        ttl: Duration::from_secs(expiry.unwrap_or(DEFAULT_EXPIRY_SECS) as u64),
        seeds,
        seeded: AtomicBool::new(false),
        operations: config::operations(reader)?,
    }))
}

impl KeyValueMapOperations {
    /// The record the map lives in; see `record.rs` for the layout.
    fn key(&self, ctx: &MessageContext, org: &str, env: &str, map: &str) -> EntityKey {
        let text = |name: &str| ctx.get(name).map(|v| v.to_string()).unwrap_or_default();
        let (scope, name) = match self.scope.as_str() {
            "organization" => (Scope::Organization, map.to_string()),
            "apiproxy" => (Scope::Proxy(text("apiproxy.name")), map.to_string()),
            "policy" => {
                let name = format!("{map}.rev{}", text("apiproxy.revision"));
                (Scope::Proxy(text("apiproxy.name")), name)
            }
            _ => (Scope::Environment(env.to_string()), map.to_string()),
        };
        EntityKey::new(org, scope, EntityKind::KeyValueMap, &name)
    }

    async fn run(&self, ctx: &mut MessageContext, store: &MapStore<'_>) -> Result<(), StoreError> {
        if !self.seeds.is_empty() && !self.seeded.swap(true, Ordering::SeqCst) {
            store.put(&self.seeds, true).await?;
        }
        for operation in &self.operations {
            match operation {
                Operation::Get {
                    assign_to,
                    index,
                    key,
                } => {
                    let values = store.get(&key.resolve(ctx)).await?.unwrap_or_default();
                    let value = match index {
                        Some(index) => values.get(index - 1).cloned(),
                        None => (!values.is_empty()).then(|| values.join(",")),
                    };
                    if let Some(value) = value {
                        ctx.set(assign_to, value);
                    }
                }
                Operation::Put {
                    overwrite,
                    key,
                    values,
                } => {
                    let values = values.iter().filter_map(|v| v.resolve(ctx)).collect();
                    let entry = Entry {
                        name: key.resolve(ctx),
                        values,
                    };
                    store.put(&[entry], *overwrite).await?;
                }
                Operation::Delete { key } => store.delete(&key.resolve(ctx)).await?,
            }
        }
        Ok(())
    }
}

#[async_trait]
impl Policy for KeyValueMapOperations {
    async fn execute(&self, ctx: &mut MessageContext) -> Result<(), Fault> {
        let services = ctx.services()?;
        let map = self.map.resolve(ctx).unwrap_or_default();
        if map.is_empty() {
            return Err(UNSUPPORTED_OPERATION.raise(ctx, &self.name, &[]));
        }
        let key = self.key(ctx, &services.organization, &services.environment, &map);
        let store = MapStore {
            services: &services,
            key,
            ttl: self.ttl,
        };
        let result = self.run(ctx, &store).await;
        result.map_err(|e| STORE_FAILED.raise(ctx, &self.name, &[&e.to_string()]))
    }
}
