//! AccessEntity: load the profile of a developer, app, API product or
//! consumer key into the flow variable `AccessEntity.{policy_name}`.

mod config;
mod lookup;
mod profile;
mod xml_out;

use async_trait::async_trait;
use gw_core::ports::StoreResult;
use gw_core::{ConfigError, Fault, MessageContext, Policy, PolicyDef, Services, Variables};
use gw_kit::{ElementReader, FaultSpec};
use lookup::{Directory, Identifier};
use serde_json::Value as Json;
use std::sync::Arc;
use std::time::Duration;

/// Not in Apigee's error reference (which lists no runtime errors):
/// raised only when the entity store or the cache itself fails.
const STORE_FAILED: FaultSpec = FaultSpec::from_code(
    "steps.accessentity.EntityStoreFailed",
    500,
    "AccessEntity[{policy}]: {0}",
);

/// "Apigee keeps the entities in cache for a minimum of 180 seconds
/// after the entities are accessed."
const CACHE_TIME: Duration = Duration::from_secs(180);

pub struct AccessEntity {
    name: String,
    entity: &'static str,
    /// Identifier type and the variable holding its value.
    identifiers: Vec<(String, String)>,
    json: bool,
}

pub fn factory(def: &PolicyDef) -> Result<Arc<dyn Policy>, ConfigError> {
    let reader = ElementReader::new(&def.name, &def.config);
    let entity = config::entity_type(&reader, &def.name)?;
    if reader.child("Identifiers").is_some() {
        let problem = "<Identifiers> in <AccessEntity> is not supported by this gateway";
        return Err(ConfigError::new(&def.name, problem));
    }
    let Some(primary) = reader.child("EntityIdentifier") else {
        return Err(reader.error("EntityIdentifier", "is required"));
    };
    let mut identifiers = vec![config::identifier(&reader, "EntityIdentifier", primary)?];
    let mut secondaries = reader.children("SecondaryIdentifier");
    if let Some(secondary) = secondaries.next() {
        identifiers.push(config::identifier(
            &reader,
            "SecondaryIdentifier",
            secondary,
        )?);
    }
    if secondaries.next().is_some() {
        return Err(reader.error("SecondaryIdentifier", "may be given only once"));
    }
    let secondary = identifiers.get(1).map(|(kind, _)| kind.as_str());
    config::check_identifiers(&reader, entity, &identifiers[0].0, secondary)?;
    let json = match reader.text("OutputFormat").unwrap_or("XML") {
        format if format.eq_ignore_ascii_case("XML") => false,
        format if format.eq_ignore_ascii_case("JSON") => true,
        _ => return Err(reader.error("OutputFormat", "must be XML or JSON")),
    };
    Ok(Arc::new(AccessEntity {
        name: def.name.clone(),
        entity,
        identifiers,
        json,
    }))
}

impl AccessEntity {
    async fn find(&self, services: &Services, ids: &[Identifier]) -> StoreResult<Option<Json>> {
        let directory = Directory {
            store: services.entities.as_ref(),
            org: &services.organization,
        };
        match self.entity {
            "developer" => directory.developer(ids).await,
            "app" => directory.app(ids).await,
            "apiproduct" => directory.product(ids).await,
            "appgroupname" => directory.app_group(ids).await,
            _ => directory.credential(ids).await,
        }
    }

    /// The record from the cache, else from the store (and then cached).
    async fn cached(&self, services: &Services, ids: &[Identifier]) -> StoreResult<Option<Json>> {
        let mut key = format!("accessentity:{}:{}", services.organization, self.entity);
        for (kind, value) in ids {
            key.push_str(&format!(":{kind}={value}"));
        }
        if let Some(bytes) = services.cache.get(&key).await? {
            if let Ok(record) = serde_json::from_slice(&bytes) {
                return Ok(Some(record));
            }
        }
        let found = self.find(services, ids).await?;
        if let Some(record) = &found {
            let bytes = serde_json::to_vec(record).unwrap_or_default();
            services.cache.put(&key, bytes, CACHE_TIME).await?;
        }
        Ok(found)
    }
}

#[async_trait]
impl Policy for AccessEntity {
    /// An entity that is not found sets no variable and is not an error.
    async fn execute(&self, ctx: &mut MessageContext) -> Result<(), Fault> {
        let services = ctx.services()?;
        let value = |name: &str| ctx.get(name).map(|v| v.to_string()).unwrap_or_default();
        let ids: Vec<Identifier> = self
            .identifiers
            .iter()
            .map(|(kind, variable)| (kind.clone(), value(variable)))
            .collect();
        if ids[0].1.is_empty() {
            return Ok(());
        }
        match self.cached(&services, &ids).await {
            Ok(Some(record)) => {
                let text = profile::render(self.entity, &record, self.json);
                ctx.set(&format!("AccessEntity.{}", self.name), text);
                Ok(())
            }
            Ok(None) => Ok(()),
            Err(e) => Err(STORE_FAILED.raise(ctx, &self.name, &[&e.to_string()])),
        }
    }
}
