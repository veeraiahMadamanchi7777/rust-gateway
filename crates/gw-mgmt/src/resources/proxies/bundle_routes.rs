//! The routes of `apis` and `sharedflows`, which differ only in names.

use crate::error::{ApiError, ApiResult};
use crate::path::{check_org, org};
use crate::resources::{bundles, import_body};
use crate::state::MgmtState;
use axum::extract::{Path, Query, Request, State};
use axum::http::header;
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::{Json, Router};
use gw_control::records::BundleType;
use serde::Deserialize;
use serde_json::{json, Value};

#[derive(Deserialize, Default)]
#[serde(default)]
pub struct ImportQuery {
    action: String,
    name: String,
}

#[derive(Deserialize, Default)]
#[serde(default)]
pub struct RevisionQuery {
    format: String,
}

async fn import(
    kind: BundleType,
    state: MgmtState,
    org: String,
    query: ImportQuery,
    request: Request,
) -> ApiResult<Json<Value>> {
    check_org(&state, &org)?;
    if query.name.is_empty() {
        return Err(ApiError::invalid("the `name` query parameter is required"));
    }
    if !matches!(query.action.as_str(), "import" | "validate") {
        return Err(ApiError::invalid("`action` must be import or validate"));
    }
    let zip = import_body::zip_from(request).await?;
    if query.action == "validate" {
        return Ok(Json(json!(bundles::validate(kind, &query.name, zip)?)));
    }
    Ok(Json(json!(
        bundles::import(&state, kind, &query.name, zip).await?
    )))
}

async fn list(kind: BundleType, state: MgmtState, org: String) -> ApiResult<Json<Value>> {
    check_org(&state, &org)?;
    let key = match kind {
        BundleType::Proxy => "proxies",
        BundleType::SharedFlow => "sharedFlows",
    };
    Ok(Json(json!({ key: bundles::list(&state, kind).await? })))
}

async fn revision(
    kind: BundleType,
    state: MgmtState,
    (org, name, rev): (String, String, String),
    query: RevisionQuery,
) -> ApiResult<Response> {
    check_org(&state, &org)?;
    if query.format == "bundle" {
        let zip = bundles::archive(&state, kind, &name, &rev).await?;
        return Ok(([(header::CONTENT_TYPE, "application/zip")], zip).into_response());
    }
    Ok(Json(bundles::revision(&state, kind, &name, &rev).await?).into_response())
}

pub fn routes(kind: BundleType) -> Router<MgmtState> {
    let base = format!("/{}", kind.collection());
    Router::new()
        .route(
            &org(&base),
            get(move |State(s), Path(o)| list(kind, s, o))
                .post(move |State(s), Path(o), Query(q), r| import(kind, s, o, q, r)),
        )
        .route(
            &org(&format!("{base}/{{name}}")),
            get(
                move |State(s): State<MgmtState>, Path((o, n)): Path<(String, String)>| async move {
                    check_org(&s, &o)?;
                    Ok::<_, ApiError>(Json(bundles::get(&s, kind, &n).await?))
                },
            ),
        )
        .route(
            &org(&format!("{base}/{{name}}/revisions")),
            get(
                move |State(s): State<MgmtState>, Path((o, n)): Path<(String, String)>| async move {
                    check_org(&s, &o)?;
                    Ok::<_, ApiError>(Json(bundles::get(&s, kind, &n).await?.revision))
                },
            ),
        )
        .route(
            &org(&format!("{base}/{{name}}/revisions/{{rev}}")),
            get(move |State(s), Path(p), Query(q)| revision(kind, s, p, q)),
        )
}
