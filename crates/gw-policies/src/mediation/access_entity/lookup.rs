use gw_core::ports::{EntityKind, EntityStore, Scope, StoreResult};
use serde_json::Value as Json;

/// An identifier type and its value, such as `("consumerkey", "abc")`.
pub type Identifier = (String, String);

/// Reads consumer records for one organization.
pub struct Directory<'a> {
    pub store: &'a dyn EntityStore,
    pub org: &'a str,
}

fn credentials(app: &Json) -> &[Json] {
    app["credentials"]
        .as_array()
        .map(Vec::as_slice)
        .unwrap_or_default()
}

fn credential<'a>(app: &'a Json, key: &str) -> Option<&'a Json> {
    credentials(app).iter().find(|c| c["consumerKey"] == key)
}

fn app_matches(app: &Json, (kind, value): &Identifier) -> bool {
    match kind.as_str() {
        "appid" => app["appId"] == value.as_str(),
        "appname" => app["name"] == value.as_str(),
        "developerid" => app["developerId"] == value.as_str(),
        "consumerkey" => credential(app, value).is_some(),
        _ => false,
    }
}

impl Directory<'_> {
    async fn all(&self, kind: EntityKind) -> StoreResult<Vec<Json>> {
        let records = self
            .store
            .list(self.org, &Scope::Organization, kind)
            .await?;
        Ok(records.into_iter().map(|r| r.body).collect())
    }

    /// Replace a developer's email by the developer's id, which is what
    /// apps refer to.
    async fn by_id(&self, id: Identifier) -> StoreResult<Identifier> {
        if id.0 != "developeremail" {
            return Ok(id);
        }
        let developers = self.all(EntityKind::Developer).await?;
        let found = developers.iter().find(|d| d["email"] == id.1.as_str());
        let developer_id = found
            .and_then(|d| d["developerId"].as_str())
            .unwrap_or_default();
        Ok(("developerid".to_string(), developer_id.to_string()))
    }

    pub async fn app(&self, ids: &[Identifier]) -> StoreResult<Option<Json>> {
        let mut resolved = Vec::new();
        for id in ids {
            resolved.push(self.by_id(id.clone()).await?);
        }
        let apps = self.all(EntityKind::App).await?;
        let matches = |app: &Json| resolved.iter().all(|id| app_matches(app, id));
        Ok(apps.into_iter().find(matches))
    }

    pub async fn developer(&self, ids: &[Identifier]) -> StoreResult<Option<Json>> {
        let (field, value) = match ids.first().map(|(k, v)| (k.as_str(), v.clone())) {
            Some(("developeremail", email)) => ("email", email),
            Some(("developerid", id)) => ("developerId", id),
            _ => {
                let app = self.app(ids).await?;
                let id = app.and_then(|a| a["developerId"].as_str().map(str::to_string));
                ("developerId", id.unwrap_or_default())
            }
        };
        let developers = self.all(EntityKind::Developer).await?;
        Ok(developers.into_iter().find(|d| d[field] == value.as_str()))
    }

    pub async fn product(&self, ids: &[Identifier]) -> StoreResult<Option<Json>> {
        let name = match ids.first() {
            Some((kind, name)) if kind == "apiproductname" => Some(name.clone()),
            _ => self.credential(ids).await?.and_then(|c| {
                c["apiProducts"][0]["apiproduct"]
                    .as_str()
                    .map(str::to_string)
            }),
        };
        let products = self.all(EntityKind::ApiProduct).await?;
        Ok(products
            .into_iter()
            .find(|p| Some(p["name"].as_str().unwrap_or("")) == name.as_deref()))
    }

    /// The credential an identifier leads to: the one with the consumer
    /// key, or the app's first.
    pub async fn credential(&self, ids: &[Identifier]) -> StoreResult<Option<Json>> {
        let Some(app) = self.app(ids).await? else {
            return Ok(None);
        };
        let key = ids.iter().find(|(kind, _)| kind == "consumerkey");
        let found = match key {
            Some((_, key)) => credential(&app, key),
            None => credentials(&app).first(),
        };
        Ok(found.cloned())
    }
}
