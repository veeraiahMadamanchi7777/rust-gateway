//! The backend side: how a target endpoint reaches its servers.

/// The load-balancing algorithms, shared with ServiceCallout.
pub use gw_domain::balancer;
mod balanced;
pub mod client;
mod codes;
mod compression;
mod config;
pub(crate) mod faults;
pub mod health;
mod local;
mod pool;
mod pool_config;
mod properties;
mod send;
mod server;
mod url;

pub use codes::CodeSet;
pub use config::{HttpTarget, Upstream};
pub use gw_domain::SslInfo;
pub use local::LocalTarget;
pub use pool::{Member, Pool};
pub use properties::{Retain, TargetProperties};
pub use send::Call;
pub use server::{load_servers, TargetServer};

use crate::deployment::Environment;
use gw_bundle::TargetConnection;
use gw_core::ports::{BodyStream, HttpClient};
use gw_core::{Fault, MessageContext};
use std::collections::BTreeMap;
use std::sync::Arc;

/// What building a connection needs from the environment.
pub struct TargetContext<'a> {
    /// The environment's target servers by name.
    pub servers: &'a BTreeMap<String, TargetServer>,
    pub http: Arc<dyn HttpClient>,
    /// Keystores and references, for health checks over TLS.
    pub tls: Arc<gw_domain::entities::TlsStores>,
}

/// Bodies that are streamed rather than held in the context: the
/// client's request on its way in, the backend's response on its way out.
#[derive(Default)]
pub struct Bodies {
    pub request: Option<BodyStream>,
    pub response: Option<BodyStream>,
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
        bodies: &mut Bodies,
    ) -> Result<(), Fault> {
        match self {
            Connection::Http(target) => target.send(Call { env, ctx, bodies }).await,
            Connection::Local(target) => target.send(env, ctx, bodies).await,
            Connection::None => Ok(()),
        }
    }

    /// The HTTP target's properties, when this is one.
    pub fn properties(&self) -> Option<&TargetProperties> {
        match self {
            Connection::Http(target) => Some(&target.properties),
            _ => None,
        }
    }
}
