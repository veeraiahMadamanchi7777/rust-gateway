//! The backend side: how a target endpoint reaches its servers.

pub mod balancer;
pub mod client;
mod codes;
mod config;
pub mod health;
mod local;
mod pool;
mod pool_config;
mod send;
mod server;
mod url;

pub use codes::CodeSet;
pub use config::{HttpTarget, Upstream};
pub use local::LocalTarget;
pub use pool::{Member, Pool};
pub use server::{load_servers, TargetServer};

use crate::deployment::Environment;
use gw_bundle::TargetConnection;
use gw_core::ports::HttpClient;
use gw_core::{Fault, MessageContext};
use std::collections::BTreeMap;
use std::sync::Arc;

/// What building a connection needs from the environment.
pub struct TargetContext<'a> {
    /// The environment's target servers by name.
    pub servers: &'a BTreeMap<String, TargetServer>,
    pub http: Arc<dyn HttpClient>,
}

pub enum Connection {
    Http(HttpTarget),
    Local(LocalTarget),
    None,
}

impl Connection {
    pub fn build(connection: &TargetConnection, targets: &TargetContext) -> Result<Self, String> {
        Ok(match connection {
            TargetConnection::Http(element) => Connection::Http(config::parse(element, targets)?),
            TargetConnection::Local(element) => Connection::Local(LocalTarget::parse(element)?),
            TargetConnection::None => Connection::None,
        })
    }

    /// Call the backend with the context's request and store the response
    /// in the context.
    pub async fn send(
        &self,
        env: &Arc<Environment>,
        ctx: &mut MessageContext,
    ) -> Result<(), Fault> {
        match self {
            Connection::Http(target) => target.send(env.services.http.as_ref(), ctx).await,
            Connection::Local(target) => target.send(env, ctx).await,
            Connection::None => Ok(()),
        }
    }
}
