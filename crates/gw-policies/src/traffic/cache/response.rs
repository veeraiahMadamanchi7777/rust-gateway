//! ResponseCache: attached to both the request and the response flow. On
//! the request it serves a cached response; on the response it stores
//! the backend's answer.
//!
//! On a hit it fills `ctx.response` and sets `responsecache.<name>.cachehit`
//! and calls `ctx.respond_now()`; the runtime then skips the rest of the
//! request flow and the target, and continues with the response flow.

use super::expiry::ExpirySettings;
use super::header_ttl::header_ttl;
use super::lookup_timeout::LookupTimeout;
use super::{entry, CacheTarget};
use async_trait::async_trait;
use gw_core::{ConfigError, Fault, MessageContext, Policy, PolicyDef, Services, Value, Variables};
use gw_expr::Condition;
use gw_kit::ElementReader;
use std::sync::Arc;

const FAMILY: &str = "responsecache";
/// The largest response kept and the longest key used (Apigee: each cached
/// object at most 256 KB, keys at most 2 KB). Past either, the cache is
/// not used (@assumed: the pages give no behaviour).
const MAX_BODY: usize = 256 * 1024;
const MAX_KEY: usize = 2 * 1024;
/// The documented default of `<CacheLookupTimeoutInSeconds>` here.
const DEFAULT_TIMEOUT_SECONDS: u64 = 30;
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
    timeout: LookupTimeout,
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
    Ok(Arc::new(ResponseCache {
        target: CacheTarget::read(def)?,
        expiry: ExpirySettings::read(&reader)?,
        skip_lookup: condition("SkipCacheLookup")?,
        skip_population: condition("SkipCachePopulation")?,
        exclude_errors: reader.bool("ExcludeErrorResponse", true)?,
        use_accept_header: reader.bool("UseAcceptHeader", false)?,
        use_response_headers: reader.bool("UseResponseCacheHeaders", false)?,
        timeout: LookupTimeout::read(&reader, DEFAULT_TIMEOUT_SECONDS)?,
    }))
}

impl ResponseCache {
    fn var(&self, name: &str) -> String {
        format!("{FAMILY}.{}.{name}", self.target.policy)
    }

    /// What `UseAcceptHeader` adds to the key.
    fn accept_suffix(&self, ctx: &MessageContext) -> String {
        let mut suffix = String::new();
        for header in ACCEPT_HEADERS.iter().filter(|_| self.use_accept_header) {
            suffix.push_str("__");
            suffix.push_str(ctx.request.headers.get(header).unwrap_or_default());
        }
        suffix
    }

    fn key(&self, ctx: &MessageContext, services: &Services) -> String {
        self.target.key(ctx, services) + &self.accept_suffix(ctx)
    }

    async fn on_request(&self, ctx: &mut MessageContext, services: &Services) {
        let key = self.key(ctx, services);
        let suffix = self.accept_suffix(ctx);
        self.target.describe(ctx, FAMILY, &suffix);
        ctx.set(&self.var("cachehit"), false);
        if self.skip_lookup.as_ref().is_some_and(|c| c.evaluate(ctx)) {
            return;
        }
        if key.len() > MAX_KEY {
            return;
        }
        let Some(bytes) = self.timeout.get(&*services.cache, &key).await else {
            return;
        };
        match entry::decode(&bytes) {
            Some(response) => {
                ctx.set_response(response);
                ctx.set(&self.var("cachehit"), true);
                ctx.respond_now();
            }
            None => ctx.set(&self.var("invalidentry"), true),
        }
    }

    async fn on_response(&self, ctx: &mut MessageContext, services: &Services) {
        let served_from_cache = ctx.get(&self.var("cachehit")) == Some(Value::Bool(true));
        let success = (200..=205).contains(&ctx.response().status);
        let skip = self
            .skip_population
            .as_ref()
            .is_some_and(|c| c.evaluate(ctx));
        let too_big = ctx.response().body.len() > MAX_BODY;
        if served_from_cache || skip || too_big || (self.exclude_errors && !success) {
            return;
        }
        let now = services.clock.now();
        let mut ttl = self.expiry.ttl(ctx, now);
        if self.use_response_headers {
            ttl = header_ttl(ctx.response(), now).map_or(ttl, |limit| ttl.min(limit));
        }
        let key = self.key(ctx, services);
        if key.len() > MAX_KEY {
            return;
        }
        // A response that cannot be stored is still sent to the client.
        let _ = services
            .cache
            .put(&key, entry::encode(ctx.response()), ttl)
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
