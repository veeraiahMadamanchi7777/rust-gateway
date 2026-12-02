//! `GET developers`: `startKey` and `count` (by email), `expand`, `ids`,
//! `app` and `includeCompany`. Unexpanded, a developer is its email.

use crate::error::{ApiError, ApiResult};
use crate::paging::{flag, StartCount};
use crate::path::check_org;
use crate::records;
use crate::state::MgmtState;
use axum::extract::{Path, Query, State};
use axum::Json;
use gw_core::ports::{EntityKind, Scope};
use gw_domain::entities::Developer;
use serde::Deserialize;
use serde_json::{json, Value};

/// "A maximum of 1000 developers are returned."
const MAX_DEVELOPERS: usize = 1000;

#[derive(Debug, Default, Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct DeveloperQuery {
    start_key: Option<String>,
    count: Option<String>,
    expand: Option<String>,
    ids: Option<String>,
    app: Option<String>,
    /// There are no company developers here, so it changes nothing.
    include_company: Option<String>,
}

impl DeveloperQuery {
    fn paging(&self) -> StartCount {
        let (start_key, count) = (self.start_key.clone(), self.count.clone());
        StartCount { start_key, count }
    }

    /// Only the developers the filters keep.
    fn keeps(&self, developer: &Developer) -> bool {
        let listed = |list: &str, wanted: &str| list.split(',').any(|i| i.trim() == wanted);
        let by_id = self.ids.as_deref();
        let by_id = by_id.is_none_or(|ids| listed(ids, &developer.developer_id));
        let by_app = self.app.as_deref();
        let by_app = by_app.is_none_or(|app| developer.apps.iter().any(|a| a == app));
        by_id && by_app
    }
}

pub async fn list(
    State(s): State<MgmtState>,
    Path(o): Path<String>,
    Query(query): Query<DeveloperQuery>,
) -> ApiResult<Json<Value>> {
    check_org(&s, &o)?;
    let expand = flag(&query.expand, "expand")?;
    flag(&query.include_company, "includeCompany")?;
    let paging = query.paging();
    paging.check(expand)?;
    if query.app.is_some() && paging.is_set() {
        let message = "startKey and count do not apply with the app filter";
        return Err(ApiError::invalid(message));
    }
    let scope = Scope::Organization;
    let mut all: Vec<Developer> =
        records::list(s.entities.as_ref(), &o, &scope, EntityKind::Developer).await?;
    all.retain(|d| query.keeps(d));
    all.sort_by(|a, b| a.email.cmp(&b.email));
    let page = paging.page(all, |d| d.email.as_str(), MAX_DEVELOPERS, MAX_DEVELOPERS)?;
    let shown = |d: Developer| match expand {
        true => crate::resources::view::developer(&d),
        false => json!({"email": d.email}),
    };
    let developers: Vec<Value> = page.into_iter().map(shown).collect();
    Ok(Json(json!({ "developer": developers })))
}
