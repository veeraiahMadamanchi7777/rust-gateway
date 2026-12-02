//! MuleSoft `rate-limiting` to Quota: one Quota per entry of
//! `rateLimits`, each counting from the first request of its window
//! (`flexi`), as MuleSoft's window does; `keySelector` is the counter's
//! identifier, `clusterizable` makes it distributed.

use super::{nested, quota};
use crate::prelude::*;

/// MuleSoft's distributed counter: what it does that the Quota does not.
fn distributed_notes(cfg: &mut Fields, distributed: bool, out: &mut Out) {
    cfg.defaults(&[("blockOnUnknownQuota", "true")]);
    if distributed && cfg.bool("blockOnUnknownQuota") == Some(false) {
        out.approximated(
            "`blockOnUnknownQuota` false: MuleSoft stops limiting when its shared storage cannot \
             be read; the Quota keeps counting",
        );
    }
}

/// With `clusterizable`, MuleSoft resizes a window under ten seconds.
fn resized(count: i64, millis: i64, distributed: bool, out: &mut Out) {
    if distributed && millis > 0 && millis < 10_000 && 10_000 % millis == 0 {
        let scaled = count * (10_000 / millis);
        out.approximated(format!(
            "distributed, MuleSoft resizes {count} per {millis} ms to {scaled} per 10 seconds; \
             the Quota counts {count} per {millis} ms"
        ));
    } else if distributed && millis > 0 && millis < 10_000 {
        out.approximated(format!(
            "distributed, MuleSoft resizes the {millis} ms window to 10 seconds; the Quota keeps {millis} ms"
        ));
    }
}

pub fn jump(cfg: &mut Fields, out: &mut Out) -> Result<(), Skip> {
    let identifier = quota::identifier(cfg)?;
    let expose = cfg.bool("exposeHeaders").unwrap_or(false);
    let distributed = cfg.bool("clusterizable").unwrap_or(true);
    distributed_notes(cfg, distributed, out);
    let limits = nested::objects(cfg, "rateLimits")?;
    if limits.is_empty() {
        return Err(Skip::because("`rateLimits` lists no limit"));
    }
    for mut limit in limits {
        let count = limit.int("maximumRequests");
        let count = count.ok_or(Skip::because("a rate limit has no `maximumRequests`"))?;
        let window = limit.int("timePeriodInMilliseconds").unwrap_or_default();
        let (interval, unit) = quota::window(window)?;
        resized(count, window, distributed, out);
        let shared = distributed && unit != "second";
        if distributed && !shared {
            out.approximated(format!(
                "the {window} ms window is counted on each gateway node: a distributed Quota counts minutes or longer"
            ));
        }
        nested::done(out, "rateLimits", &limit)?;
        let name = out.policy(Stage::Traffic, "Quota", |p| {
            p.attr("type", "flexi");
            p.child("Allow").attr("count", count.to_string());
            p.child("Interval").text(interval.to_string());
            p.child("TimeUnit").text(unit);
            if let Some(identifier) = &identifier {
                p.child("Identifier").attr("ref", identifier);
            }
            p.child("Distributed").text(shared.to_string());
        })
        .name()
        .to_string();
        if expose {
            quota::expose(out, &name);
        }
    }
    Ok(())
}
