//! What a policy factory may know about the deployment it is built for,
//! beyond its own XML.

use crate::policy::PolicyDef;
use std::collections::BTreeMap;
use std::sync::Arc;

/// Where a policy is deployed: organization, environment, the bundle and
/// its other policies. Built by the deployment builder for every policy
/// of a bundle; a policy built on its own (`PolicyRegistry::build`) gets
/// `DeployContext::default()`, which knows none of these.
#[derive(Debug, Clone, Default)]
pub struct DeployContext {
    pub organization: String,
    pub environment: String,
    /// The API proxy the policy belongs to; `None` in a shared flow or
    /// when the policy is built on its own.
    pub proxy: Option<String>,
    /// Every policy of the same bundle by name (the policy itself
    /// included); `None` when the policy is built on its own.
    pub policies: Option<Arc<BTreeMap<String, PolicyDef>>>,
}

impl DeployContext {
    /// The context of the policies of the API proxy `proxy`.
    pub fn proxy(
        organization: &str,
        environment: &str,
        proxy: &str,
        policies: Arc<BTreeMap<String, PolicyDef>>,
    ) -> Self {
        DeployContext {
            organization: organization.to_string(),
            environment: environment.to_string(),
            proxy: Some(proxy.to_string()),
            policies: Some(policies),
        }
    }

    /// The context of the policies of a shared flow.
    pub fn shared_flow(
        organization: &str,
        environment: &str,
        policies: Arc<BTreeMap<String, PolicyDef>>,
    ) -> Self {
        DeployContext {
            organization: organization.to_string(),
            environment: environment.to_string(),
            proxy: None,
            policies: Some(policies),
        }
    }

    /// The bundle's policies of the kind `kind`, when the bundle is known.
    pub fn policies_of_kind<'a>(
        &'a self,
        kind: &'a str,
    ) -> Option<impl Iterator<Item = &'a PolicyDef> + 'a> {
        let policies = self.policies.as_deref()?;
        Some(policies.values().filter(move |p| p.kind == kind))
    }
}
