//! `GET developers/{developer}/apps`: `startKey` and `count` (by app
//! name), `expand` and `shallowExpand`. Unexpanded, an app is its
//! `appId`; shallow, an app without its credentials.

use crate::error::ApiResult;
use crate::paging::{flag, StartCount};
use crate::path::check_org;
use crate::resources::{consumers, view};
use crate::state::MgmtState;
use axum::extract::{Path, Query, State};
use axum::Json;
use gw_domain::entities::App;
use serde::Deserialize;
use serde_json::{json, Value};

/// "A maximum of 100 developer apps are returned per API call"; `count`
/// may ask for up to 1000.
const APPS_PER_CALL: usize = 100;
const MAX_APPS: usize = 1000;

#[derive(Debug, Default, Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct AppQuery {
    start_key: Option<String>,
    count: Option<String>,
    expand: Option<String>,
    shallow_expand: Option<String>,
}

fn shown(app: App, expand: bool, shallow: bool) -> Value {
    match (expand, shallow) {
        (true, _) => view::app(&app),
        (false, true) => {
            let mut body = view::app(&app);
            body.as_object_mut().map(|o| o.remove("credentials"));
            body
        }
        (false, false) => json!({"appId": app.app_id}),
    }
}

pub async fn list(
    State(s): State<MgmtState>,
    Path((o, d)): Path<(String, String)>,
    Query(query): Query<AppQuery>,
) -> ApiResult<Json<Value>> {
    check_org(&s, &o)?;
    let expand = flag(&query.expand, "expand")?;
    let shallow = flag(&query.shallow_expand, "shallowExpand")?;
    let paging = StartCount {
        start_key: query.start_key.clone(),
        count: query.count.clone(),
    };
    paging.check(expand)?;
    let developer = consumers::developer(&s, &d).await?.body;
    let mut apps = consumers::apps_of(&s, &developer.developer_id).await?;
    apps.sort_by(|a, b| a.name.cmp(&b.name));
    let page = paging.page(apps, |a| a.name.as_str(), APPS_PER_CALL, MAX_APPS)?;
    let apps: Vec<Value> = page
        .into_iter()
        .map(|a| shown(a, expand, shallow))
        .collect();
    Ok(Json(json!({ "app": apps })))
}
