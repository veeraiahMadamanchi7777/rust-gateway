//! Reads that may be answered by the consumer record cache
//! (`crate::entity_cache`): the record as it was no more than `max_age`
//! ago. `None` for `max_age` reads the store.

use super::{decode, key, App, Credential, KeyIndex};
use gw_core::ports::{EntityKind, EntityStore, StoreResult};
use gw_core::Services;
use serde::de::DeserializeOwned;
use std::time::Duration;

/// Load and decode one record, from the cache when `max_age` allows.
pub async fn load_from_within<T: DeserializeOwned>(
    store: &dyn EntityStore,
    org: &str,
    kind: EntityKind,
    name: &str,
    max_age: Option<Duration>,
) -> StoreResult<Option<T>> {
    let key = key(org, kind, name);
    let record = match max_age {
        Some(age) => store.get_within(&key, age).await?,
        None => store.get(&key).await?,
    };
    let Some(record) = record else {
        return Ok(None);
    };
    decode(record.body, &format!("{kind:?} {name}")).map(Some)
}

/// [`load_from_within`] for the organization of `services`.
pub async fn load_within<T: DeserializeOwned>(
    services: &Services,
    kind: EntityKind,
    name: &str,
    max_age: Option<Duration>,
) -> StoreResult<Option<T>> {
    let (store, org) = (services.entities.as_ref(), &services.organization);
    load_from_within(store, org, kind, name, max_age).await
}

/// As [`find_key`](super::find_key), from the cache when `max_age` allows.
pub async fn find_key_within(
    store: &dyn EntityStore,
    org: &str,
    consumer_key: &str,
    max_age: Option<Duration>,
) -> StoreResult<Option<(App, Credential)>> {
    let index =
        load_from_within::<KeyIndex>(store, org, EntityKind::Credential, consumer_key, max_age);
    let Some(index) = index.await? else {
        return Ok(None);
    };
    let app = load_from_within::<App>(store, org, EntityKind::App, &index.app_id, max_age).await?;
    Ok(app.and_then(|app| {
        let credential = app.credential(consumer_key).cloned()?;
        Some((app, credential))
    }))
}
