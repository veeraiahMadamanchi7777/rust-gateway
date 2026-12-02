//! A debug session's recorded transactions: `data` lists their ids (at
//! most the session's `count`, and `limit`), `data/{id}` gives one as a
//! `DebugSessionTransaction`, `DELETE data` empties the session, which
//! goes on recording.

use crate::error::{ApiError, ApiResult};
use crate::path::env;
use crate::resources::debug_sessions::deployed;
use crate::resources::debug_store::{trace_id, DebugSession};
use crate::state::MgmtState;
use axum::extract::{Path, Query, State};
use axum::routing::get;
use axum::{Json, Router};
use gw_runtime::observe::Transaction;
use serde::Deserialize;
use serde_json::{json, Value};

type OneSession = Path<(String, String, String, String, String)>;
type OneTransaction = Path<(String, String, String, String, String, String)>;

/// The session's trace id and what it recorded, up to its `count`.
async fn recorded(
    s: &MgmtState,
    (o, e, a, r, n): (String, String, String, String, String),
) -> ApiResult<(String, DebugSession, Vec<Transaction>)> {
    let revision = deployed(s, &(o, e, a.clone(), r)).await?;
    let session: DebugSession = s
        .debug
        .get(&revision, &n)
        .ok_or_else(|| ApiError::not_found(format!("debug session {n}")))?;
    let trace = s
        .trace
        .as_ref()
        .ok_or_else(|| ApiError::not_found(format!("debug session {n}")))?;
    let id = trace_id(&revision, &n);
    let mut all = trace.transactions(&id);
    all.truncate(session.count as usize);
    if session.expired(s.now_millis()) {
        trace.stop_session(&id);
    }
    Ok((id, session, all))
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct Limit {
    limit: Option<usize>,
}

async fn list(
    State(s): State<MgmtState>,
    Path(p): OneSession,
    Query(q): Query<Limit>,
) -> ApiResult<Json<Vec<String>>> {
    let (_, _, all) = recorded(&s, p).await?;
    let ids = all.into_iter().map(|t| t.message_id);
    Ok(Json(ids.take(q.limit.unwrap_or(usize::MAX)).collect()))
}

async fn one(
    State(s): State<MgmtState>,
    Path((o, e, a, r, n, t)): OneTransaction,
) -> ApiResult<Json<Value>> {
    let (_, _, all) = recorded(&s, (o, e, a, r, n)).await?;
    let found = all.into_iter().find(|x| x.message_id == t);
    let found = found.ok_or_else(|| ApiError::not_found(format!("transaction {t}")))?;
    Ok(Json(crate::resources::debug_points::transaction(&found)))
}

async fn delete(State(s): State<MgmtState>, Path(p): OneSession) -> ApiResult<Json<Value>> {
    let proxy = p.2.clone();
    let (id, session, _) = recorded(&s, p).await?;
    if let Some(trace) = &s.trace {
        trace.stop_session(&id);
        let filter = crate::resources::debug_sessions::condition(&session)?;
        trace.start_filtered_session(&id, Some(&proxy), filter);
    }
    Ok(Json(json!({})))
}

pub fn routes(base: &str) -> Router<MgmtState> {
    Router::new()
        .route(
            &env(&format!("{base}/{{session}}/data")),
            get(list).delete(delete),
        )
        .route(
            &env(&format!("{base}/{{session}}/data/{{transaction}}")),
            get(one),
        )
}
