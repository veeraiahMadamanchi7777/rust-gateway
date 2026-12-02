//! SpikeArrest: protects against traffic spikes, either by smoothing the
//! rate into one request per interval on each gateway instance or, with
//! `UseEffectiveCount`, by a sliding window that allows bursts up to the
//! rate and whose count the instances share ("distributed in a region").

use super::faults::{self, FAMILY};
use super::inputs;
use super::node::Node;
use async_trait::async_trait;
use gw_core::ports::CounterStore;
use gw_core::{ConfigError, Fault, MessageContext, Policy, PolicyDef};
use gw_kit::{ElementReader, RateWindow, RefOrValue, WindowKind};
use std::str::FromStr;
use std::sync::Arc;
use std::time::Duration;

/// The shortest interval a rate is smoothed into.
const SHORTEST_INTERVAL: Duration = Duration::from_millis(1);

/// A rate such as `30pm` or `5ps`.
#[derive(Debug, Clone, PartialEq)]
struct Rate {
    count: u64,
    period: Duration,
    text: String,
}

impl FromStr for Rate {
    type Err = ();

    fn from_str(text: &str) -> Result<Self, ()> {
        let (number, period) = match text.len().checked_sub(2).map(|at| text.split_at(at)) {
            Some((number, "ps")) => (number, Duration::from_secs(1)),
            Some((number, "pm")) => (number, Duration::from_secs(60)),
            _ => return Err(()),
        };
        match number.parse() {
            Ok(count) if count > 0 => Ok(Rate {
                count,
                period,
                text: text.to_string(),
            }),
            _ => Err(()),
        }
    }
}

struct SpikeArrest {
    name: String,
    rate: RefOrValue<Rate>,
    identifier: Option<String>,
    weight: Option<RefOrValue<u64>>,
    effective_count: bool,
}

pub fn factory(def: &PolicyDef) -> Result<Arc<dyn Policy>, ConfigError> {
    let reader = ElementReader::new(&def.name, &def.config);
    let invalid_rate = |_| {
        let problem = "InvalidAllowedRate: must be a whole number followed by ps or pm";
        reader.error("Rate", problem)
    };
    let rate = RefOrValue::read(&reader, "Rate")
        .map_err(invalid_rate)?
        .ok_or_else(|| reader.error("Rate", "is required"))?;
    let identifier = reader.child("Identifier").and_then(|i| i.attr("ref"));
    Ok(Arc::new(SpikeArrest {
        name: def.name.clone(),
        rate,
        identifier: identifier.map(str::to_string),
        weight: RefOrValue::read(&reader, "MessageWeight")?,
        effective_count: reader.bool("UseEffectiveCount", false)?,
    }))
}

impl SpikeArrest {
    fn rate(&self, ctx: &mut MessageContext) -> Result<Rate, Fault> {
        match self.rate.resolve_strict(ctx) {
            Ok(Some(rate)) => Ok(rate),
            _ => {
                let reference = self.rate.reference().unwrap_or_default().to_string();
                let args = [reference.as_str(), self.name.as_str()];
                Err(faults::FAILED_TO_RESOLVE_RATE.fail(ctx, FAMILY, &self.name, &args))
            }
        }
    }

    fn key(&self, ctx: &MessageContext) -> String {
        let client = self.identifier.as_deref().map(|i| inputs::variable(ctx, i));
        let scope = inputs::proxy_scope(ctx);
        format!(
            "spikearrest|{scope}|{}|{}",
            self.name,
            client.unwrap_or_default()
        )
    }

    /// The window to count in, how much may be counted in it, and what
    /// this request adds. Smoothing never uses an interval shorter than a
    /// millisecond: a faster rate is whole requests per millisecond.
    fn window(&self, rate: &Rate, weight: u64) -> (RateWindow, u64, u64) {
        if self.effective_count {
            let window = RateWindow::new(WindowKind::Rolling, rate.period);
            return (window, rate.count, weight);
        }
        let weight = weight.max(1);
        let share = weight as f64 / rate.count as f64;
        let interval = rate.period.mul_f64(share).max(SHORTEST_INTERVAL);
        let per_interval = rate.count as u128 * interval.as_nanos()
            / (rate.period.as_nanos() * weight as u128).max(1);
        let allowed = per_interval.clamp(1, u64::MAX as u128) as u64;
        (RateWindow::new(WindowKind::Flexi, interval), allowed, 1)
    }

    fn set_variables(&self, ctx: &mut MessageContext, used: u64, limit: u64) {
        let exceeded = used > limit;
        let available = limit.saturating_sub(used) as i64;
        let prefix = format!("{FAMILY}.{}", self.name);
        ctx.set(&format!("{prefix}.available.count"), available);
        ctx.set(&format!("{prefix}.exceed.count"), exceeded as i64);
    }
}

#[async_trait]
impl Policy for SpikeArrest {
    async fn execute(&self, ctx: &mut MessageContext) -> Result<(), Fault> {
        let services = ctx.services()?;
        let rate = self.rate(ctx)?;
        let weight = inputs::message_weight(ctx, &self.weight, &self.name)?;
        let (window, limit, add) = self.window(&rate, weight);
        let (key, now) = (self.key(ctx), services.clock.now());
        let node = Node::of(&services);
        let counters: &dyn CounterStore = match self.effective_count {
            true => &*services.counters,
            false => &*node.local,
        };
        let counted = window
            .add_within(counters, &key, now, add, Some(limit))
            .await;
        // Fail open, as Apigee does, when the counter store is unavailable.
        let Ok(count) = counted else {
            ctx.set(&format!("{FAMILY}.{}.failed", self.name), true);
            return Ok(());
        };
        self.set_variables(ctx, count.used, limit);
        if count.used > limit {
            let fault = faults::SPIKE_ARREST_VIOLATION;
            return Err(fault.fail(ctx, FAMILY, &self.name, &[&rate.text]));
        }
        Ok(())
    }
}
