//! Kong `rate-limiting`: `second` to SpikeArrest, `minute` to `year` to
//! one Quota each; `limit_by` to the Identifier; a shared counter
//! (`cluster`, `redis`) to `Distributed`.

use crate::prelude::*;

/// Kong's window, and Apigee's interval and time unit for it.
const WINDOWS: [(&str, &str, &str); 5] = [
    ("minute", "1", "minute"),
    ("hour", "1", "hour"),
    ("day", "1", "day"),
    ("month", "1", "month"),
    ("year", "12", "month"),
];

const REDIS: [&str; 13] = [
    "redis", "redis_host", "redis_port", "redis_password", "redis_username", "redis_ssl",
    "redis_ssl_verify", "redis_server_name", "redis_timeout", "redis_database",
    "redis_connect_timeout", "redis_read_timeout", "redis_send_timeout",
];

/// The Quota identifier for Kong's `limit_by` (or `identifier`, read from `field`).
pub(super) fn identifier(cfg: &mut Fields, out: &mut Out, field: &str) -> Result<String, Skip> {
    let by = match cfg.string(field).as_deref().unwrap_or("consumer") {
        "consumer" => "developer.app.name".to_string(),
        "credential" => "client_id".into(),
        "ip" => return Ok("client.ip".into()),
        "service" => return Ok("apiproxy.name".into()),
        "header" => match cfg.string("header_name") {
            Some(header) => {
                out.approximated("calls without the header share one counter, where Kong counts each by the caller's address");
                return Ok(format!("request.header.{header}"));
            }
            None => return Err(Skip::because(format!("{field} header names no header_name"))),
        },
        other => return Err(Skip::because(format!("{field} `{other}` is not translated"))),
    };
    Ok(or_ip(out, &by))
}

/// Kong counts by the caller's address when there is no consumer or
/// credential (handler.lua: `identifier or get_forwarded_ip()`):
/// a variable that holds `by`, or else `client.ip`.
fn or_ip(out: &mut Out, by: &str) -> String {
    const ID: &str = "kong.ratelimit.identifier";
    for (condition, source) in [(format!("{by} != null"), by), (format!("{by} = null"), "client.ip")] {
        out.policy_if(Stage::Traffic, "AssignMessage", condition, |p| {
            let assign = p.child("AssignVariable");
            assign.child("Name").text(ID);
            assign.child("Ref").text(source);
        });
    }
    ID.into()
}

pub fn jump(cfg: &mut Fields, out: &mut Out) -> Result<(), Skip> {
    cfg.defaults(&[("fault_tolerant", "true"), ("sync_rate", "-1"), ("error_code", "429")]);
    cfg.defaults(&[("error_message", "API rate limit exceeded"), ("path", "null")]);
    let id = identifier(cfg, out, "limit_by")?;
    let shared = cfg.string("policy").is_some_and(|p| p != "local");
    cfg.covered(&REDIS);
    cfg.covered(&["partials"]); // a linked partial holds Redis settings
    if cfg.string("policy").as_deref() == Some("redis") {
        out.approximated("the counters are in the gateway's own store; Kong's Redis settings are not used");
    }
    if !cfg.bool("hide_client_headers").unwrap_or(false) {
        out.approximated("Kong's X-RateLimit-* and RateLimit-* response headers are not sent");
    }
    let second = cfg.int("second");
    let windows: Vec<_> = WINDOWS.iter().filter_map(|w| Some((cfg.int(w.0)?, w))).collect();
    if second.is_none() && windows.is_empty() {
        return Err(Skip::because("no limit is set"));
    }
    if let Some(rate) = second {
        out.approximated("SpikeArrest spreads the per-second rate evenly (one call every 1/n s), where Kong allows n calls anywhere in each second");
        out.policy(Stage::Traffic, "SpikeArrest", |p| {
            p.child("Rate").text(format!("{rate}ps"));
            p.child("Identifier").attr("ref", &id);
        });
    }
    for (count, (window, interval, unit)) in windows {
        if *window == "year" {
            out.approximated("a year is counted as 12 months");
        }
        out.policy(Stage::Traffic, "Quota", |p| {
            p.child("Allow").attr("count", count.to_string());
            p.child("Interval").text(*interval);
            p.child("TimeUnit").text(*unit);
            p.child("Identifier").attr("ref", &id);
            p.child("Distributed").text(shared.to_string());
        });
    }
    Ok(())
}
