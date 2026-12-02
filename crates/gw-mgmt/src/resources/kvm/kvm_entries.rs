//! `keyvaluemaps/{map}/entries`: one entry at a time, written into the
//! map record with the version that was read.

use crate::error::{ApiError, ApiResult};
use crate::page_token::PageToken;
use crate::records;
use crate::resources::kvm_scope::{self, map_key, param, Entry, Map, Params};
use crate::state::MgmtState;
use axum::extract::{Path, Query, State};
use axum::routing::get;
use axum::{Json, Router};
use serde_json::{json, Value};

async fn edit(
    state: &MgmtState,
    p: &Params,
    change: impl FnOnce(&mut Map) -> ApiResult<Value>,
) -> ApiResult<Json<Value>> {
    let key = map_key(state, p)?;
    let mut current = records::get::<Map>(state.entities.as_ref(), &key).await?;
    let shown = change(&mut current.body)?;
    records::update(
        state.entities.as_ref(),
        &key,
        &current.body,
        current.version,
    )
    .await?;
    state.forget_map(&key).await?;
    Ok(Json(shown))
}

fn entry_of(body: &Value) -> ApiResult<Entry> {
    let name = body["name"].as_str().filter(|n| !n.is_empty());
    let name = name.ok_or_else(|| ApiError::invalid("an entry needs a name"))?;
    let value = body["value"]
        .as_str()
        .ok_or_else(|| ApiError::invalid("an entry needs a value"))?;
    Ok(Entry::new(name, value))
}

async fn create(
    State(s): State<MgmtState>,
    Path(p): Path<Params>,
    Json(body): Json<Value>,
) -> ApiResult<Json<Value>> {
    let entry = entry_of(&body)?;
    edit(&s, &p, |map| {
        if map.entry.iter().any(|e| e.name == entry.name) {
            return Err(ApiError::exists(format!("entry {}", entry.name)));
        }
        map.entry.push(entry.clone());
        Ok(entry.shown())
    })
    .await
}

async fn update(
    State(s): State<MgmtState>,
    Path(p): Path<Params>,
    Json(mut body): Json<Value>,
) -> ApiResult<Json<Value>> {
    body["name"] = json!(param(&p, "entry")?);
    let entry = entry_of(&body)?;
    edit(&s, &p, |map| {
        let found = map.entry.iter_mut().find(|e| e.name == entry.name);
        *found.ok_or_else(|| ApiError::not_found(format!("entry {}", entry.name)))? = entry.clone();
        Ok(entry.shown())
    })
    .await
}

async fn remove(State(s): State<MgmtState>, Path(p): Path<Params>) -> ApiResult<Json<Value>> {
    let name = param(&p, "entry")?.to_string();
    edit(&s, &p, |map| {
        let index = map.entry.iter().position(|e| e.name == name);
        let index = index.ok_or_else(|| ApiError::not_found(format!("entry {name}")))?;
        Ok(map.entry.remove(index).shown())
    })
    .await
}

async fn one(State(s): State<MgmtState>, Path(p): Path<Params>) -> ApiResult<Json<Value>> {
    let map = records::get::<Map>(s.entities.as_ref(), &map_key(&s, &p)?)
        .await?
        .body;
    let name = param(&p, "entry")?;
    let found = map.entry.iter().find(|e| e.name == name);
    Ok(Json(
        found
            .ok_or_else(|| ApiError::not_found(format!("entry {name}")))?
            .shown(),
    ))
}

/// At most 100 entries a page unless `pageSize` says otherwise.
const ENTRIES_PER_PAGE: usize = 100;

async fn list(
    State(s): State<MgmtState>,
    Path(p): Path<Params>,
    Query(paging): Query<PageToken>,
) -> ApiResult<Json<Value>> {
    let map = records::get::<Map>(s.entities.as_ref(), &map_key(&s, &p)?)
        .await?
        .body;
    let page = paging.page(map.entry, |e| e.name.as_str(), ENTRIES_PER_PAGE)?;
    Ok(Json(page.shown("keyValueEntries", |e| e.shown())))
}

pub fn routes() -> Router<MgmtState> {
    let mut router = Router::new();
    for prefix in kvm_scope::prefixes() {
        router = router
            .route(&format!("{prefix}/{{map}}/entries"), get(list).post(create))
            .route(
                &format!("{prefix}/{{map}}/entries/{{entry}}"),
                get(one).put(update).delete(remove),
            );
    }
    router
}
