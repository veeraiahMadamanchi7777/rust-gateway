//! Which scopes a token gets: the scopes the app recognizes (its own, or
//! else the union of its API products' scopes), filtered by what the
//! request asks for.

use crate::security::consumer::Consumer;
use gw_core::ports::{EntityKind, StoreResult};
use gw_core::Services;
use gw_domain::entities::{self, ApiProduct};
use std::time::Duration;

/// The scopes the app recognizes, in order, without repeats.
pub async fn recognized(services: &Services, consumer: &Consumer) -> StoreResult<Vec<String>> {
    recognized_within(services, consumer, None).await
}

/// As [`recognized`], accepting products cached no more than `max_age` ago.
pub async fn recognized_within(
    services: &Services,
    consumer: &Consumer,
    max_age: Option<Duration>,
) -> StoreResult<Vec<String>> {
    if !consumer.app.scopes.is_empty() {
        return Ok(consumer.app.scopes.clone());
    }
    let mut scopes: Vec<String> = Vec::new();
    let products = consumer.credential.api_products.iter();
    for product in products.filter(|p| p.status.eq_ignore_ascii_case("approved")) {
        let kind = EntityKind::ApiProduct;
        let name = &product.apiproduct;
        let loaded = entities::load_within::<ApiProduct>(services, kind, name, max_age).await?;
        for scope in loaded.map(|p| p.scopes).unwrap_or_default() {
            if !scopes.contains(&scope) {
                scopes.push(scope);
            }
        }
    }
    Ok(scopes)
}

/// The scopes granted: every recognized scope when none is requested,
/// otherwise the requested ones the app recognizes (possibly none).
pub fn granted(recognized: &[String], requested: Option<&str>) -> String {
    let requested: Vec<&str> = requested.unwrap_or("").split_whitespace().collect();
    if requested.is_empty() {
        return recognized.join(" ");
    }
    let kept = requested
        .into_iter()
        .filter(|r| recognized.iter().any(|s| s == r));
    kept.collect::<Vec<_>>().join(" ")
}

/// The scopes for a request of `consumer` that asks for `requested`.
pub async fn grant(
    services: &Services,
    consumer: &Consumer,
    requested: Option<&str>,
) -> StoreResult<String> {
    Ok(granted(&recognized(services, consumer).await?, requested))
}

/// A token's scopes are acceptable at verification when it has none, or
/// when one of them is still recognized by the app (working-scopes#summary).
pub fn still_recognized(recognized: &[String], token_scope: &str) -> bool {
    let mut held = token_scope.split_whitespace().peekable();
    held.peek().is_none() || held.any(|s| recognized.iter().any(|r| r == s))
}
