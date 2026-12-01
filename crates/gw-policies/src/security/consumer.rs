//! From a consumer key to the app and developer behind it, with the
//! status checks Apigee makes on each.

use super::faults;
use gw_core::ports::{EntityKind, StoreResult};
use gw_core::Services;
use gw_domain::entities::{self, App, Credential, Developer};
use gw_kit::FaultSpec;
use std::time::{Duration, UNIX_EPOCH};

pub struct Consumer {
    pub credential: Credential,
    pub app: App,
    pub developer: Developer,
}

/// Why a consumer key was turned down.
pub type Denied = FaultSpec;

impl Consumer {
    /// Look a key up. `Ok(Err(..))` is a refusal; `Err` a store failure.
    pub async fn find(services: &Services, key: &str) -> StoreResult<Result<Consumer, Denied>> {
        Consumer::find_within(services, key, None).await
    }

    /// As [`find`](Self::find), accepting records cached no more than
    /// `max_age` ago (`entity_cache`).
    pub async fn find_within(
        services: &Services,
        key: &str,
        max_age: Option<Duration>,
    ) -> StoreResult<Result<Consumer, Denied>> {
        let (store, org) = (services.entities.as_ref(), &services.organization);
        let found = entities::find_key_within(store, org, key, max_age).await?;
        let Some((app, credential)) = found else {
            return Ok(Err(faults::INVALID_API_KEY));
        };
        let now = services
            .clock
            .now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default();
        let expired = credential.expires_at > 0 && credential.expires_at <= now.as_millis() as i64;
        if expired {
            return Ok(Err(faults::INVALID_API_KEY));
        }
        if !credential.status.eq_ignore_ascii_case("approved") {
            return Ok(Err(faults::API_KEY_NOT_APPROVED));
        }
        if !app.status.eq_ignore_ascii_case("approved") {
            return Ok(Err(faults::APP_NOT_APPROVED));
        }
        let developer = entities::load_within::<Developer>(
            services,
            EntityKind::Developer,
            &app.developer_id,
            max_age,
        );
        let Some(developer) = developer
            .await?
            .filter(|d| d.status.eq_ignore_ascii_case("active"))
        else {
            return Ok(Err(faults::DEVELOPER_NOT_ACTIVE));
        };
        Ok(Ok(Consumer {
            credential,
            app,
            developer,
        }))
    }
}
