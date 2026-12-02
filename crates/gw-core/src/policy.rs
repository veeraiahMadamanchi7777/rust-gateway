use crate::context::MessageContext;
use crate::element::Element;
use crate::fault::Fault;
use async_trait::async_trait;
use std::collections::BTreeMap;
use std::sync::Arc;

/// A configuration mistake found when a bundle is deployed.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("policy `{policy}`: {message}")]
pub struct ConfigError {
    pub policy: String,
    pub message: String,
}

impl ConfigError {
    pub fn new(policy: &str, message: impl Into<String>) -> Self {
        ConfigError {
            policy: policy.to_string(),
            message: message.into(),
        }
    }
}

/// A policy as written in a bundle: what every policy shares, plus its own
/// configuration as an element tree.
#[derive(Debug, Clone)]
pub struct PolicyDef {
    /// The root element name, such as `SpikeArrest`.
    pub kind: String,
    pub name: String,
    pub enabled: bool,
    pub continue_on_error: bool,
    pub config: Element,
    /// The bundle's resource files by path, such as `jsc/set-headers.js`.
    pub resources: Arc<BTreeMap<String, Vec<u8>>>,
}

impl PolicyDef {
    pub fn from_element(config: Element) -> Result<Self, ConfigError> {
        let name = config
            .attr("name")
            .filter(|n| !n.is_empty())
            .ok_or_else(|| ConfigError::new(&config.name, "the `name` attribute is required"))?
            .to_string();
        Ok(PolicyDef {
            kind: config.name.clone(),
            name,
            enabled: config.bool_attr("enabled", true),
            continue_on_error: config.bool_attr("continueOnError", false),
            config,
            resources: Arc::default(),
        })
    }
}

/// A policy ready to run. Built once per deployment, run on every request.
#[async_trait]
pub trait Policy: Send + Sync {
    async fn execute(&self, ctx: &mut MessageContext) -> Result<(), Fault>;

    /// Called once when the deployment the policy belongs to goes into
    /// service, before it takes traffic: the place for work Apigee does
    /// at deployment (KeyValueMapOperations `<InitialEntries>`). A failure
    /// is reported, not fatal; the policy may retry when it runs.
    async fn deployed(&self, _at: &Deployed<'_>) -> Result<(), String> {
        Ok(())
    }
}

/// Where a policy was deployed, for [`Policy::deployed`].
pub struct Deployed<'a> {
    pub services: &'a crate::Services,
    /// The API proxy and its revision; `None` for a shared flow.
    pub proxy: Option<(&'a str, &'a str)>,
}

/// Builds a runnable policy from its definition, reporting config mistakes.
pub type PolicyFactory = fn(&PolicyDef) -> Result<Arc<dyn Policy>, ConfigError>;
