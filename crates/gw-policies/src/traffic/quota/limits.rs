//! Works out the limit that applies to one request: from the policy's own
//! settings, or from the API product the request was authorized for.

use super::allow::Allowed;
use super::config::QuotaConfig;
use super::time_unit::TimeUnit;
use crate::traffic::faults::{self, FAMILY};
use gw_core::{Fault, MessageContext, Variables};
use std::str::FromStr;

pub struct Limits {
    pub allowed: Allowed,
    pub interval: u64,
    pub unit: TimeUnit,
    /// Extra counter key part when the API product decides the counter.
    pub counter_scope: String,
}

/// Quota settings the VerifyAPIKey or OAuthV2 step named by `stepName`
/// left in flow variables. Operation settings win over product settings.
struct ProductQuota<'a> {
    ctx: &'a MessageContext,
    prefixes: Vec<String>,
}

impl<'a> ProductQuota<'a> {
    fn new(ctx: &'a MessageContext, step: &str) -> Self {
        let roots = [
            format!("verifyapikey.{step}.apiproduct"),
            "apiproduct".to_string(),
        ];
        let levels = ["operation", "developer"];
        let prefixes = roots
            .iter()
            .flat_map(|root| levels.map(|level| format!("{root}.{level}.quota")))
            .collect();
        ProductQuota { ctx, prefixes }
    }

    fn field<T: FromStr>(&self, name: &str) -> Option<T> {
        self.prefixes
            .iter()
            .filter_map(|prefix| self.ctx.get(&format!("{prefix}.{name}")))
            .find_map(|value| value.to_string().trim().parse().ok())
    }

    fn counter_scope(&self, step: &str) -> String {
        let names = [
            format!("verifyapikey.{step}.apiproduct.quota.counter"),
            "apiproduct.quota.counter".to_string(),
        ];
        let found = names.iter().find_map(|name| self.ctx.get(name));
        found.map(|v| v.to_string()).unwrap_or_default()
    }
}

/// The counter scope the API product behind `step` asks for.
pub fn product_counter_scope(ctx: &MessageContext, step: &str) -> String {
    ProductQuota::new(ctx, step).counter_scope(step)
}

pub fn resolve(config: &QuotaConfig, ctx: &mut MessageContext) -> Result<Limits, Fault> {
    let settings = &config.settings;
    let product = config
        .product_step
        .as_deref()
        .map(|step| (ProductQuota::new(ctx, step), step));
    let from_product = |name: &str| product.as_ref().and_then(|(p, _)| p.field::<u64>(name));
    let plain = |count| Allowed { count, class: None };
    let allowed = from_product("limit")
        .map(|count| plain(Some(count)))
        .or_else(|| settings.allow.as_ref().map(|allow| allow.resolve(ctx)))
        .unwrap_or(plain(None));
    let interval = from_product("interval")
        .or_else(|| settings.interval.as_ref().and_then(|i| i.resolve(ctx)));
    let unit = product
        .as_ref()
        .and_then(|(p, _)| p.field::<TimeUnit>("timeunit"))
        .or_else(|| settings.unit.as_ref().and_then(|u| u.resolve(ctx)));
    let counter_scope = product
        .map(|(p, step)| p.counter_scope(step))
        .unwrap_or_default();
    let missing = |fault: gw_kit::FaultSpec, reference: Option<&str>, ctx: &mut MessageContext| {
        let args = [reference.unwrap_or_default(), config.name.as_str()];
        fault.fail(ctx, FAMILY, &config.name, &args)
    };
    let Some(interval) = interval else {
        let reference = settings.interval.as_ref().and_then(|i| i.reference());
        return Err(missing(faults::FAILED_TO_RESOLVE_INTERVAL, reference, ctx));
    };
    let Some(unit) = unit else {
        let reference = settings.unit.as_ref().and_then(|u| u.reference());
        return Err(missing(faults::FAILED_TO_RESOLVE_TIME_UNIT, reference, ctx));
    };
    Ok(Limits {
        allowed,
        interval,
        unit,
        counter_scope,
    })
}
