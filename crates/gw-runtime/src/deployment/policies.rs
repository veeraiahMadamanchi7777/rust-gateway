//! Builds each policy of a bundle exactly once and hands out steps.

use super::compiled::{CompiledFlow, CompiledStep};
use crate::error::DeployError;
use gw_bundle::{Flow, Step};
use gw_core::{DeployContext, Policy, PolicyRegistry};
use std::collections::BTreeMap;
use std::sync::Arc;

struct Built {
    policy: Arc<dyn Policy>,
    enabled: bool,
    continue_on_error: bool,
}

pub struct PolicySet {
    bundle: String,
    built: BTreeMap<String, Built>,
}

impl PolicySet {
    /// A policy that fails to build fails the whole deployment.
    pub fn build(
        bundle: &str,
        context: &DeployContext,
        registry: &PolicyRegistry,
    ) -> Result<PolicySet, DeployError> {
        let mut built = BTreeMap::new();
        let defs = context.policies.as_deref().into_iter().flatten();
        for (name, def) in defs {
            let policy = registry
                .build_in(def, context)
                .map_err(|source| DeployError::Policy {
                    bundle: bundle.to_string(),
                    source,
                })?;
            let entry = Built {
                policy,
                enabled: def.enabled,
                continue_on_error: def.continue_on_error,
            };
            built.insert(name.clone(), entry);
        }
        Ok(PolicySet {
            bundle: bundle.to_string(),
            built,
        })
    }

    /// Every policy built, for [`super::Deployment::announce`].
    pub fn policies(&self) -> impl Iterator<Item = Arc<dyn Policy>> + '_ {
        self.built.values().map(|b| b.policy.clone())
    }

    pub fn step(&self, step: &Step) -> Result<CompiledStep, DeployError> {
        let built = self
            .built
            .get(&step.name)
            .ok_or_else(|| DeployError::UnknownPolicy {
                bundle: self.bundle.clone(),
                policy: step.name.clone(),
            })?;
        Ok(CompiledStep {
            name: step.name.clone(),
            condition: step.condition.clone(),
            policy: built.policy.clone(),
            enabled: built.enabled,
            continue_on_error: built.continue_on_error,
        })
    }

    pub fn steps(&self, steps: &[Step]) -> Result<Vec<CompiledStep>, DeployError> {
        steps.iter().map(|s| self.step(s)).collect()
    }

    pub fn flow(&self, flow: &Flow, default_name: &str) -> Result<CompiledFlow, DeployError> {
        let name = if flow.name.is_empty() {
            default_name
        } else {
            &flow.name
        };
        Ok(CompiledFlow {
            name: name.to_string(),
            condition: flow.condition.clone(),
            request: self.steps(&flow.request)?,
            response: self.steps(&flow.response)?,
        })
    }
}
