//! What holds attributes: a developer, a developer app or an API product.
//! The attributes are read, changed and written back with the owner.

use super::consumers;
use crate::error::{ApiError, ApiResult};
use crate::ids;
use crate::records;
use crate::state::MgmtState;
use gw_core::ports::EntityKind;
use gw_domain::entities::{key, Attribute};
use serde_json::{json, Value};
use std::collections::HashMap;

pub enum Owner {
    Developer(String),
    App(String, String),
    Product(String),
}

/// "The custom attribute limit is 18" (developers).
const DEVELOPER_LIMIT: usize = 18;

impl Owner {
    /// From the path parameters `developer`, `app` and `product`.
    pub fn from_path(params: &HashMap<String, String>) -> Owner {
        let get = |name: &str| params.get(name).cloned().unwrap_or_default();
        match (params.contains_key("product"), params.contains_key("app")) {
            (true, _) => Owner::Product(get("product")),
            (_, true) => Owner::App(get("developer"), get("app")),
            _ => Owner::Developer(get("developer")),
        }
    }

    fn limit(&self, attributes: &[Attribute]) -> ApiResult<()> {
        if matches!(self, Owner::Developer(_)) && attributes.len() > DEVELOPER_LIMIT {
            let message = format!("a developer holds at most {DEVELOPER_LIMIT} attributes");
            return Err(ApiError::invalid(message));
        }
        Ok(())
    }

    /// The owner's attributes, read only.
    pub async fn read(&self, s: &MgmtState) -> ApiResult<Vec<Attribute>> {
        match self {
            Owner::Developer(d) => Ok(consumers::developer(s, d).await?.body.attributes),
            Owner::App(d, a) => Ok(consumers::app(s, d, a).await?.1.body.attributes),
            Owner::Product(p) => {
                let at = key(&s.organization, EntityKind::ApiProduct, p);
                let found = records::get::<Value>(s.entities.as_ref(), &at).await?;
                Ok(serde_json::from_value(found.body["attributes"].clone()).unwrap_or_default())
            }
        }
    }

    /// Change the owner's attributes and write the owner back.
    pub async fn edit<R>(
        &self,
        s: &MgmtState,
        change: impl FnOnce(&mut Vec<Attribute>) -> ApiResult<R>,
    ) -> ApiResult<R> {
        match self {
            Owner::Developer(d) => {
                let mut found = consumers::developer(s, d).await?;
                let result = change(&mut found.body.attributes)?;
                self.limit(&found.body.attributes)?;
                found.body.last_modified_at = ids::now_millis();
                let at = key(
                    &s.organization,
                    EntityKind::Developer,
                    &found.body.developer_id,
                );
                records::update(s.entities.as_ref(), &at, &found.body, found.version).await?;
                Ok(result)
            }
            Owner::App(d, a) => {
                let (_, mut found) = consumers::app(s, d, a).await?;
                let result = change(&mut found.body.attributes)?;
                found.body.last_modified_at = ids::now_millis();
                consumers::save_app(s, &found.body, Some(found.version)).await?;
                Ok(result)
            }
            Owner::Product(p) => product(s, p, change).await,
        }
    }
}

async fn product<R>(
    s: &MgmtState,
    name: &str,
    change: impl FnOnce(&mut Vec<Attribute>) -> ApiResult<R>,
) -> ApiResult<R> {
    let at = key(&s.organization, EntityKind::ApiProduct, name);
    let mut found = records::get::<Value>(s.entities.as_ref(), &at).await?;
    let mut attributes: Vec<Attribute> =
        serde_json::from_value(found.body["attributes"].clone()).unwrap_or_default();
    let result = change(&mut attributes)?;
    found.body["attributes"] = json!(attributes);
    found.body["lastModifiedAt"] = json!(ids::now_millis().to_string());
    records::update(s.entities.as_ref(), &at, &found.body, found.version).await?;
    Ok(result)
}
