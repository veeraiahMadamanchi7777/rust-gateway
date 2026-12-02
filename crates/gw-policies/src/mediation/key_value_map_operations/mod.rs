//! KeyValueMapOperations: read, write and delete key value map entries.

mod config;
mod record;
mod run;
mod store;

use async_trait::async_trait;
use config::Operation;
use gw_core::ports::{EntityKey, EntityKind, Scope};
use gw_core::Variables;
use gw_core::{ConfigError, Deployed, Fault, MessageContext, Policy, PolicyDef, Services};
use gw_kit::{ElementReader, FaultSpec, RefOrValue};
use record::Entry;
use std::sync::atomic::AtomicBool;
use std::sync::Arc;
use std::time::Duration;
use store::MapStore;

const UNSUPPORTED_OPERATION: FaultSpec = FaultSpec::from_code(
    "steps.keyvaluemapoperations.UnsupportedOperationException",
    500,
    "KeyValueMapOperations[{policy}]: mapIdentifier must not be empty",
);
/// Not in Apigee's error reference: raised when a map named by
/// `<MapName>` does not exist (the page says only that Apigee "throws a
/// runtime error") or when the store fails. The name is this gateway's.
const STORE_FAILED: FaultSpec = FaultSpec::from_code(
    "steps.keyvaluemapoperations.KeyValueMapStoreFailed",
    500,
    "KeyValueMapOperations[{policy}]: {0}",
);

const DEFAULT_EXPIRY_SECS: i64 = 300;

pub struct KeyValueMapOperations {
    name: String,
    map: RefOrValue,
    scope: String,
    ttl: Duration,
    /// The map is named by `<MapName>`, so it must already exist.
    must_exist: bool,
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
        (_, Some(name)) => RefOrValue::parse(name.element()),
        (identifier, None) => RefOrValue::parse(&gw_core::Element {
            text: identifier.unwrap_or("kvmap").to_string(),
            ..Default::default()
        }),
    };
    let expiry = reader.integer("ExpiryTimeInSecs")?.filter(|s| *s > 0);
    Ok(Arc::new(KeyValueMapOperations {
        name: def.name.clone(),
        map,
        must_exist: reader.child("MapName").is_some(),
        scope: config::scope(reader)?,
        ttl: Duration::from_secs(expiry.unwrap_or(DEFAULT_EXPIRY_SECS) as u64),
        seeds,
        seeded: AtomicBool::new(false),
        operations: config::operations(reader)?,
    }))
}

impl KeyValueMapOperations {
    /// The record the map lives in; see `record.rs` for the layout.
    fn key(&self, org: &str, env: &str, (proxy, revision): (&str, &str), map: &str) -> EntityKey {
        let (scope, name) = match self.scope.as_str() {
            "organization" => (Scope::Organization, map.to_string()),
            "apiproxy" => (Scope::Proxy(proxy.to_string()), map.to_string()),
            "policy" => (
                Scope::Proxy(proxy.to_string()),
                format!("{map}.rev{revision}"),
            ),
            _ => (Scope::Environment(env.to_string()), map.to_string()),
        };
        EntityKey::new(org, scope, EntityKind::KeyValueMap, &name)
    }

    fn store<'a>(&self, services: &'a Services, proxy: (&str, &str), map: &str) -> MapStore<'a> {
        let (org, env) = (&services.organization, &services.environment);
        MapStore {
            services,
            key: self.key(org, env, proxy, map),
            ttl: self.ttl,
        }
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
        let text = |name: &str| ctx.get(name).map(|v| v.to_string()).unwrap_or_default();
        let (proxy, revision) = (text("apiproxy.name"), text("apiproxy.revision"));
        let store = self.store(&services, (&proxy, &revision), &map);
        let result = run::run(self, ctx, &store).await;
        result.map_err(|e| STORE_FAILED.raise(ctx, &self.name, &[&e]))
    }

    /// `<InitialEntries>` are written when the proxy is deployed.
    async fn deployed(&self, at: &Deployed<'_>) -> Result<(), String> {
        let seeds = !self.seeds.is_empty() && !self.must_exist;
        let Some(map) = self.map.literal_value().filter(|_| seeds) else {
            return Ok(());
        };
        let store = self.store(at.services, at.proxy.unwrap_or_default(), map);
        store
            .put(&self.seeds, true)
            .await
            .map_err(|e| e.to_string())?;
        self.seeded.store(true, std::sync::atomic::Ordering::SeqCst);
        Ok(())
    }
}
