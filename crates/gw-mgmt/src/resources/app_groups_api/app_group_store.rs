//! AppGroups as stored (`gw_domain::entities::AppGroup`): one record per
//! group holding its apps and their keys; every write also brings the
//! apps' mirrored `App` records and their key index in step.

use crate::error::{ApiError, ApiResult};
use crate::records::{self, Versioned};
use crate::resources::view;
use crate::state::MgmtState;
use gw_core::ports::{EntityKey, EntityKind};
use gw_domain::entities::{key, sync_group_apps};
pub use gw_domain::entities::{AppGroup, GroupApp};
use serde_json::{json, Value};

/// The app of a group with that name.
pub fn app_mut<'a>(group: &'a mut AppGroup, name: &str) -> ApiResult<&'a mut GroupApp> {
    let found = group.apps.iter_mut().find(|a| a.name == name);
    found.ok_or_else(|| ApiError::not_found(format!("app {name}")))
}

pub fn record_key(s: &MgmtState, name: &str) -> EntityKey {
    key(&s.organization, EntityKind::AppGroup, name)
}

pub async fn load(s: &MgmtState, name: &str) -> ApiResult<Versioned<AppGroup>> {
    let found = records::find(s.entities.as_ref(), &record_key(s, name)).await?;
    found.ok_or_else(|| ApiError::not_found(format!("AppGroup {name}")))
}

/// Change the group (its apps, its keys) and write it back.
pub async fn edit<R>(
    s: &MgmtState,
    name: &str,
    change: impl FnOnce(&mut AppGroup) -> ApiResult<R>,
) -> ApiResult<R> {
    let mut found = load(s, name).await?;
    let before = found.body.apps.clone();
    let result = change(&mut found.body)?;
    records::update(
        s.entities.as_ref(),
        &record_key(s, name),
        &found.body,
        found.version,
    )
    .await?;
    let (store, org) = (s.entities.as_ref(), &s.organization);
    sync_group_apps(store, org, &before, &found.body.apps).await?;
    Ok(result)
}

fn times(value: &mut Value) {
    for field in ["createdAt", "lastModifiedAt"] {
        if let Some(number @ Value::Number(_)) = value.get_mut(field) {
            *number = json!(number.to_string());
        }
    }
}

/// Apigee's `AppGroup`, without the apps.
pub fn group_view(group: &AppGroup) -> Value {
    let mut shown = json!(group);
    shown.as_object_mut().map(|o| o.remove("apps"));
    times(&mut shown);
    shown
}

/// Apigee's `AppGroupApp`, keys shown as `AppGroupAppKey`.
pub fn app_view(app: &GroupApp) -> Value {
    let mut shown = json!(app);
    times(&mut shown);
    let keys: Vec<Value> = app.credentials.iter().map(view::credential).collect();
    shown["credentials"] = json!(keys);
    shown
}
