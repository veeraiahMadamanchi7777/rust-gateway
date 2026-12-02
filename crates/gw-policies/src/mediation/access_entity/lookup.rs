//! Finds the entity an AccessEntity policy names, in the shared consumer
//! records of `gw_domain::entities`. Records are read as stored (JSON), so a
//! profile shows every field a record has, also those this gateway does
//! not use itself.

use gw_core::ports::{EntityKind, EntityStore, StoreResult};
use gw_domain::entities::{self, KeyIndex};
use gw_expr::pattern::{compile, PatternKind};
use serde_json::{json, Value as Json};

/// An identifier type and its value, such as `("consumerkey", "abc")`.
pub type Identifier = (String, String);

/// Reads consumer records for one organization.
pub struct Directory<'a> {
    pub store: &'a dyn EntityStore,
    pub org: &'a str,
}

fn items(value: &Json) -> &[Json] {
    value.as_array().map(Vec::as_slice).unwrap_or_default()
}

fn has_key(app: &Json, key: &str) -> bool {
    items(&app["credentials"])
        .iter()
        .any(|c| c["consumerKey"] == key)
}

fn app_matches(app: &Json, (kind, value): &Identifier) -> bool {
    match kind.as_str() {
        "appid" => app["appId"] == value.as_str(),
        "appname" => app["name"] == value.as_str(),
        "developerid" => app["developerId"] == value.as_str(),
        "appgroupname" => app["appGroup"] == value.as_str(),
        "consumerkey" => has_key(app, value),
        // Narrows the products of an app, not the apps.
        "apiresource" => true,
        _ => false,
    }
}

/// True when one of the product's API resources covers `path`.
fn covers(product: &Json, path: &str) -> bool {
    let matches = |resource: &Json| {
        let resource = resource.as_str().unwrap_or_default();
        let pattern = compile(PatternKind::Path, resource);
        matches!(resource, "/" | "/**")
            || resource == path
            || resource.strip_suffix("/**") == Some(path)
            || pattern.is_ok_and(|regex| regex.is_match(path))
    };
    items(&product["apiResources"]).iter().any(matches)
}

fn value_of<'a>(ids: &'a [Identifier], kind: &str) -> Option<&'a str> {
    let found = ids.iter().find(|(k, _)| k == kind);
    found.map(|(_, value)| value.as_str())
}

impl Directory<'_> {
    async fn list(&self, kind: EntityKind) -> StoreResult<Vec<Json>> {
        entities::list_from(self.store, self.org, kind).await
    }

    async fn load(&self, kind: EntityKind, name: &str) -> StoreResult<Option<Json>> {
        entities::load_from(self.store, self.org, kind, name).await
    }

    async fn developer_by(&self, field: &str, value: &str) -> StoreResult<Option<Json>> {
        let developers = self.list(EntityKind::Developer).await?;
        let found = developers.into_iter().find(|d| d[field] == value);
        Ok(found.map(|mut developer| {
            if developer["organizationName"].is_null() {
                developer["organizationName"] = json!(self.org);
            }
            developer
        }))
    }

    /// Replace a developer's email by the developer's id, which is what
    /// apps refer to.
    async fn by_id(&self, id: &Identifier) -> StoreResult<Identifier> {
        if id.0 != "developeremail" {
            return Ok(id.clone());
        }
        let found = self.developer_by("email", &id.1.to_lowercase()).await?;
        let developer_id = found.and_then(|d| d["developerId"].as_str().map(str::to_string));
        Ok(("developerid".into(), developer_id.unwrap_or_default()))
    }

    /// The first app every identifier agrees on.
    pub async fn app(&self, ids: &[Identifier]) -> StoreResult<Option<Json>> {
        let candidates = match value_of(ids, "consumerkey") {
            Some(key) => {
                let index = self.load(EntityKind::Credential, key).await?;
                let index: Option<KeyIndex> = index.and_then(|i| serde_json::from_value(i).ok());
                match index {
                    Some(index) => self.load(EntityKind::App, &index.app_id).await?,
                    None => None,
                }
                .into_iter()
                .collect()
            }
            None => self.list(EntityKind::App).await?,
        };
        let mut resolved = Vec::new();
        for id in ids {
            resolved.push(self.by_id(id).await?);
        }
        let matches = |app: &Json| resolved.iter().all(|id| app_matches(app, id));
        Ok(candidates.into_iter().find(matches))
    }

    /// The AppGroup named, or the AppGroup of the app the identifier
    /// finds. Its apps are kept in the record but not shown.
    pub async fn app_group(&self, ids: &[Identifier]) -> StoreResult<Option<Json>> {
        let name = match value_of(ids, "appgroupname") {
            Some(name) => Some(name.to_string()),
            None => self.app(ids).await?.and_then(|app| {
                let group = app["appGroup"].as_str().filter(|g| !g.is_empty());
                group.map(str::to_string)
            }),
        };
        let Some(name) = name else {
            return Ok(None);
        };
        let group = self.load(EntityKind::AppGroup, &name).await?;
        Ok(group.map(|mut group| {
            if let Some(fields) = group.as_object_mut() {
                fields.remove("apps");
            }
            group
        }))
    }

    pub async fn developer(&self, ids: &[Identifier]) -> StoreResult<Option<Json>> {
        match ids.first().map(|(kind, value)| (kind.as_str(), value)) {
            Some(("developeremail", email)) => {
                self.developer_by("email", &email.to_lowercase()).await
            }
            Some(("developerid", id)) => self.developer_by("developerId", id).await,
            _ => {
                let app = self.app(ids).await?;
                let id = app.and_then(|a| a["developerId"].as_str().map(str::to_string));
                match id {
                    Some(id) => self.developer_by("developerId", &id).await,
                    None => Ok(None),
                }
            }
        }
    }

    /// The credential with the consumer key.
    pub async fn credential(&self, ids: &[Identifier]) -> StoreResult<Option<Json>> {
        let key = value_of(ids, "consumerkey").unwrap_or_default();
        let app = self.app(ids).await?;
        let credentials = app.iter().flat_map(|app| items(&app["credentials"]));
        let found = credentials.into_iter().find(|c| c["consumerKey"] == key);
        Ok(found.cloned())
    }

    /// The product named, or the first product of the app (of the key,
    /// when a consumer key is given) that covers the API resource.
    pub async fn product(&self, ids: &[Identifier]) -> StoreResult<Option<Json>> {
        if let Some(name) = value_of(ids, "apiproductname") {
            return self.load(EntityKind::ApiProduct, name).await;
        }
        let Some(app) = self.app(ids).await? else {
            return Ok(None);
        };
        let key = value_of(ids, "consumerkey");
        let credentials = items(&app["credentials"]).iter();
        let usable = credentials.filter(|c| key.is_none_or(|key| c["consumerKey"] == key));
        let names = usable.flat_map(|c| items(&c["apiProducts"]));
        let resource = value_of(ids, "apiresource");
        for name in names.filter_map(|p| p["apiproduct"].as_str()) {
            let product = self.load(EntityKind::ApiProduct, name).await?;
            let fits = |p: &Json| resource.is_none_or(|path| covers(p, path));
            if let Some(product) = product.filter(fits) {
                return Ok(Some(product));
            }
        }
        Ok(None)
    }
}
