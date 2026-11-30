//! Finds the entity an AccessEntity policy names, in the shared consumer
//! records of `gw_kit::entities`.

use gw_core::ports::{EntityKind, EntityStore, StoreResult};
use gw_kit::entities::{self, ApiProduct, App, Credential, Developer};
use serde::Serialize;
use serde_json::Value as Json;

/// An identifier type and its value, such as `("consumerkey", "abc")`.
pub type Identifier = (String, String);

/// Reads consumer records for one organization.
pub struct Directory<'a> {
    pub store: &'a dyn EntityStore,
    pub org: &'a str,
}

fn app_matches(app: &App, (kind, value): &Identifier) -> bool {
    match kind.as_str() {
        "appid" => &app.app_id == value,
        "appname" => &app.name == value,
        "developerid" => &app.developer_id == value,
        "consumerkey" => app.credential(value).is_some(),
        _ => false,
    }
}

pub fn to_json<T: Serialize>(found: Option<T>) -> Option<Json> {
    found.and_then(|value| serde_json::to_value(value).ok())
}

impl Directory<'_> {
    async fn developers(&self) -> StoreResult<Vec<Developer>> {
        entities::list_from(self.store, self.org, EntityKind::Developer).await
    }

    /// Replace a developer's email by the developer's id, which is what
    /// apps refer to.
    async fn by_id(&self, id: Identifier) -> StoreResult<Identifier> {
        if id.0 != "developeremail" {
            return Ok(id);
        }
        let developers = self.developers().await?;
        let found = developers.into_iter().find(|d| d.email == id.1);
        let developer_id = found.map(|d| d.developer_id).unwrap_or_default();
        Ok(("developerid".to_string(), developer_id))
    }

    pub async fn app(&self, ids: &[Identifier]) -> StoreResult<Option<App>> {
        let key = ids.iter().find(|(kind, _)| kind == "consumerkey");
        let candidates = match key {
            Some((_, key)) => {
                let found = entities::find_key(self.store, self.org, key).await?;
                found.map(|(app, _)| app).into_iter().collect()
            }
            None => entities::list_from::<App>(self.store, self.org, EntityKind::App).await?,
        };
        let mut resolved = Vec::new();
        for id in ids {
            resolved.push(self.by_id(id.clone()).await?);
        }
        let matches = |app: &App| resolved.iter().all(|id| app_matches(app, id));
        Ok(candidates.into_iter().find(matches))
    }

    pub async fn developer(&self, ids: &[Identifier]) -> StoreResult<Option<Developer>> {
        let developers = self.developers().await?;
        let wanted = |d: &Developer, field: &str, value: &str| match field {
            "developeremail" => d.email == value,
            _ => d.developer_id == value,
        };
        let (field, value) = match ids.first().map(|(k, v)| (k.as_str(), v.clone())) {
            Some((field @ ("developeremail" | "developerid"), value)) => (field, value),
            _ => {
                let app = self.app(ids).await?;
                (
                    "developerid",
                    app.map(|a| a.developer_id).unwrap_or_default(),
                )
            }
        };
        Ok(developers.into_iter().find(|d| wanted(d, field, &value)))
    }

    pub async fn product(&self, ids: &[Identifier]) -> StoreResult<Option<ApiProduct>> {
        let name = match ids.first() {
            Some((kind, name)) if kind == "apiproductname" => Some(name.clone()),
            _ => self.credential(ids).await?.and_then(|c| {
                let first = c.api_products.into_iter().next();
                first.map(|p| p.apiproduct)
            }),
        };
        let Some(name) = name else {
            return Ok(None);
        };
        entities::load_from(self.store, self.org, EntityKind::ApiProduct, &name).await
    }

    /// The credential an identifier leads to: the one with the consumer
    /// key, or the app's first.
    pub async fn credential(&self, ids: &[Identifier]) -> StoreResult<Option<Credential>> {
        let Some(app) = self.app(ids).await? else {
            return Ok(None);
        };
        let key = ids.iter().find(|(kind, _)| kind == "consumerkey");
        let found = match key {
            Some((_, key)) => app.credential(key),
            None => app.credentials.first(),
        };
        Ok(found.cloned())
    }
}
