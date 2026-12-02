//! AppGroups (Apigee `AppGroup`): one `EntityKind::AppGroup` record per
//! group, named by the group, holding its apps and their keys. Each app
//! is mirrored as an [`App`] record (`appGroup` set, no developer) so that
//! its keys are found through the key index like a developer app's
//! (`api-platform/publish/organizing-client-app-ownership`: "API access is
//! managed at the credential level for each app").

use super::{delete_app, load_from, save_app, App, Attribute, Credential};
use gw_core::ports::{EntityKind, EntityStore, StoreResult};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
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

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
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

impl GroupApp {
    /// The app as the key index and the policies see it.
    pub fn mirror(&self) -> App {
        App {
            app_id: self.app_id.clone(),
            name: self.name.clone(),
            status: self.status.clone(),
            app_group: self.app_group.clone(),
            callback_url: self.callback_url.clone(),
            attributes: self.attributes.clone(),
            scopes: self.scopes.clone(),
            credentials: self.credentials.clone(),
            created_at: self.created_at,
            last_modified_at: self.last_modified_at,
            ..App::default()
        }
    }
}

/// Bring the mirrored app records in step with a group after it was
/// written: every app of `after` is saved, every app only in `before`
/// is deleted with its keys.
pub async fn sync_group_apps(
    store: &dyn EntityStore,
    org: &str,
    before: &[GroupApp],
    after: &[GroupApp],
) -> StoreResult<()> {
    for app in after {
        save_app(store, org, &app.mirror()).await?;
    }
    for gone in before
        .iter()
        .filter(|b| after.iter().all(|a| a.app_id != b.app_id))
    {
        let stored = load_from::<App>(store, org, EntityKind::App, &gone.app_id).await?;
        delete_app(store, org, &stored.unwrap_or_else(|| gone.mirror())).await?;
    }
    Ok(())
}
