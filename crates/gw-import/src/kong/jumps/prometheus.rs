//! Kong `prometheus` and `datadog`: metrics about the proxied calls. No
//! policy does that here: the gateway keeps its own metrics, on the
//! management listener's `/metrics` page in Prometheus's format, which a
//! Prometheus server or a Datadog agent (OpenMetrics) can scrape. Which
//! metrics Kong collects is a setting of the plugin, read as a whole.

use crate::prelude::*;

pub fn jump(cfg: &mut Fields, out: &mut Out) -> Result<(), Skip> {
    let every: Vec<String> = cfg.unread();
    let names: Vec<&str> = every.iter().map(String::as_str).collect();
    cfg.covered(&names);
    out.approximated(
        "replaced by the gateway's own metrics: `/metrics` on the management listener, in \
         Prometheus's format (scrape it with Prometheus, or a Datadog agent's OpenMetrics check); \
         Kong's metric names and labels are not those, and nothing is pushed to an agent",
    );
    Ok(())
}
