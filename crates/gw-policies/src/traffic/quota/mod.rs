//! Quota: limits how many requests (or how much message weight) a client
//! may send in a time interval. Types: calendar, rollingwindow, flexi, or
//! none (aligned to the start of the time unit).

mod allow;
mod config;
mod limits;
mod time_unit;

use super::faults::{self, FAMILY};
use super::inputs;
use async_trait::async_trait;
use config::{Mode, QuotaConfig, QuotaType};
use gw_core::{ConfigError, Fault, MessageContext, Policy, PolicyDef};
use gw_kit::{RateWindow, WindowCount, WindowKind};
use limits::Limits;
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

/// The identifier of a quota without `<Identifier>`.
pub const DEFAULT_IDENTIFIER: &str = "_default";

/// The counter key of a quota, also built by ResetQuota to find it.
pub fn counter_key(scope: &str, counter: &str, class: &str, identifier: &str) -> String {
    format!("quota|{scope}|{counter}|{class}|{identifier}")
}

struct Quota(QuotaConfig);

pub fn factory(def: &PolicyDef) -> Result<Arc<dyn Policy>, ConfigError> {
    Ok(Arc::new(Quota(config::read(def)?)))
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
        let expiry = count
            .expires_at
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default();
        let numbers = [
            ("allowed.count", allowed as i64),
            ("used.count", count.used as i64),
            ("available.count", allowed.saturating_sub(count.used) as i64),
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
        ctx.set(
            &format!("{FAMILY}.{}.identifier", config.name),
            identifier.as_str(),
        );
        let scope = format!("{}|{}", inputs::proxy_scope(ctx), limits.counter_scope);
        let class = limits.allowed.class.as_deref().unwrap_or_default();
        let key = counter_key(&scope, &config.counter, class, &identifier);
        let (window, now) = (
            self.window(&limits, services.clock.now()),
            services.clock.now(),
        );
        let counted = match (config.mode, weight) {
            (Mode::EnforceOnly, _) | (_, 0) => window.peek(&*services.counters, &key, now).await,
            _ => window.add(&*services.counters, &key, now, weight).await,
        };
        // Fail open when the counter store is unavailable.
        let Ok(count) = counted else {
            ctx.set(&format!("{FAMILY}.{}.failed", config.name), true);
            return Ok(());
        };
        self.set_variables(ctx, &limits, &count);
        if self.exceeded(&limits, &count) && config.mode != Mode::CountOnly {
            return Err(faults::QUOTA_VIOLATION.raise(&config.name, &[&identifier]));
        }
        Ok(())
    }
}
