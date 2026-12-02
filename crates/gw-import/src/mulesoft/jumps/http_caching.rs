//! MuleSoft `http-caching` to ResponseCache: the cache key from
//! `httpCachingKey` (texts and request values joined with `++`), the
//! entry's life from `ttl`, and MuleSoft's documented defaults for what is
//! cached (GET and HEAD; the statuses of `responseExpression`'s default).
//! The lookup runs before the backend call and the store after it, as
//! two ResponseCache policies with the same key.

use super::super::expr::{self, Piece};
use crate::prelude::*;

const KEY: &str = "#[attributes.requestPath]";
const REQUESTS: &str = "#[attributes.method == 'GET' or attributes.method == 'HEAD']";
const RESPONSES: &str =
    "#[[200, 203, 204, 206, 300, 301, 404, 405, 410, 414, 501] contains attributes.statusCode]";
const STATUSES: [u16; 11] = [200, 203, 204, 206, 300, 301, 404, 405, 410, 414, 501];

/// What is not cached: other verbs, other statuses, a cached answer.
fn skipped(lookup: Option<&str>) -> (String, String) {
    let verbs = "not (request.verb = \"GET\" or request.verb = \"HEAD\")".to_string();
    let each: Vec<String> = STATUSES.iter().map(|s| format!("response.status.code = {s}")).collect();
    let mut population = format!("{verbs} or not ({})", each.join(" or "));
    if let Some(lookup) = lookup {
        population = format!("responsecache.{lookup}.cachehit = true or {population}");
    }
    (verbs, population)
}

/// The settings MuleSoft has and ResponseCache does not, as differences;
/// a request or response expression other than the default refuses.
fn differences(cfg: &mut Fields, out: &mut Out) -> Result<(), Skip> {
    cfg.defaults(&[("maxCacheEntries", "10000"), ("persistCache", "false"), ("invalidationHeader", "")]);
    for (field, default) in [("requestExpression", REQUESTS), ("responseExpression", RESPONSES)] {
        match cfg.string(field) {
            Some(text) if text.trim() != default => {
                return Err(Skip::because(format!("the {field} `{text}` is not translated")))
            }
            _ => {}
        }
    }
    if let Some(header) = cfg.string("invalidationHeader").filter(|h| !h.is_empty()) {
        out.approximated(format!("the invalidation header `{header}` is not translated: add an InvalidateCache conditioned on it by hand"));
    }
    if !cfg.bool("distributed").unwrap_or(false) {
        out.approximated("the cache is the environment's, shared by every gateway node; MuleSoft keeps one per replica (`distributed` false)");
    }
    Ok(())
}

fn build(p: &mut Node, pieces: &[Piece], ttl: i64, headers: bool, skip: &(String, String)) {
    let key = p.child("CacheKey");
    for piece in pieces {
        match piece {
            Piece::Text(text) => key.child("KeyFragment").text(text),
            Piece::Value { variable, .. } => key.child("KeyFragment").attr("ref", variable),
        };
    }
    p.path("ExpirySettings/TimeoutInSeconds").text(ttl.to_string());
    p.child("SkipCacheLookup").text(&skip.0);
    p.child("SkipCachePopulation").text(&skip.1);
    p.child("ExcludeErrorResponse").text("false");
    p.child("UseResponseCacheHeaders").text(headers.to_string());
}

pub fn jump(cfg: &mut Fields, out: &mut Out) -> Result<(), Skip> {
    let key = cfg.string("httpCachingKey").unwrap_or(KEY.into());
    let reason = format!("the httpCachingKey `{key}` is not translated");
    let pieces = expr::pieces(&key).ok_or(Skip::because(reason))?;
    let ttl = cfg.int("ttl").unwrap_or(600);
    let headers = cfg.bool("useHttpCacheHeaders").unwrap_or(true);
    differences(cfg, out)?;
    if let Some(entries) = cfg.int("maxCacheEntries").filter(|n| *n != 10_000) {
        out.approximated(format!("`maxCacheEntries` ({entries}) has no ResponseCache equivalent"));
    }
    let lookup = out.policy(Stage::Request, "ResponseCache", |p| build(p, &pieces, ttl, headers, &skipped(None)));
    let lookup = lookup.name().to_string();
    let store = skipped(Some(&lookup));
    out.policy(Stage::Response, "ResponseCache", |p| build(p, &pieces, ttl, headers, &store));
    Ok(())
}
