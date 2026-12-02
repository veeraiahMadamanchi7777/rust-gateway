//! `environments/{env}/resourcefiles`: create (`type` and `name` query
//! parameters; the file as the body or the `file` field of a form), get
//! the contents, list (all or of one type), update and delete. Each file
//! is an `EntityKind::ResourceFile` record named `type.name`, holding the
//! bytes in base64 (`data`).

use crate::error::{ApiError, ApiResult};
use crate::path::{check_org, env};
use crate::records;
use crate::resources::environments;
use crate::resources::import_body::zip_from;
use crate::state::MgmtState;
use axum::extract::{Path, Query, Request, State};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::{Json, Router};
use base64::engine::general_purpose::STANDARD;
use base64::Engine;
use gw_control::records::env_key;
use gw_core::ports::{EntityKey, EntityKind, Scope};
use serde::Deserialize;
use serde_json::{json, Value};

const TYPES: [&str; 8] = [
    "java",
    "js",
    "jsc",
    "properties",
    "py",
    "wsdl",
    "xsd",
    "xsl",
];

fn checked(kind: &str) -> ApiResult<&str> {
    match TYPES.contains(&kind) {
        true => Ok(kind),
        false => Err(ApiError::invalid(format!(
            "type `{kind}` is not one of {}",
            TYPES.join(", ")
        ))),
    }
}

fn key(s: &MgmtState, e: &str, kind: &str, name: &str) -> EntityKey {
    env_key(
        &s.organization,
        e,
        EntityKind::ResourceFile,
        &format!("{kind}.{name}"),
    )
}

fn record(kind: &str, name: &str, bytes: &[u8]) -> Value {
    json!({"name": name, "type": kind, "data": STANDARD.encode(bytes)})
}

fn shown(file: &Value) -> Value {
    json!({"name": file["name"], "type": file["type"]})
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct Named {
    name: String,
    #[serde(rename = "type")]
    kind: String,
}

async fn create(
    State(s): State<MgmtState>,
    Path((o, e)): Path<(String, String)>,
    Query(q): Query<Named>,
    request: Request,
) -> ApiResult<Json<Value>> {
    check_org(&s, &o)?;
    environments::require(&s, &e).await?;
    let kind = checked(&q.kind)?;
    if q.name.is_empty() || q.name.chars().count() > 255 {
        return Err(ApiError::invalid(
            "a resource file needs a name of 1 to 255 characters",
        ));
    }
    let file = record(kind, &q.name, &zip_from(request).await?);
    records::create(s.entities.as_ref(), &key(&s, &e, kind, &q.name), &file).await?;
    Ok(Json(shown(&file)))
}

type One = Path<(String, String, String, String)>;

async fn contents(State(s): State<MgmtState>, Path((o, e, t, n)): One) -> ApiResult<Response> {
    check_org(&s, &o)?;
    let file = records::get::<Value>(s.entities.as_ref(), &key(&s, &e, &t, &n))
        .await?
        .body;
    let bytes = STANDARD.decode(file["data"].as_str().unwrap_or_default());
    let bytes = bytes.map_err(|e| ApiError::invalid(format!("stored file: {e}")))?;
    Ok(([("content-type", "application/octet-stream")], bytes).into_response())
}

async fn update(
    State(s): State<MgmtState>,
    Path((o, e, t, n)): One,
    request: Request,
) -> ApiResult<Json<Value>> {
    check_org(&s, &o)?;
    let at = key(&s, &e, &t, &n);
    let current = records::get::<Value>(s.entities.as_ref(), &at).await?;
    let file = record(&t, &n, &zip_from(request).await?);
    records::update(s.entities.as_ref(), &at, &file, current.version).await?;
    Ok(Json(shown(&file)))
}

async fn delete(State(s): State<MgmtState>, Path((o, e, t, n)): One) -> ApiResult<Json<Value>> {
    check_org(&s, &o)?;
    let at = key(&s, &e, &t, &n);
    let current = records::get::<Value>(s.entities.as_ref(), &at).await?;
    records::delete(s.entities.as_ref(), &at).await?;
    Ok(Json(shown(&current.body)))
}

async fn listed(s: &MgmtState, o: &str, e: &str, kind: Option<&str>) -> ApiResult<Json<Value>> {
    check_org(s, o)?;
    environments::require(s, e).await?;
    let all: Vec<Value> = records::list(
        s.entities.as_ref(),
        o,
        &Scope::Environment(e.into()),
        EntityKind::ResourceFile,
    )
    .await?;
    let wanted = all.iter().filter(|f| kind.is_none_or(|k| f["type"] == k));
    Ok(Json(
        json!({ "resourceFile": wanted.map(shown).collect::<Vec<_>>() }),
    ))
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct OfType {
    #[serde(rename = "type")]
    kind: Option<String>,
}

async fn list(
    State(s): State<MgmtState>,
    Path((o, e)): Path<(String, String)>,
    Query(q): Query<OfType>,
) -> ApiResult<Json<Value>> {
    listed(&s, &o, &e, q.kind.as_deref()).await
}

async fn list_type(
    State(s): State<MgmtState>,
    Path((o, e, t)): Path<(String, String, String)>,
) -> ApiResult<Json<Value>> {
    listed(&s, &o, &e, Some(checked(&t)?)).await
}

pub fn routes() -> Router<MgmtState> {
    Router::new()
        .route(&env("/resourcefiles"), get(list).post(create))
        .route(&env("/resourcefiles/{type}"), get(list_type))
        .route(
            &env("/resourcefiles/{type}/{name}"),
            get(contents).put(update).delete(delete),
        )
}
