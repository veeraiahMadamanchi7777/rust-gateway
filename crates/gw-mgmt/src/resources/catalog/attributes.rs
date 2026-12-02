//! `.../attributes` of developers, developer apps and API products: list
//! them, replace them all (POST, an `Attributes` body), and get, update
//! or delete one (`.../attributes/{name}`).

use crate::error::{ApiError, ApiResult};
use crate::path::{check_org, org};
use crate::resources::attribute_owner::Owner;
use crate::state::MgmtState;
use axum::extract::{Path, State};
use axum::routing::get;
use axum::{Json, Router};
use gw_domain::entities::Attribute;
use serde::Deserialize;
use serde_json::{json, Value};
use std::collections::HashMap;

type Params = Path<HashMap<String, String>>;

/// Apigee's `Attributes`.
#[derive(Deserialize, Default)]
#[serde(default)]
struct Attributes {
    attribute: Vec<Attribute>,
}

fn owner(s: &MgmtState, params: &HashMap<String, String>) -> ApiResult<Owner> {
    check_org(s, params.get("org").map_or("", String::as_str))?;
    Ok(Owner::from_path(params))
}

fn named(params: &HashMap<String, String>) -> String {
    params.get("attribute").cloned().unwrap_or_default()
}

fn missing(name: &str) -> ApiError {
    ApiError::not_found(format!("attribute {name}"))
}

async fn list(State(s): State<MgmtState>, Path(p): Params) -> ApiResult<Json<Value>> {
    let all = owner(&s, &p)?.read(&s).await?;
    Ok(Json(json!({ "attribute": all })))
}

async fn replace(
    State(s): State<MgmtState>,
    Path(p): Params,
    Json(body): Json<Attributes>,
) -> ApiResult<Json<Value>> {
    let given = body.attribute;
    let all = owner(&s, &p)?
        .edit(&s, |a| {
            *a = given;
            Ok(a.clone())
        })
        .await?;
    Ok(Json(json!({ "attribute": all })))
}

async fn one(State(s): State<MgmtState>, Path(p): Params) -> ApiResult<Json<Attribute>> {
    let name = named(&p);
    let all = owner(&s, &p)?.read(&s).await?;
    let found = all.into_iter().find(|x| x.name == name);
    Ok(Json(found.ok_or_else(|| missing(&name))?))
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct NewValue {
    value: String,
}

async fn update(
    State(s): State<MgmtState>,
    Path(p): Params,
    Json(body): Json<NewValue>,
) -> ApiResult<Json<Attribute>> {
    let set = Attribute {
        name: named(&p),
        value: body.value,
    };
    let shown = set.clone();
    owner(&s, &p)?
        .edit(&s, |a| {
            match a.iter_mut().find(|x| x.name == set.name) {
                Some(found) => found.value = set.value,
                None => a.push(set),
            }
            Ok(())
        })
        .await?;
    Ok(Json(shown))
}

async fn delete(State(s): State<MgmtState>, Path(p): Params) -> ApiResult<Json<Attribute>> {
    let name = named(&p);
    let removed = owner(&s, &p)?
        .edit(&s, |a| {
            let index = a
                .iter()
                .position(|x| x.name == name)
                .ok_or_else(|| missing(&name))?;
            Ok(a.remove(index))
        })
        .await?;
    Ok(Json(removed))
}

pub fn routes() -> Router<MgmtState> {
    let owners = [
        "/developers/{developer}",
        "/developers/{developer}/apps/{app}",
        "/apiproducts/{product}",
    ];
    let mut router = Router::new();
    for at in owners {
        router = router
            .route(&org(&format!("{at}/attributes")), get(list).post(replace))
            .route(
                &org(&format!("{at}/attributes/{{attribute}}")),
                get(one).post(update).delete(delete),
            );
    }
    router
}
