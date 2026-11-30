//! ResponseCache: attached to both the request and the response flow. On
//! the request it serves a cached response; on the response it stores
//! the backend's answer.
//!
//! On a hit it fills `ctx.response` and sets `responsecache.<name>.cachehit`
//! and [`CACHE_HIT`]; the runtime then skips the rest of the request flow
//! and the target, and continues with the response flow.

use super::expiry::ExpirySettings;
use super::{entry, CacheTarget};
use async_trait::async_trait;
use gw_core::{ConfigError, Fault, MessageContext, Policy, PolicyDef, Services, Value, Variables};
use gw_expr::Condition;
use gw_kit::ElementReader;
use std::sync::Arc;
use std::time::Duration;

/// Set to true when a ResponseCache policy answered the request.
pub const CACHE_HIT: &str = "responsecache.cachehit";

const FAMILY: &str = "responsecache";
const ACCEPT_HEADERS: [&str; 4] = [
    "Accept",
    "Accept-Encoding",
    "Accept-Language",
    "Accept-Charset",
];

struct ResponseCache {
    target: CacheTarget,
    expiry: ExpirySettings,
    skip_lookup: Option<Condition>,
    skip_population: Option<Condition>,
    exclude_errors: bool,
    use_accept_header: bool,
    use_response_headers: bool,
}

pub fn factory(def: &PolicyDef) -> Result<Arc<dyn Policy>, ConfigError> {
    let reader = ElementReader::new(&def.name, &def.config);
    let condition = |child: &str| match reader.text(child).map(Condition::parse) {
        None => Ok(None),
        Some(Ok(condition)) => Ok(Some(condition)),
        Some(Err(e)) => {
            Err(reader.error(child, &format!("{e} (InvalidMessagePatternForErrorCode)")))
        }
    };
    if reader
        .integer("CacheLookupTimeoutInSeconds")?
        .is_some_and(|t| t < 0)
    {
        let problem = "must not be negative (InvalidTimeout)";
        return Err(reader.error("CacheLookupTimeoutInSeconds", problem));
    }
    Ok(Arc::new(ResponseCache {
        target: CacheTarget::read(def)?,
        expiry: ExpirySettings::read(&reader)?,
        skip_lookup: condition("SkipCacheLookup")?,
        skip_population: condition("SkipCachePopulation")?,
        exclude_errors: reader.bool("ExcludeErrorResponse", true)?,
        use_accept_header: reader.bool("UseAcceptHeader", false)?,
        use_response_headers: reader.bool("UseResponseCacheHeaders", false)?,
    }))
}

/// The lifetime `Cache-Control` allows: `s-maxage` before `max-age`.
fn header_ttl(ctx: &MessageContext) -> Option<Duration> {
    let control = ctx
        .response
        .headers
        .get("Cache-Control")?
        .to_ascii_lowercase();
    let directive = |name: &str| {
        let values = control
            .split(',')
            .filter_map(|d| d.trim().strip_prefix(name));
        values.filter_map(|v| v.trim().parse::<u64>().ok()).next()
    };
    let seconds = directive("s-maxage=").or_else(|| directive("max-age="))?;
    Some(Duration::from_secs(seconds))
}

impl ResponseCache {
    fn var(&self, name: &str) -> String {
        format!("{FAMILY}.{}.{name}", self.target.policy)
    }

    fn key(&self, ctx: &MessageContext, services: &Services) -> String {
        let mut key = self.target.key(ctx, services);
        if self.use_accept_header {
            for header in ACCEPT_HEADERS {
                key.push_str("__");
                key.push_str(ctx.request.headers.get(header).unwrap_or_default());
            }
        }
        key
    }

    async fn on_request(&self, ctx: &mut MessageContext, services: &Services) {
        let key = self.key(ctx, services);
        self.target.describe(ctx, FAMILY, &key);
        ctx.set(&self.var("cachehit"), false);
        if self.skip_lookup.as_ref().is_some_and(|c| c.evaluate(ctx)) {
            return;
        }
        let Some(bytes) = services.cache.get(&key).await.ok().flatten() else {
            return;
        };
        match entry::decode(&bytes) {
            Some(response) => {
                ctx.response = response;
                ctx.set(&self.var("cachehit"), true);
                ctx.set(CACHE_HIT, true);
            }
            None => ctx.set(&self.var("invalidentry"), true),
        }
    }

    async fn on_response(&self, ctx: &mut MessageContext, services: &Services) {
        let served_from_cache = ctx.get(&self.var("cachehit")) == Some(Value::Bool(true));
        let success = (200..=205).contains(&ctx.response.status);
        let skip = self
            .skip_population
            .as_ref()
            .is_some_and(|c| c.evaluate(ctx));
        if served_from_cache || skip || (self.exclude_errors && !success) {
            return;
        }
        let mut ttl = self.expiry.ttl(ctx, services.clock.now());
        if self.use_response_headers {
            ttl = header_ttl(ctx).map_or(ttl, |limit| ttl.min(limit));
        }
        let key = self.key(ctx, services);
        // A response that cannot be stored is still sent to the client.
        let _ = services
            .cache
            .put(&key, entry::encode(&ctx.response), ttl)
            .await;
    }
}

#[async_trait]
impl Policy for ResponseCache {
    async fn execute(&self, ctx: &mut MessageContext) -> Result<(), Fault> {
        let services = ctx.services()?;
        if ctx.in_response {
            self.on_response(ctx, &services).await;
        } else {
            self.on_request(ctx, &services).await;
        }
        Ok(())
    }
}
