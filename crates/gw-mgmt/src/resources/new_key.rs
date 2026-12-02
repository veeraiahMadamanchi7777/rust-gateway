//! Building a new consumer key for an app.

use crate::error::{ApiError, ApiResult};
use crate::ids;
use crate::records;
use crate::state::MgmtState;
use gw_core::ports::EntityKind;
use gw_domain::entities::{key, Credential, ProductRef};
use serde_json::Value;

/// A key issued at `now` that expires `expires_in_ms` later, or never
/// when negative.
pub fn credential(
    now: i64,
    consumer_key: Option<&str>,
    secret: Option<&str>,
    expires_in_ms: i64,
) -> Credential {
    let issued_at = now;
    Credential {
        consumer_key: consumer_key.map_or_else(|| ids::random(32), str::to_string),
        consumer_secret: secret.map_or_else(|| ids::random(16), str::to_string),
        status: "approved".into(),
        issued_at,
        expires_at: if expires_in_ms > 0 {
            issued_at + expires_in_ms
        } else {
            -1
        },
        ..Default::default()
    }
}

/// Product references for named products: approved, or pending when the
/// product's `approvalType` is `manual`. Unknown products are refused.
pub async fn products(state: &MgmtState, names: &[String]) -> ApiResult<Vec<ProductRef>> {
    let mut out = Vec::new();
    for name in names {
        let product_key = key(&state.organization, EntityKind::ApiProduct, name);
        let found = records::find::<Value>(state.entities.as_ref(), &product_key).await?;
        let product =
            found.ok_or_else(|| ApiError::invalid(format!("API product {name} does not exist")))?;
        let manual = product.body["approvalType"].as_str() == Some("manual");
        let status = if manual { "pending" } else { "approved" };
        out.push(ProductRef {
            apiproduct: name.clone(),
            status: status.into(),
        });
    }
    Ok(out)
}

/// A number given as a JSON number or string (`keyExpiresIn`).
pub fn number(value: &Value) -> i64 {
    match value {
        Value::Number(n) => n.as_i64().unwrap_or(-1),
        Value::String(s) => s.trim().parse().unwrap_or(-1),
        _ => -1,
    }
}

/// The names in a JSON list of strings.
pub fn names(value: &Value) -> Vec<String> {
    let items = value.as_array().map(Vec::as_slice).unwrap_or_default();
    items
        .iter()
        .filter_map(|v| v.as_str().map(str::to_string))
        .collect()
}
