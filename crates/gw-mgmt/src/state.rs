pub use gw_control::DeployCheck;
use gw_core::ports::{BlobStore, CacheStore, EntityStore};
use std::sync::Arc;

/// What every handler reaches.
#[derive(Clone)]
pub struct MgmtState {
    pub organization: String,
    pub entities: Arc<dyn EntityStore>,
    pub blobs: Arc<dyn BlobStore>,
    /// Requests must carry `Authorization: Bearer <admin_token>`.
    pub admin_token: String,
    pub deploy_check: Option<Arc<dyn DeployCheck>>,
    /// The cache the policies read through, so a write to a key value
    /// map can drop what KeyValueMapOperations cached of it.
    pub cache: Option<Arc<dyn CacheStore>>,
    /// The gateway's trace observer, which debug sessions record through;
    /// without it, debug sessions cannot be created.
    pub trace: Option<Arc<gw_runtime::TraceObserver>>,
    /// The debug sessions created through this process.
    pub debug: Arc<crate::resources::debug_store::DebugStore>,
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
            cache: None,
            trace: None,
            debug: Arc::default(),
        }
    }

    pub fn with_deploy_check(mut self, check: Arc<dyn DeployCheck>) -> Self {
        self.deploy_check = Some(check);
        self
    }

    pub fn with_cache(mut self, cache: Arc<dyn CacheStore>) -> Self {
        self.cache = Some(cache);
        self
    }

    pub fn with_trace(mut self, trace: Arc<gw_runtime::TraceObserver>) -> Self {
        self.trace = Some(trace);
        self
    }

    /// Drop the policy read cache of the key value map stored at `map`.
    pub async fn forget_map(&self, map: &gw_core::ports::EntityKey) -> crate::ApiResult<()> {
        if let Some(cache) = &self.cache {
            gw_domain::kvm_cache::invalidate(cache.as_ref(), map).await?;
        }
        Ok(())
    }
}
