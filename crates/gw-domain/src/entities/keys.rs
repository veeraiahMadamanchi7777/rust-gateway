//! Finding an app by consumer key, through the `Credential` index records.

use super::{delete_from, key, load_from, save_to, App, Credential, KeyIndex};
use gw_core::ports::{EntityKind, EntityStore, Expected, StoreError, StoreResult};

/// The app that holds `consumer_key`, and that key's credential.
pub async fn find_key(
    store: &dyn EntityStore,
    org: &str,
    consumer_key: &str,
) -> StoreResult<Option<(App, Credential)>> {
    let index = load_from::<KeyIndex>(store, org, EntityKind::Credential, consumer_key);
    let Some(index) = index.await? else {
        return Ok(None);
    };
    let app = load_from::<App>(store, org, EntityKind::App, &index.app_id).await?;
    Ok(app.and_then(|app| {
        let credential = app.credential(consumer_key).cloned()?;
        Some((app, credential))
    }))
}

/// Write an app and keep the key index in step: every key of the app
/// is indexed, and keys it no longer has are dropped from the index.
pub async fn save_app(store: &dyn EntityStore, org: &str, app: &App) -> StoreResult<()> {
    save_app_with(store, org, app, Expected::Any)
        .await
        .map(|_| ())
}

/// As [`save_app`], writing the app only if it is as `expected`; returns
/// the app record's new version.
pub async fn save_app_with(
    store: &dyn EntityStore,
    org: &str,
    app: &App,
    expected: Expected,
) -> StoreResult<u64> {
    let before = load_from::<App>(store, org, EntityKind::App, &app.app_id).await?;
    let body = serde_json::to_value(app).map_err(|e| StoreError::Invalid(e.to_string()))?;
    let app_key = key(org, EntityKind::App, &app.app_id);
    let version = store.put(&app_key, body, expected).await?;
    for credential in &app.credentials {
        let index = KeyIndex {
            consumer_key: credential.consumer_key.clone(),
            app_id: app.app_id.clone(),
        };
        save_to(
            store,
            org,
            EntityKind::Credential,
            &index.consumer_key,
            &index,
        )
        .await?;
    }
    let gone = before.iter().flat_map(|old| &old.credentials);
    for credential in gone.filter(|c| app.credential(&c.consumer_key).is_none()) {
        delete_from(store, org, EntityKind::Credential, &credential.consumer_key).await?;
    }
    Ok(version)
}

/// Delete an app and the index records of its keys.
pub async fn delete_app(store: &dyn EntityStore, org: &str, app: &App) -> StoreResult<bool> {
    for credential in &app.credentials {
        delete_from(store, org, EntityKind::Credential, &credential.consumer_key).await?;
    }
    store.delete(&key(org, EntityKind::App, &app.app_id)).await
}
