//! AppGroups as stored: one `EntityKind::AppGroup` record per group,
//! named by the group, holding its apps and their keys. AppGroup apps
//! are not in the consumer key index, so VerifyAPIKey does not find
//! their keys (see `STATUS.md`).

use super::view;
use crate::error::{ApiError, ApiResult};
use crate::records::{self, Versioned};
use crate::state::MgmtState;
use gw_core::ports::{EntityKey, EntityKind};
use gw_domain::entities::{key, Attribute, Credential};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct GroupApp {
    pub app_id: String,
    pub name: String,
    pub app_group: String,
    /// `approved` or `revoked`.
    pub status: String,
    pub callback_url: String,
    pub attributes: Vec<Attribute>,
    pub scopes: Vec<String>,
    pub credentials: Vec<Credential>,
    pub created_at: i64,
    pub last_modified_at: i64,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct AppGroup {
    pub app_group_id: String,
    pub name: String,
    pub display_name: String,
    pub channel_id: String,
    pub channel_uri: String,
    pub organization: String,
    /// `active` or `inactive`.
    pub status: String,
    pub email: String,
    pub attributes: Vec<Attribute>,
    pub created_at: i64,
    pub last_modified_at: i64,
    /// Kept in the record, not shown with the group.
    pub apps: Vec<GroupApp>,
}

impl AppGroup {
    pub fn app_mut(&mut self, name: &str) -> ApiResult<&mut GroupApp> {
        let found = self.apps.iter_mut().find(|a| a.name == name);
        found.ok_or_else(|| ApiError::not_found(format!("app {name}")))
    }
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
    let result = change(&mut found.body)?;
    records::update(
        s.entities.as_ref(),
        &record_key(s, name),
        &found.body,
        found.version,
    )
    .await?;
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
