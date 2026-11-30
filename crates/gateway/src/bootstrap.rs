//! The environments and environment groups named in the configuration,
//! created at start-up when they are missing. Existing records are left
//! as they are, so changes made through the management API survive.

use crate::config::{EnvGroupConfig, GatewayConfig};
use gw_control::records::{now_millis, org_key, Attachment, EnvGroup, Environment};
use gw_core::ports::{EntityKind, EntityStore, Expected, StoreError, StoreResult};
use serde::Serialize;

async fn create<T: Serialize>(
    store: &dyn EntityStore,
    key: gw_core::ports::EntityKey,
    body: &T,
) -> StoreResult<()> {
    let body = serde_json::to_value(body).map_err(|e| StoreError::Invalid(e.to_string()))?;
    match store.put(&key, body, Expected::Absent).await {
        Ok(_) | Err(StoreError::Conflict { .. }) => Ok(()),
        Err(other) => Err(other),
    }
}

async fn group(org: &str, group: &EnvGroupConfig, store: &dyn EntityStore) -> StoreResult<()> {
    let record = EnvGroup {
        name: group.name.clone(),
        hostnames: group.hostnames.clone(),
        state: "ACTIVE".into(),
        created_at: now_millis(),
        ..Default::default()
    };
    create(
        store,
        org_key(org, EntityKind::EnvGroup, &group.name),
        &record,
    )
    .await?;
    for env in &group.environments {
        let attachment = Attachment {
            name: env.clone(),
            environment: env.clone(),
            envgroup: group.name.clone(),
            created_at: now_millis(),
        };
        let name = Attachment::record_name(&group.name, env);
        let key = org_key(org, EntityKind::EnvGroupAttachment, &name);
        create(store, key, &attachment).await?;
    }
    Ok(())
}

pub async fn apply(config: &GatewayConfig, store: &dyn EntityStore) -> StoreResult<()> {
    let org = &config.organization;
    for env in &config.environments {
        let record = Environment {
            name: env.clone(),
            state: "ACTIVE".into(),
            created_at: now_millis(),
            ..Default::default()
        };
        create(store, org_key(org, EntityKind::Environment, env), &record).await?;
    }
    for env_group in &config.env_groups {
        group(org, env_group, store).await?;
    }
    Ok(())
}
