use async_trait::async_trait;
use gw_control::records::BundleType;
use gw_core::ports::{BlobStore, EntityStore};
use std::sync::Arc;

/// A trial of a deployment before it is recorded: the gateway builds the
/// environment with the new revision and reports why it would fail.
#[async_trait]
pub trait DeployCheck: Send + Sync {
    async fn check(
        &self,
        env: &str,
        kind: BundleType,
        name: &str,
        revision: &str,
    ) -> Result<(), String>;
}

/// What every handler reaches.
#[derive(Clone)]
pub struct MgmtState {
    pub organization: String,
    pub entities: Arc<dyn EntityStore>,
    pub blobs: Arc<dyn BlobStore>,
    /// Requests must carry `Authorization: Bearer <admin_token>`.
    pub admin_token: String,
    pub deploy_check: Option<Arc<dyn DeployCheck>>,
}

impl MgmtState {
    pub fn new(
        organization: &str,
        entities: Arc<dyn EntityStore>,
        blobs: Arc<dyn BlobStore>,
        admin_token: &str,
    ) -> Self {
        MgmtState {
            organization: organization.to_string(),
            entities,
            blobs,
            admin_token: admin_token.to_string(),
            deploy_check: None,
        }
    }

    pub fn with_deploy_check(mut self, check: Arc<dyn DeployCheck>) -> Self {
        self.deploy_check = Some(check);
        self
    }
}
