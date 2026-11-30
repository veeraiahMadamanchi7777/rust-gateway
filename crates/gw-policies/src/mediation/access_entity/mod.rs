//! AccessEntity: load the profile of a developer, app, API product or
//! consumer key into a flow variable.

mod lookup;
mod profile;

use async_trait::async_trait;
use gw_core::ports::StoreResult;
use gw_core::{ConfigError, Fault, MessageContext, Policy, PolicyDef};
use gw_kit::{ElementReader, FaultDef, RefOrValue};
use lookup::{to_json, Directory, Identifier};
use serde_json::Value as Json;
use std::sync::Arc;

/// Not in Apigee's error reference (which lists no runtime errors):
/// raised only when the entity store itself fails.
const STORE_FAILED: FaultDef = FaultDef::new(
    "steps.accessentity.EntityStoreFailed",
    500,
    "AccessEntity[{policy}]: {0}",
);

/// The entity types this gateway can load, with their XML root names.
const SUPPORTED: [(&str, &str); 4] = [
    ("developer", "Developer"),
    ("app", "App"),
    ("apiproduct", "ApiProduct"),
    ("consumerkey", "Credential"),
];
/// Valid in Apigee, but there is nothing here to load them from.
const UNAVAILABLE: [&str; 5] = [
    "appgroup",
    "authorizationcode",
    "consumerkey_scope",
    "requesttoken",
    "verifier",
];

pub struct AccessEntity {
    name: String,
    entity: &'static str,
    root: &'static str,
    identifiers: Vec<(String, RefOrValue)>,
    json: bool,
}

pub fn factory(def: &PolicyDef) -> Result<Arc<dyn Policy>, ConfigError> {
    let reader = ElementReader::new(&def.name, &def.config);
    let kind = reader
        .child("EntityType")
        .and_then(|t| t.attr("value"))
        .unwrap_or_default();
    let Some((entity, root)) = SUPPORTED.iter().find(|(name, _)| *name == kind) else {
        let problem = if UNAVAILABLE.contains(&kind) {
            format!("entity type `{kind}` is not supported by this gateway")
        } else {
            format!(
                "Invalid type {kind} in ACCESSENTITYStepDefinition {}",
                def.name
            )
        };
        return Err(ConfigError::new(&def.name, problem));
    };
    let mut identifiers = Vec::new();
    for name in ["EntityIdentifier", "SecondaryIdentifier"] {
        if let Some(identifier) = reader.child(name) {
            let kind = identifier.attr("type").unwrap_or_default().to_lowercase();
            identifiers.push((kind, RefOrValue::parse(identifier.element())));
        }
    }
    if identifiers.is_empty() {
        return Err(reader.error("EntityIdentifier", "is required"));
    }
    let format = reader.text("OutputFormat").unwrap_or("XML");
    Ok(Arc::new(AccessEntity {
        name: def.name.clone(),
        entity,
        root,
        identifiers,
        json: format.eq_ignore_ascii_case("JSON"),
    }))
}

impl AccessEntity {
    async fn find(
        &self,
        directory: &Directory<'_>,
        ids: &[Identifier],
    ) -> StoreResult<Option<Json>> {
        Ok(match self.entity {
            "developer" => to_json(directory.developer(ids).await?),
            "app" => to_json(directory.app(ids).await?),
            "apiproduct" => to_json(directory.product(ids).await?),
            _ => to_json(directory.credential(ids).await?),
        })
    }
}

#[async_trait]
impl Policy for AccessEntity {
    /// An entity that is not found sets no variable and is not an error.
    async fn execute(&self, ctx: &mut MessageContext) -> Result<(), Fault> {
        let services = ctx.services()?;
        let resolve = |(kind, source): &(String, RefOrValue)| {
            (kind.clone(), source.resolve(ctx).unwrap_or_default())
        };
        let ids: Vec<Identifier> = self.identifiers.iter().map(resolve).collect();
        let directory = Directory {
            store: services.entities.as_ref(),
            org: &services.organization,
        };
        let found = self.find(&directory, &ids).await;
        match found {
            Ok(Some(body)) => {
                let text = profile::render(self.root, &body, self.json);
                ctx.set(&format!("AccessEntity.{}", self.name), text);
                Ok(())
            }
            Ok(None) => Ok(()),
            Err(e) => Err(STORE_FAILED.raise(ctx, &self.name, &[&e.to_string()])),
        }
    }
}
