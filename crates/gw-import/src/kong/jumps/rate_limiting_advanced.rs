//! Kong `rate-limiting-advanced` (fields and defaults:
//! app/_schemas/gateway/plugins/3.14/RateLimitingAdvanced.json in
//! Kong/developer.konghq.com): each `limit` per `window_size` seconds
//! becomes a Quota, by the `identifier` as `rate-limiting`'s `limit_by`;
//! a `fixed` window is Apigee's aligned window, a `sliding` one (the
//! default) a `rollingwindow`; a shared counter (`cluster`, `redis`) is
//! `Distributed`, synchronous unless `sync_rate` sets an interval.

use super::rate_limiting::identifier;
use crate::prelude::*;

/// `window_size` seconds as an Apigee interval and time unit.
fn window(seconds: i64) -> (i64, &'static str) {
    let units = [(86_400, "day"), (3600, "hour"), (60, "minute")];
    let found = units.iter().find(|(size, _)| seconds % size == 0);
    found.map_or((seconds, "second"), |(size, unit)| (seconds / size, *unit))
}

fn limits(cfg: &mut Fields) -> Result<Vec<(i64, i64)>, Skip> {
    let read = |cfg: &mut Fields, name: &str| -> Result<Vec<i64>, Skip> {
        let values = cfg.value(name).unwrap_or_default();
        let items = values.as_array().cloned().unwrap_or_default();
        let numbers = items.iter().map(|v| v.as_f64().filter(|n| n.fract() == 0.0 && *n > 0.0));
        let numbers: Option<Vec<i64>> = numbers.map(|n| n.map(|n| n as i64)).collect();
        numbers.ok_or(Skip::because(format!("`{name}` holds a value that is not a whole number")))
    };
    let limit = read(cfg, "limit")?;
    let size = read(cfg, "window_size")?;
    if limit.is_empty() || limit.len() != size.len() {
        return Err(Skip::because("`limit` and `window_size` do not pair up"));
    }
    Ok(limit.into_iter().zip(size).collect())
}

/// Whether the counter is shared, and its synchronization interval.
fn sharing(cfg: &mut Fields, out: &mut Out) -> (bool, Option<i64>) {
    let strategy = cfg.string("strategy").unwrap_or("local".into());
    let sync = cfg.value("sync_rate").and_then(|v| v.as_f64());
    if strategy == "redis" {
        out.approximated("the counters are in the gateway's own store; Kong's Redis settings are not used");
    }
    match (strategy.as_str(), sync) {
        ("local", _) => (false, None),
        (_, Some(rate)) if rate < 0.0 => (false, None),
        (_, Some(rate)) if rate > 0.0 => {
            if rate < 10.0 {
                out.approximated("the counters are synchronized every 10 seconds at most often, where Kong's sync_rate is shorter");
            }
            (true, Some(rate.ceil() as i64))
        }
        _ => (true, None),
    }
}

fn notes(cfg: &mut Fields, out: &mut Out, sliding: bool) -> Result<(), Skip> {
    if sliding {
        out.approximated("Kong's sliding window weighs the previous window's count; the rolling window counts the calls of the last interval exactly");
    }
    if !cfg.bool("hide_client_headers").unwrap_or(false) {
        out.approximated("Kong's X-RateLimit-* and RateLimit-* response headers are not sent");
    }
    if cfg.object("throttling").is_some_and(|mut t| t.bool("enabled") == Some(true)) {
        out.approximated("calls over the limit are refused at once (429); Kong holds and retries them (throttling)");
    }
    if cfg.bool("enforce_consumer_groups") == Some(true) {
        return Err(Skip::because("limits that consumer groups override are not translated"));
    }
    if cfg.strings("compound_identifier").is_some_and(|c| !c.is_empty()) {
        return Err(Skip::because("`compound_identifier` is not translated"));
    }
    Ok(())
}

pub fn jump(cfg: &mut Fields, out: &mut Out) -> Result<(), Skip> {
    cfg.defaults(&[("error_code", "429"), ("error_message", "API rate limit exceeded")]);
    cfg.defaults(&[("retry_after_jitter_max", "0"), ("disable_penalty", "false")]);
    cfg.defaults(&[("consumer_groups", "null"), ("path", "null"), ("missing_identifier_behavior", "ip")]);
    let shm = ["dictionary_name", "lock_dictionary_name", "namespace", "redis", "partials"];
    cfg.covered(&shm);
    let id = identifier(cfg, out, "identifier")?;
    let pairs = limits(cfg)?;
    let sliding = cfg.string("window_type").as_deref() != Some("fixed");
    let (shared, sync) = sharing(cfg, out);
    notes(cfg, out, sliding)?;
    for (count, seconds) in pairs {
        let (interval, unit) = window(seconds);
        out.policy(Stage::Traffic, "Quota", |p| {
            if sliding {
                p.attr("type", "rollingwindow");
            }
            p.child("Allow").attr("count", count.to_string());
            p.child("Interval").text(interval.to_string());
            p.child("TimeUnit").text(unit);
            p.child("Identifier").attr("ref", &id);
            p.child("Distributed").text(shared.to_string());
            p.child("Synchronous").text((shared && sync.is_none()).to_string());
            if let Some(seconds) = sync {
                p.path("AsynchronousConfiguration/SyncIntervalInSeconds").text(seconds.to_string());
            }
        });
    }
    Ok(())
}
