//! MuleSoft `spike-control` to SpikeArrest: the same number of requests
//! per window, counted over a sliding window (`UseEffectiveCount`) so a
//! burst up to the rate passes, as in MuleSoft. MuleSoft holds a request
//! over the rate and retries it; SpikeArrest refuses it at once.

use crate::prelude::*;

/// `maximumRequests` per `millis` as an Apigee rate (`2ps`, `30pm`).
fn rate(count: i64, millis: i64) -> Result<String, Skip> {
    let per = |unit: i64| (millis > 0 && (count * unit) % millis == 0).then(|| count * unit / millis);
    if let Some(n) = per(1000).filter(|n| *n > 0) {
        return Ok(format!("{n}ps"));
    }
    match per(60_000).filter(|n| *n > 0) {
        Some(n) => Ok(format!("{n}pm")),
        None => Err(Skip::because(format!(
            "{count} requests per {millis} ms is not a whole number per second or per minute"
        ))),
    }
}

pub fn jump(cfg: &mut Fields, out: &mut Out) -> Result<(), Skip> {
    cfg.defaults(&[("exposeHeaders", "false")]);
    let count = cfg.int("maximumRequests");
    let count = count.ok_or(Skip::because("it has no `maximumRequests`"))?;
    let millis = cfg.int("timePeriodInMilliseconds").unwrap_or(1000);
    let rate = rate(count, millis)?;
    cfg.covered(&["delayTimeInMillis", "delayAttempts", "queuingLimit"]);
    out.approximated(
        "MuleSoft delays and retries a request over the rate (`delayTimeInMillis`, \
         `delayAttempts`, `queuingLimit`); SpikeArrest refuses it at once with 429",
    );
    out.policy(Stage::Traffic, "SpikeArrest", |p| {
        p.child("Rate").text(rate);
        p.child("UseEffectiveCount").text("true");
    });
    Ok(())
}
