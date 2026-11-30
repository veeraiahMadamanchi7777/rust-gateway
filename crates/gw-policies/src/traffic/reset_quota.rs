//! ResetQuota: gives back part of what a Quota policy has counted for one
//! identifier (and class), so that client can send more requests.

use super::faults;
use super::inputs;
use super::quota::{counter_key, DEFAULT_IDENTIFIER};
use async_trait::async_trait;
use gw_core::{ConfigError, Fault, MessageContext, Policy, PolicyDef, Variables};
use gw_kit::{ElementReader, RateWindow, RefOrValue};
use std::sync::Arc;

const FAMILY: &str = "resetquota";

struct ResetQuota {
    name: String,
    quota: RefOrValue<String>,
    identifier: RefOrValue<String>,
    class: Option<String>,
    allow: RefOrValue<u64>,
}

pub fn factory(def: &PolicyDef) -> Result<Arc<dyn Policy>, ConfigError> {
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
    }))
}

#[async_trait]
impl Policy for ResetQuota {
    async fn execute(&self, ctx: &mut MessageContext) -> Result<(), Fault> {
        let services = ctx.services()?;
        let reference = |r: Option<&str>| r.unwrap_or_default().to_string();
        let Some(quota) = self.quota.resolve(ctx).filter(|q| !q.is_empty()) else {
            let name = reference(self.quota.reference());
            return Err(faults::FAILED_TO_RESOLVE_RL_POLICY.fail(
                ctx,
                FAMILY,
                &self.name,
                &[&name],
            ));
        };
        let Some(amount) = self.allow.resolve(ctx) else {
            let name = reference(self.allow.reference());
            let fault = faults::FAILED_TO_RESOLVE_ALLOW_COUNT;
            return Err(fault.fail(ctx, FAMILY, &self.name, &[&name]));
        };
        let identifier = self.identifier.resolve(ctx).filter(|i| !i.is_empty());
        let identifier = identifier.unwrap_or_else(|| DEFAULT_IDENTIFIER.to_string());
        let class = self.class.as_deref().and_then(|c| ctx.get(c));
        let class = class.map(|v| v.to_string()).unwrap_or_default();
        let scope = format!("{}|", inputs::proxy_scope(ctx));
        let key = counter_key(&scope, &quota, &class, &identifier);
        let now = services.clock.now();
        RateWindow::restore(&*services.counters, &key, now, Some(amount))
            .await
            .map_err(|e| faults::INVALID_RL_POLICY.fail(ctx, FAMILY, &self.name, &[&e.to_string()]))
    }
}
