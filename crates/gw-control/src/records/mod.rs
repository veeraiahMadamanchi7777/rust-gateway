//! The JSON shape of the records the control plane keeps, one type per
//! file. Bodies follow the Apigee management API resources of the same
//! name, plus the few fields a gateway needs to find related records.
//!
//! | `EntityKind`         | Scope            | Record name             | Type            |
//! |----------------------|------------------|-------------------------|-----------------|
//! | `Environment`        | organization     | the environment         | [`Environment`] |
//! | `EnvGroup`           | organization     | the group               | [`EnvGroup`]    |
//! | `EnvGroupAttachment` | organization     | `group.environment`     | [`Attachment`]  |
//! | `ApiProxy`           | organization     | the proxy               | [`Bundle`]      |
//! | `SharedFlow`         | organization     | the shared flow         | [`Bundle`]      |
//! | `ProxyRevision`      | proxy (its name) | the revision number     | [`Revision`]    |
//! | `SharedFlowRevision` | proxy (its name) | the revision number     | [`Revision`]    |
//! | `Deployment`         | environment      | `apis.N`/`sharedflows.N`| [`Deployment`]  |
//! | `FlowHook`           | environment      | the hook point          | [`FlowHook`]    |
//! | `TargetServer`       | environment      | the server              | Apigee `TargetServer` |
//!
//! A revision's bundle zip is in the `BlobStore` under [`Revision::bundle`].

mod bundle;
mod deployment;
mod env_group;
mod environment;
mod flow_hook;

pub use bundle::{Bundle, BundleType, Revision};
pub use deployment::Deployment;
pub use env_group::{Attachment, EnvGroup};
pub use environment::Environment;
pub use flow_hook::{FlowHook, HOOK_POINTS};

use gw_core::ports::{EntityKey, EntityKind, Scope};
use std::time::{SystemTime, UNIX_EPOCH};

pub fn org_key(org: &str, kind: EntityKind, name: &str) -> EntityKey {
    EntityKey::new(org, Scope::Organization, kind, name)
}

pub fn env_key(org: &str, env: &str, kind: EntityKind, name: &str) -> EntityKey {
    EntityKey::new(org, Scope::Environment(env.to_string()), kind, name)
}

/// Epoch milliseconds, as Apigee writes `createdAt` (a string).
pub fn now_millis() -> String {
    let now = SystemTime::now().duration_since(UNIX_EPOCH);
    now.map(|d| d.as_millis()).unwrap_or_default().to_string()
}
