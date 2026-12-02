//! Quota: limits how many requests (or how much message weight) a client
//! may send in a time interval. Types: calendar, rollingwindow, flexi, or
//! none (aligned to the start of the time unit).

mod allow;
mod config;
mod counting;
mod distribution;
pub mod limits;
pub mod sync;
mod time_unit;
mod totals;

use super::faults::{self, FAMILY};
use super::inputs;
use super::node::{Node, QuotaInfo};
use async_trait::async_trait;
use config::{Mode, QuotaConfig, QuotaType};
use gw_core::{ConfigError, Fault, MessageContext, Policy, PolicyDef};
use gw_kit::{RateWindow, WindowCount, WindowKind};
use limits::Limits;
use std::sync::{Arc, OnceLock};
use std::time::{SystemTime, UNIX_EPOCH};

/// The identifier of a quota without `<Identifier>`.
pub const DEFAULT_IDENTIFIER: &str = "_default";

/// The counter key of a quota, also built by ResetQuota to find it.
pub fn counter_key(scope: &str, counter: &str, class: &str, identifier: &str) -> String {
    format!("quota|{scope}|{counter}|{class}|{identifier}")
}

/// The counter scope and name for a request: the proxy's own, unless the
/// API product asks for one counter across all its proxies
/// (`quotaCounterScope` `PRODUCT`), which no policy name splits either.
pub fn scope_and_counter<'a>(proxy: &str, product: &str, counter: &'a str) -> (String, &'a str) {
    if product.ends_with(crate::security::PRODUCT_WIDE) {
        let environment = proxy.rsplit_once('|').map_or(proxy, |(env, _)| env);
        return (format!("{environment}|*|{product}"), "product");
    }
    (format!("{proxy}|{product}"), counter)
}

struct Quota(QuotaConfig, OnceLock<()>);

pub fn factory(def: &PolicyDef) -> Result<Arc<dyn Policy>, ConfigError> {
    Ok(Arc::new(Quota(config::read(def)?, OnceLock::new())))
}

/// What ResetQuota needs to find the counter of the Quota policy `def`.
pub fn info(def: &PolicyDef) -> Option<QuotaInfo> {
    config::read(def).ok().map(|config| QuotaInfo {
        counter: config.counter,
        product_step: config.product_step,
    })
}

impl Quota {
    fn window(&self, limits: &Limits, now: SystemTime) -> RateWindow {
        let length = limits.unit.length(limits.interval);
        match self.0.kind {
            QuotaType::Aligned => limits.unit.aligned_window(limits.interval, now),
            QuotaType::Calendar(start) => RateWindow::new(WindowKind::Calendar { start }, length),
            QuotaType::Rolling => RateWindow::new(WindowKind::Rolling, length),
            QuotaType::Flexi => RateWindow::new(WindowKind::Flexi, length),
        }
    }

    fn identifier(&self, ctx: &MessageContext) -> String {
        let value = self
            .0
            .identifier
            .as_deref()
            .map(|i| inputs::variable(ctx, i));
        value
            .filter(|v| !v.is_empty())
            .unwrap_or_else(|| DEFAULT_IDENTIFIER.to_string())
    }

    fn set_variables(&self, ctx: &mut MessageContext, limits: &Limits, count: &WindowCount) {
        let allowed = limits.allowed.count.unwrap_or(0);
        let exceeded = self.exceeded(limits, count) as i64;
        // A rejected request is not counted: report what is.
        let used = match (exceeded, self.0.mode) {
            (1, Mode::CountAndEnforce) => count.used.min(allowed),
            _ => count.used,
        };
        let expiry = count
            .expires_at
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default();
        let numbers = [
            ("allowed.count", allowed as i64),
            ("used.count", used as i64),
            ("available.count", allowed.saturating_sub(used) as i64),
            ("exceed.count", exceeded),
            ("total.exceed.count", exceeded),
        ];
        let prefix = format!("{FAMILY}.{}", self.0.name);
        for (name, value) in numbers {
            ctx.set(&format!("{prefix}.{name}"), value);
            if limits.allowed.class.is_some() {
                ctx.set(&format!("{prefix}.class.{name}"), value);
            }
        }
        ctx.set(&format!("{prefix}.expiry.time"), expiry.as_millis() as i64);
        if let Some(class) = &limits.allowed.class {
            ctx.set(&format!("{prefix}.class"), class.as_str());
        }
    }

    fn register(&self, services: &gw_core::Services, proxy: &str) {
        let info = QuotaInfo {
            counter: self.0.counter.clone(),
            product_step: self.0.product_step.clone(),
        };
        Node::of(services).register(proxy, &self.0.name, info);
    }

    /// `class.total.exceed.count` of a quota with classes, counting this
    /// request when it is rejected.
    async fn class_total(
        &self,
        ctx: &mut MessageContext,
        services: &Arc<gw_core::Services>,
        limits: &Limits,
        key: &str,
        exceeded: bool,
    ) {
        if limits.allowed.class.is_none() {
            return;
        }
        let total = totals::class_total(self.0.distribution, services, key, exceeded).await;
        let name = format!("{FAMILY}.{}.class.total.exceed.count", self.0.name);
        ctx.set(&name, total.unwrap_or(exceeded as u64) as i64);
    }

    fn exceeded(&self, limits: &Limits, count: &WindowCount) -> bool {
        match (limits.allowed.count, self.0.mode) {
            (None, _) => true,
            (Some(allowed), Mode::EnforceOnly) => count.used >= allowed,
            (Some(allowed), _) => count.used > allowed,
        }
    }
}

#[async_trait]
impl Policy for Quota {
    async fn execute(&self, ctx: &mut MessageContext) -> Result<(), Fault> {
        let config = &self.0;
        let services = ctx.services()?;
        let limits = limits::resolve(config, ctx)?;
        let weight = inputs::message_weight(ctx, &config.weight, &config.name)?;
        let identifier = self.identifier(ctx);
        let name = format!("{FAMILY}.{}.identifier", config.name);
        ctx.set(&name, identifier.as_str());
        let proxy = inputs::proxy_scope(ctx);
        self.1.get_or_init(|| self.register(&services, &proxy));
        let (scope, counter) = scope_and_counter(&proxy, &limits.counter_scope, &config.counter);
        let class = limits.allowed.class.as_deref().unwrap_or_default();
        let now = services.clock.now();
        let key = counter_key(&scope, counter, class, &identifier);
        let request = counting::Request {
            key: &key,
            window: self.window(&limits, now),
            now,
            weight: match config.mode {
                Mode::EnforceOnly => 0,
                _ => weight,
            },
            limit: limits
                .allowed
                .count
                .filter(|_| config.mode != Mode::CountOnly),
        };
        let counted = counting::count(config.distribution, &services, &request).await;
        // Fail open when the counter store is unavailable.
        let Ok(count) = counted else {
            ctx.set(&format!("{FAMILY}.{}.failed", config.name), true);
            return Ok(());
        };
        self.set_variables(ctx, &limits, &count);
        let exceeded = self.exceeded(&limits, &count);
        self.class_total(ctx, &services, &limits, &key, exceeded)
            .await;
        if exceeded && config.mode != Mode::CountOnly {
            let fault = faults::QUOTA_VIOLATION;
            return Err(fault.fail(ctx, FAMILY, &config.name, &[&identifier]));
        }
        Ok(())
    }
}
