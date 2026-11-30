//! The `jwt.<policy>.*` variables DecodeJWT and VerifyJWT set.

use super::time::{epoch_seconds, format_remaining, format_timestamp};
use gw_core::MessageContext;
use gw_kit::DecodedJwt;
use serde_json::{Map, Value};
use std::time::SystemTime;

/// A JSON value as variable text: strings bare, everything else as JSON.
pub fn text(value: &Value) -> String {
    match value {
        Value::String(text) => text.clone(),
        other => other.to_string(),
    }
}

fn set_each(ctx: &mut MessageContext, prefix: &str, values: &Map<String, Value>) {
    for (name, value) in values {
        ctx.set(&format!("{prefix}.{name}"), text(value));
    }
}

/// Seconds-since-epoch claims, exposed in milliseconds.
fn set_times(ctx: &mut MessageContext, prefix: &str, claims: &Map<String, Value>) {
    let times = [("exp", "expiry"), ("iat", "issuedat"), ("nbf", "notbefore")];
    for (claim, name) in times {
        if let Some(seconds) = claims.get(claim).and_then(Value::as_i64) {
            ctx.set(
                &format!("{prefix}.claim.{name}"),
                (seconds * 1000).to_string(),
            );
        }
    }
}

fn set_expiry(ctx: &mut MessageContext, prefix: &str, expiry: i64, now: SystemTime) {
    let remaining = expiry - epoch_seconds(now);
    ctx.set(
        &format!("{prefix}.expiry_formatted"),
        format_timestamp(expiry),
    );
    ctx.set(&format!("{prefix}.seconds_remaining"), remaining);
    ctx.set(
        &format!("{prefix}.time_remaining_formatted"),
        format_remaining(remaining),
    );
    ctx.set(&format!("{prefix}.is_expired"), remaining <= 0);
}

pub fn set_decoded(ctx: &mut MessageContext, policy: &str, jwt: &DecodedJwt, now: SystemTime) {
    let prefix = format!("jwt.{policy}");
    let (header, claims) = (&jwt.header, &jwt.claims);
    set_each(ctx, &format!("{prefix}.claim"), claims);
    set_each(ctx, &format!("{prefix}.decoded.claim"), claims);
    set_each(ctx, &format!("{prefix}.header"), header);
    set_each(ctx, &format!("{prefix}.decoded.header"), header);
    let named = [
        ("claim.audience", claims.get("aud")),
        ("claim.issuer", claims.get("iss")),
        ("claim.subject", claims.get("sub")),
        ("header.algorithm", header.get("alg")),
        ("header.type", header.get("typ")),
    ];
    for (name, value) in named {
        if let Some(value) = value {
            ctx.set(&format!("{prefix}.{name}"), text(value));
        }
    }
    set_times(ctx, &prefix, claims);
    let names: Vec<&str> = claims.keys().map(String::as_str).collect();
    ctx.set(
        &format!("{prefix}.payload-claim-names"),
        format!("[{}]", names.join(", ")),
    );
    ctx.set(
        &format!("{prefix}.header-json"),
        Value::Object(header.clone()).to_string(),
    );
    ctx.set(
        &format!("{prefix}.payload-json"),
        Value::Object(claims.clone()).to_string(),
    );
    if let Some(expiry) = claims.get("exp").and_then(Value::as_i64) {
        set_expiry(ctx, &prefix, expiry, now);
    }
}
