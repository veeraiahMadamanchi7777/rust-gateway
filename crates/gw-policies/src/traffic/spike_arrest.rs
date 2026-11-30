//! SpikeArrest: protects against traffic spikes, either by smoothing the
//! rate into one request per interval or, with `UseEffectiveCount`, by a
//! sliding window that allows bursts up to the rate.

use super::faults::{self, FAMILY};
use async_trait::async_trait;
use gw_core::{ConfigError, Fault, MessageContext, Policy, PolicyDef, Variables};
use gw_kit::{ElementReader, RateWindow, RefOrValue, WindowKind};
use std::str::FromStr;
use std::sync::Arc;
use std::time::Duration;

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

    fn weight(&self, ctx: &mut MessageContext) -> Result<u64, Fault> {
        let resolved = self.weight.as_ref().map(|w| w.resolve_strict(ctx));
        match resolved {
            None | Some(Ok(None)) => Ok(1),
            Some(Ok(Some(weight))) => Ok(weight),
            Some(Err(text)) => {
                Err(faults::INVALID_MESSAGE_WEIGHT.fail(ctx, FAMILY, &self.name, &[&text]))
            }
        }
    }

    fn key(&self, ctx: &MessageContext) -> String {
        let var = |name: &str| ctx.get(name).map(|v| v.to_string()).unwrap_or_default();
        let client = self.identifier.as_deref().map(var).unwrap_or_default();
        let (org, env) = (var("organization.name"), var("environment.name"));
        let proxy = var("apiproxy.name");
        format!("spikearrest|{org}|{env}|{proxy}|{}|{client}", self.name)
    }

    /// The window to count in, and how much may be counted in it.
    fn window(&self, rate: &Rate, weight: u64) -> (RateWindow, u64, u64) {
        if self.effective_count {
            let window = RateWindow::new(WindowKind::Rolling, rate.period);
            return (window, rate.count, weight);
        }
        let interval = rate
            .period
            .mul_f64(weight.max(1) as f64 / rate.count as f64);
        (RateWindow::new(WindowKind::Flexi, interval), 1, 1)
    }
}

#[async_trait]
impl Policy for SpikeArrest {
    async fn execute(&self, ctx: &mut MessageContext) -> Result<(), Fault> {
        let services = ctx.services()?;
        let rate = self.rate(ctx)?;
        let weight = self.weight(ctx)?;
        let (window, limit, add) = self.window(&rate, weight);
        let counted = window
            .add(
                &*services.counters,
                &self.key(ctx),
                services.clock.now(),
                add,
            )
            .await;
        // Fail open, as Apigee does, when the counter store is unavailable.
        let Ok(count) = counted else {
            ctx.set(&format!("{FAMILY}.{}.failed", self.name), true);
            return Ok(());
        };
        let exceeded = count.used > limit;
        let available = limit.saturating_sub(count.used) as i64;
        ctx.set(
            &format!("{FAMILY}.{}.available.count", self.name),
            available,
        );
        ctx.set(
            &format!("{FAMILY}.{}.exceed.count", self.name),
            exceeded as i64,
        );
        if exceeded {
            return Err(faults::SPIKE_ARREST_VIOLATION.raise(&self.name, &[&rate.text]));
        }
        Ok(())
    }
}
