//! `environments/{env}/apis/{api}/revisions/{rev}/debugsessions`: create,
//! get and list. A session records the requests to the proxy (in this
//! process) that its `filter` holds for, every one without a filter,
//! until it times out.

use crate::error::{ApiError, ApiResult};
use crate::page_token::PageToken;
use crate::path::{check_org, env};
use crate::records;
use crate::resources::debug_store::{trace_id, DebugSession};
use crate::state::MgmtState;
use axum::extract::{Path, Query, State};
use axum::routing::get;
use axum::{Json, Router};
use gw_control::records::{env_key, BundleType, Deployment};
use gw_core::ports::EntityKind;
use gw_expr::Condition;
use serde::Deserialize;
use serde_json::{json, Value};

pub type Revision = (String, String, String, String);

/// "Assumed: ten minutes, as Apigee's debug tool runs a session."
const DEFAULT_TIMEOUT: i64 = 600;

/// The revision must be the one deployed in the environment; the key of
/// its sessions is returned.
pub async fn deployed(s: &MgmtState, (o, e, api, rev): &Revision) -> ApiResult<String> {
    check_org(s, o)?;
    let key = env_key(
        o,
        e,
        EntityKind::Deployment,
        &Deployment::record_name(BundleType::Proxy, api),
    );
    let found = records::find::<Deployment>(s.entities.as_ref(), &key).await?;
    match found.filter(|d| &d.body.revision == rev) {
        Some(_) => Ok(format!("{e}/{api}/{rev}")),
        None => Err(ApiError::not_found(format!(
            "deployment of {api} revision {rev} in {e}"
        ))),
    }
}

fn number(body: &Value, field: &str, default: i64, range: (i64, i64)) -> ApiResult<i64> {
    let value = match &body[field] {
        Value::Null => default,
        Value::String(text) => text
            .trim()
            .parse()
            .map_err(|_| ApiError::invalid(format!("{field} must be a number")))?,
        other => other
            .as_i64()
            .ok_or_else(|| ApiError::invalid(format!("{field} must be a number")))?,
    };
    match (range.0..=range.1).contains(&value) {
        true => Ok(value),
        false => Err(ApiError::invalid(format!(
            "{field} must be from {} to {}",
            range.0, range.1
        ))),
    }
}

pub fn shown(session: &DebugSession) -> Value {
    let created =
        time::OffsetDateTime::from_unix_timestamp_nanos(session.created_ms as i128 * 1_000_000);
    let created = created.ok().and_then(|t| {
        t.format(&time::format_description::well_known::Rfc3339)
            .ok()
    });
    let mut shown = json!({
        "name": session.name, "validity": session.validity, "count": session.count,
        "tracesize": session.tracesize, "timeout": session.timeout.to_string(),
        "createTime": created.unwrap_or_default(),
    });
    if let Some(filter) = &session.filter {
        shown["filter"] = json!(filter);
    }
    shown
}

/// The session's filter, parsed as a flow condition.
pub fn condition(session: &DebugSession) -> ApiResult<Option<Condition>> {
    let Some(filter) = &session.filter else {
        return Ok(None);
    };
    let parsed = Condition::parse(filter);
    let parsed = parsed.map_err(|e| ApiError::invalid(format!("filter is not a condition: {e}")));
    Ok(Some(parsed?))
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct CreateQuery {
    timeout: Option<String>,
}

async fn create(
    State(s): State<MgmtState>,
    Path(p): Path<Revision>,
    Query(q): Query<CreateQuery>,
    Json(body): Json<Value>,
) -> ApiResult<Json<Value>> {
    let revision = deployed(&s, &p).await?;
    let trace = s
        .trace
        .clone()
        .ok_or_else(|| ApiError::invalid("debug sessions are not available here"))?;
    let query_timeout = json!(q.timeout.unwrap_or_else(|| DEFAULT_TIMEOUT.to_string()));
    let timeout = number(&body, "timeout", 0, (0, i64::MAX))
        .ok()
        .filter(|t| *t > 0);
    let session = DebugSession {
        name: body["name"]
            .as_str()
            .map_or_else(crate::ids::uuid, str::to_string),
        validity: number(&body, "validity", 10, (1, 15))?,
        count: number(&body, "count", 10, (1, 15))?,
        tracesize: number(&body, "tracesize", 5120, (0, 5120))?,
        timeout: match timeout {
            Some(t) => t,
            None => number(
                &json!({ "t": query_timeout }),
                "t",
                DEFAULT_TIMEOUT,
                (1, i64::MAX),
            )?,
        },
        created_ms: s.now_millis(),
        filter: body["filter"].as_str().map(str::to_string),
    };
    let filter = condition(&session)?;
    if !s.debug.insert(&revision, session.clone()) {
        return Err(ApiError::exists(format!("debug session {}", session.name)));
    }
    let id = trace_id(&revision, &session.name);
    trace.start_filtered_session(&id, Some(&p.2), filter);
    Ok(Json(shown(&session)))
}

async fn one(
    State(s): State<MgmtState>,
    Path((o, e, a, r, n)): Path<(String, String, String, String, String)>,
) -> ApiResult<Json<Value>> {
    let revision = deployed(&s, &(o, e, a, r)).await?;
    let found = s.debug.get(&revision, &n);
    Ok(Json(shown(&found.ok_or_else(|| {
        ApiError::not_found(format!("debug session {n}"))
    })?)))
}

async fn list(
    State(s): State<MgmtState>,
    Path(p): Path<Revision>,
    Query(paging): Query<PageToken>,
) -> ApiResult<Json<Value>> {
    let revision = deployed(&s, &p).await?;
    let open: Vec<DebugSession> = s
        .debug
        .of_revision(&revision)
        .into_iter()
        .filter(|d| !d.expired(s.now_millis()))
        .collect();
    let page = paging.page(open, |d| d.name.as_str(), 25)?;
    Ok(Json(page.shown(
        "sessions",
        |d| json!({"id": d.name, "timestampMs": d.created_ms.to_string()}),
    )))
}

pub fn routes() -> Router<MgmtState> {
    let base = "/apis/{api}/revisions/{rev}/debugsessions";
    Router::new()
        .route(&env(base), get(list).post(create))
        .route(&env(&format!("{base}/{{session}}")), get(one))
        .merge(crate::resources::debug_data::routes(base))
}
