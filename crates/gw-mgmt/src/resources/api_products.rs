//! `apiproducts`. Bodies are Apigee's `ApiProduct`, kept as given so
//! fields this gateway does not use survive; the policies read them
//! through `gw_domain::entities::ApiProduct`.

use crate::error::{ApiError, ApiResult};
use crate::ids::now_millis;
use crate::paging::{flag, StartCount};
use crate::path::{check_org, org};
use crate::records;
use crate::state::MgmtState;
use axum::extract::{Path, Query, State};
use axum::routing::get;
use axum::{Json, Router};
use gw_core::ports::{EntityKind, Scope};
use gw_domain::entities::key;
use serde::Deserialize;
use serde_json::{json, Value};

type OneProduct = Path<(String, String)>;

async fn create(
    State(s): State<MgmtState>,
    Path(o): Path<String>,
    Json(mut body): Json<Value>,
) -> ApiResult<Json<Value>> {
    check_org(&s, &o)?;
    let name = body["name"]
        .as_str()
        .filter(|n| !n.is_empty())
        .map(str::to_string);
    let name = name.ok_or_else(|| ApiError::invalid("an API product needs a name"))?;
    let now = now_millis().to_string();
    body["createdAt"] = json!(now);
    body["lastModifiedAt"] = json!(now);
    records::create(
        s.entities.as_ref(),
        &key(&o, EntityKind::ApiProduct, &name),
        &body,
    )
    .await?;
    Ok(Json(body))
}

fn product_name(product: &Value) -> &str {
    product["name"].as_str().unwrap_or_default()
}

#[derive(Debug, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct ProductQuery {
    start_key: Option<String>,
    count: Option<String>,
    expand: Option<String>,
}

/// Apigee returns at most 1000 products per call.
const MAX_PRODUCTS: usize = 1000;

async fn list(
    State(s): State<MgmtState>,
    Path(o): Path<String>,
    Query(page): Query<ProductQuery>,
) -> ApiResult<Json<Value>> {
    check_org(&s, &o)?;
    let all: Vec<Value> = records::list(
        s.entities.as_ref(),
        &o,
        &Scope::Organization,
        EntityKind::ApiProduct,
    )
    .await?;
    let expand = flag(&page.expand, "expand")?;
    let paging = StartCount {
        start_key: page.start_key,
        count: page.count,
    };
    let products = paging.apply(all, product_name, MAX_PRODUCTS);
    let shown = |p: Value| match expand {
        true => p,
        false => json!({"name": product_name(&p)}),
    };
    let products: Vec<Value> = products.into_iter().map(shown).collect();
    Ok(Json(json!({ "apiProduct": products })))
}

async fn one(State(s): State<MgmtState>, Path((o, n)): OneProduct) -> ApiResult<Json<Value>> {
    check_org(&s, &o)?;
    Ok(Json(
        records::get(s.entities.as_ref(), &key(&o, EntityKind::ApiProduct, &n))
            .await?
            .body,
    ))
}

async fn update(
    State(s): State<MgmtState>,
    Path((o, n)): OneProduct,
    Json(mut body): Json<Value>,
) -> ApiResult<Json<Value>> {
    check_org(&s, &o)?;
    let product_key = key(&o, EntityKind::ApiProduct, &n);
    let current = records::get::<Value>(s.entities.as_ref(), &product_key).await?;
    body["name"] = json!(n);
    body["createdAt"] = current.body["createdAt"].clone();
    body["lastModifiedAt"] = json!(now_millis().to_string());
    records::update(s.entities.as_ref(), &product_key, &body, current.version).await?;
    Ok(Json(body))
}

async fn delete(State(s): State<MgmtState>, Path((o, n)): OneProduct) -> ApiResult<Json<Value>> {
    check_org(&s, &o)?;
    let product_key = key(&o, EntityKind::ApiProduct, &n);
    let current = records::get::<Value>(s.entities.as_ref(), &product_key).await?;
    records::delete(s.entities.as_ref(), &product_key).await?;
    Ok(Json(current.body))
}

pub fn routes() -> Router<MgmtState> {
    Router::new()
        .route(&org("/apiproducts"), get(list).post(create))
        .route(
            &org("/apiproducts/{product}"),
            get(one).put(update).delete(delete),
        )
}
