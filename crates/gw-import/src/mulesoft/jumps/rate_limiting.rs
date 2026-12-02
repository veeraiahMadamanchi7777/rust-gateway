//! MuleSoft `rate-limiting` to Quota: one Quota per entry of
//! `rateLimits`, each counting from the first request of its window
//! (`flexi`), as MuleSoft's window does; `keySelector` is the counter's
//! identifier, `clusterizable` makes it distributed.

use super::{nested, quota};
use crate::prelude::*;

pub fn jump(cfg: &mut Fields, out: &mut Out) -> Result<(), Skip> {
    let identifier = quota::identifier(cfg)?;
    let expose = cfg.bool("exposeHeaders").unwrap_or(false);
    let distributed = cfg.bool("clusterizable").unwrap_or(true);
    let limits = nested::objects(cfg, "rateLimits")?;
    if limits.is_empty() {
        return Err(Skip::because("`rateLimits` lists no limit"));
    }
    for mut limit in limits {
        let count = limit.int("maximumRequests");
        let count = count.ok_or(Skip::because("a rate limit has no `maximumRequests`"))?;
        let window = limit.int("timePeriodInMilliseconds").unwrap_or_default();
        let (interval, unit) = quota::window(window)?;
        nested::done(out, "rateLimits", &limit)?;
        let name = out.policy(Stage::Traffic, "Quota", |p| {
            p.attr("type", "flexi");
            p.child("Allow").attr("count", count.to_string());
            p.child("Interval").text(interval.to_string());
            p.child("TimeUnit").text(unit);
            if let Some(identifier) = &identifier {
                p.child("Identifier").attr("ref", identifier);
            }
            p.child("Distributed").text(distributed.to_string());
        })
        .name()
        .to_string();
        if expose {
            quota::expose(out, &name);
        }
    }
    Ok(())
}
