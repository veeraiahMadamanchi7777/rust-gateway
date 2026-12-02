//! The management REST API: Apigee's paths and request formats, on its
//! own port, behind an admin bearer token. Every write goes to the
//! `EntityStore` with the version it expects; gateway instances pick the
//! change up through the change feed.

mod auth;
mod error;
mod ids;
mod operation;
mod page_token;
mod paging;
mod path;
mod records;
pub mod resources;
mod roles;
mod routing_report;
mod state;
mod token_hash;

pub use error::{ApiError, ApiResult};
pub use state::{DeployCheck, MgmtState};

use axum::Router;
use gw_control::records::BundleType;
use resources::*;
use tokio::net::TcpListener;
use tokio::task::JoinHandle;

/// Every route, behind the token check.
pub fn router(state: MgmtState) -> Router {
    Router::new()
        .merge(bundle_routes::routes(BundleType::Proxy))
        .merge(bundle_routes::routes(BundleType::SharedFlow))
        .merge(deployments::routes())
        .merge(deployment_lists::routes())
        .merge(deployment_reports::routes())
        .merge(environments::routes())
        .merge(target_servers::routes())
        .merge(env_groups::routes())
        .merge(attachments::routes())
        .merge(flow_hooks::routes())
        .merge(kvms::routes())
        .merge(kvm_entries::routes())
        .merge(api_products::routes())
        .merge(developers::routes())
        .merge(apps::routes())
        .merge(app_keys::routes())
        .merge(attributes::routes())
        .merge(keystores::routes())
        .merge(keystore_aliases::routes())
        .merge(references::routes())
        .merge(debug_sessions::routes())
        .merge(caches::routes())
        .merge(resource_files::routes())
        .merge(app_groups::routes())
        .merge(tokens::routes())
        .layer(axum::middleware::from_fn_with_state(
            state.clone(),
            auth::require_token,
        ))
        .with_state(state)
}

/// Serve the API on a bound listener until the task is aborted.
pub fn serve(listener: TcpListener, state: MgmtState) -> JoinHandle<()> {
    tokio::spawn(async move {
        let _ = axum::serve(listener, router(state)).await;
    })
}
