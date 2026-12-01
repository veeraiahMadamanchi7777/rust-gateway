//! Lookups the developer, app and key resources share. Developers are
//! stored by id and addressed by email or id; apps are stored by id and
//! addressed by developer and name.

use crate::error::{ApiError, ApiResult};
use crate::records::{self, Versioned};
use crate::state::MgmtState;
use gw_core::ports::{EntityKind, Scope};
use gw_domain::entities::{key, App, Developer};

pub async fn developer(state: &MgmtState, id_or_email: &str) -> ApiResult<Versioned<Developer>> {
    let store = state.entities.as_ref();
    let by_id = key(&state.organization, EntityKind::Developer, id_or_email);
    if let Some(found) = records::find::<Developer>(store, &by_id).await? {
        return Ok(found);
    }
    let all: Vec<Developer> = records::list(
        store,
        &state.organization,
        &Scope::Organization,
        EntityKind::Developer,
    )
    .await?;
    let wanted = id_or_email.to_lowercase();
    let found = all.into_iter().find(|d| d.email.to_lowercase() == wanted);
    let found = found.ok_or_else(|| ApiError::not_found(format!("developer {id_or_email}")))?;
    records::get(
        store,
        &key(
            &state.organization,
            EntityKind::Developer,
            &found.developer_id,
        ),
    )
    .await
}

pub async fn apps_of(state: &MgmtState, developer_id: &str) -> ApiResult<Vec<App>> {
    let store = state.entities.as_ref();
    let all: Vec<App> = records::list(
        store,
        &state.organization,
        &Scope::Organization,
        EntityKind::App,
    )
    .await?;
    Ok(all
        .into_iter()
        .filter(|a| a.developer_id == developer_id)
        .collect())
}

/// The developer and the named app of theirs.
pub async fn app(
    state: &MgmtState,
    developer: &str,
    name: &str,
) -> ApiResult<(Developer, Versioned<App>)> {
    let developer = self::developer(state, developer).await?.body;
    let apps = apps_of(state, &developer.developer_id).await?;
    let found = apps.into_iter().find(|a| a.name == name);
    let found = found.ok_or_else(|| ApiError::not_found(format!("app {name}")))?;
    let app_key = key(&state.organization, EntityKind::App, &found.app_id);
    Ok((
        developer,
        records::get(state.entities.as_ref(), &app_key).await?,
    ))
}

/// Write an app over the version that was read, keeping the key index.
pub async fn save_app(state: &MgmtState, app: &App, version: Option<u64>) -> ApiResult<()> {
    let expected = match version {
        Some(version) => gw_core::ports::Expected::Version(version),
        None => gw_core::ports::Expected::Absent,
    };
    gw_domain::entities::save_app_with(state.entities.as_ref(), &state.organization, app, expected)
        .await?;
    Ok(())
}

/// `approve` / `revoke` as a status; anything else is refused.
pub fn status_for(action: &str) -> ApiResult<&'static str> {
    match action {
        "approve" => Ok("approved"),
        "revoke" => Ok("revoked"),
        other => Err(ApiError::invalid(format!(
            "action must be approve or revoke, not `{other}`"
        ))),
    }
}
