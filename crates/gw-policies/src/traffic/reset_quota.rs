//! ResetQuota: gives back part of what a Quota policy has counted for one
//! identifier (and class), so that client can send more requests.

use super::faults;
use super::inputs;
use super::node::{Node, QuotaInfo};
use super::quota::{self, counter_key, limits, DEFAULT_IDENTIFIER};
use async_trait::async_trait;
use gw_core::ports::StoreResult;
use gw_core::Services;
use gw_core::{ConfigError, DeployContext, Fault, MessageContext, Policy, PolicyDef, Variables};
use gw_kit::{ElementReader, RateWindow, RefOrValue};
use std::collections::HashMap;
use std::sync::Arc;

const FAMILY: &str = "resetquota";

struct ResetQuota {
    name: String,
    quota: RefOrValue<String>,
    identifier: RefOrValue<String>,
    class: Option<String>,
    allow: RefOrValue<u64>,
    /// The Quota policies of the API proxy by name; `None` in a shared
    /// flow or outside a deployment, where they are not known.
    quotas: Option<HashMap<String, QuotaInfo>>,
}

/// The Quota policies of the proxy the policy is deployed in.
fn proxy_quotas(context: &DeployContext) -> Option<HashMap<String, QuotaInfo>> {
    context.proxy.as_ref()?;
    let quotas = context.policies_of_kind("Quota")?;
    let info = |def: &PolicyDef| Some((def.name.clone(), quota::info(def)?));
    Some(quotas.filter_map(info).collect())
}

pub fn factory(def: &PolicyDef, context: &DeployContext) -> Result<Arc<dyn Policy>, ConfigError> {
    let reader = ElementReader::new(&def.name, &def.config);
    let quota = reader
        .child("Quota")
        .ok_or_else(|| reader.error("Quota", "is required"))?;
    let identifier = quota
        .child("Identifier")
        .ok_or_else(|| quota.error("Identifier", "is required"))?;
    // <Allow> may sit under <Identifier> or under its <Class>.
    let class = identifier.child("Class");
    let allow_parent = class
        .filter(|c| c.child("Allow").is_some())
        .unwrap_or(identifier);
    let allow = RefOrValue::read(&allow_parent, "Allow")
        .map_err(|_| identifier.error("Allow", "must be a whole number (InvalidCount)"))?
        .ok_or_else(|| identifier.error("Allow", "is required"))?;
    let named =
        |r: &ElementReader| RefOrValue::new(r.attr("ref"), r.attr("name").map(str::to_string));
    Ok(Arc::new(ResetQuota {
        name: def.name.clone(),
        quota: named(&quota),
        identifier: named(&identifier),
        class: class.and_then(|c| c.attr("ref")).map(str::to_string),
        allow,
        quotas: proxy_quotas(context),
    }))
}

impl ResetQuota {
    fn fail(&self, ctx: &mut MessageContext, fault: gw_kit::FaultSpec, about: &str) -> Fault {
        fault.fail(ctx, FAMILY, &self.name, &[about])
    }

    /// The target policy's name and the amount to give back.
    fn inputs(&self, ctx: &mut MessageContext) -> Result<(String, u64), Fault> {
        let reference = |r: Option<&str>| r.unwrap_or_default().to_string();
        let Some(quota) = self.quota.resolve(ctx).filter(|q| !q.is_empty()) else {
            let name = reference(self.quota.reference());
            return Err(self.fail(ctx, faults::FAILED_TO_RESOLVE_RL_POLICY, &name));
        };
        if self
            .quotas
            .as_ref()
            .is_some_and(|q| !q.contains_key(&quota))
        {
            return Err(self.fail(ctx, faults::INVALID_RL_POLICY, &quota));
        }
        let Some(amount) = self.allow.resolve(ctx) else {
            let name = reference(self.allow.reference());
            return Err(self.fail(ctx, faults::FAILED_TO_RESOLVE_ALLOW_COUNT, &name));
        };
        Ok((quota, amount))
    }

    /// The counter key the target policy counts this client under.
    fn key(&self, ctx: &MessageContext, node: &Node, quota: &str) -> String {
        let identifier = self.identifier.resolve(ctx).filter(|i| !i.is_empty());
        let identifier = identifier.unwrap_or_else(|| DEFAULT_IDENTIFIER.to_string());
        let class = self.class.as_deref().and_then(|c| ctx.get(c));
        let class = class.map(|v| v.to_string()).unwrap_or_default();
        let proxy = inputs::proxy_scope(ctx);
        let known = self.quotas.as_ref().and_then(|q| q.get(quota).cloned());
        let target = known
            .or_else(|| node.quota(&proxy, quota))
            .unwrap_or_default();
        let step = target.product_step.as_deref();
        let product = step.map(|step| limits::product_counter_scope(ctx, step));
        let counter = match target.counter.as_str() {
            "" => quota,
            shared => shared,
        };
        let product = product.unwrap_or_default();
        let (scope, counter) = super::quota::scope_and_counter(&proxy, &product, counter);
        counter_key(&scope, counter, &class, &identifier)
    }
}

/// Give `amount` back wherever the quota may have counted: this node's
/// own counters, the central store, and what is waiting to be reported.
async fn restore(services: &Services, node: &Node, key: &str, amount: u64) -> StoreResult<()> {
    let now = services.clock.now();
    RateWindow::restore(&*node.local, key, now, Some(amount)).await?;
    RateWindow::restore(&*services.counters, key, now, Some(amount)).await?;
    if let Some(entry) = node.pending().get_mut(key) {
        let waiting = amount.min(entry.unsynced);
        entry.unsynced -= waiting;
        entry.central = entry.central.saturating_sub(amount - waiting);
    }
    Ok(())
}

#[async_trait]
impl Policy for ResetQuota {
    async fn execute(&self, ctx: &mut MessageContext) -> Result<(), Fault> {
        let services = ctx.services()?;
        let (quota, amount) = self.inputs(ctx)?;
        let node = Node::of(&services);
        let key = self.key(ctx, &node, &quota);
        let restored = restore(&services, &node, &key, amount).await;
        restored.map_err(|e| self.fail(ctx, faults::INVALID_RL_POLICY, &e.to_string()))
    }
}
