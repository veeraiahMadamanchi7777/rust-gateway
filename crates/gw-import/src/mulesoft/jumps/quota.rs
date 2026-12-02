//! What MuleSoft's rate limits share: a window in milliseconds as an
//! Apigee interval and time unit, the `keySelector` as the counter's
//! identifier, and the `x-ratelimit-*` headers `exposeHeaders` adds.

use super::super::expr;
use crate::prelude::*;

const UNITS: &[(i64, &str)] = &[
    (86_400_000, "day"),
    (3_600_000, "hour"),
    (60_000, "minute"),
    (1000, "second"),
];

/// `timePeriodInMilliseconds` as `(interval, unit)`, in the largest
/// unit it is a whole number of.
pub fn window(millis: i64) -> Result<(i64, &'static str), Skip> {
    let unit = UNITS
        .iter()
        .find(|(size, _)| millis > 0 && millis % size == 0);
    let reason = format!("a window of {millis} ms is not a whole number of seconds");
    unit.map(|(size, name)| (millis / size, *name))
        .ok_or(Skip::because(reason))
}

/// The flow variable `keySelector` reads, if it has one.
pub fn identifier(cfg: &mut Fields) -> Result<Option<String>, Skip> {
    let Some(selector) = cfg.string("keySelector") else {
        return Ok(None);
    };
    let reason =
        format!("the keySelector `{selector}` is not translated; set an Identifier by hand");
    expr::variable(&selector)
        .map(Some)
        .ok_or(Skip::because(reason))
}

/// The response headers MuleSoft adds with `exposeHeaders`, from the
/// quota `name`'s variables.
pub fn expose(out: &mut Out, name: &str) {
    out.approximated(
        "`x-ratelimit-reset` is not sent: Apigee gives the reset time, not the time left",
    );
    out.policy(Stage::Response, "AssignMessage", |p| {
        let headers = [
            ("x-ratelimit-limit", "allowed.count"),
            ("x-ratelimit-remaining", "available.count"),
        ];
        for (header, variable) in headers {
            let value = format!("{{ratelimit.{name}.{variable}}}");
            p.path("Set/Headers/Header")
                .attr("name", header)
                .text(value);
        }
        p.child("IgnoreUnresolvedVariables").text("true");
    });
}
