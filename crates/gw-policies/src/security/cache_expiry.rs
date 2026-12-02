//! VerifyAPIKey's `<CacheExpiryInSeconds ref="..">n</CacheExpiryInSeconds>`:
//! how old a cached key, app, developer or product may be when the policy
//! uses it (`gw_domain::entity_cache`). Apigee: an integer from 1 to 180,
//! 180 when the element is absent; the variable, when set, wins over the
//! literal.

use gw_core::{ConfigError, Variables};
use gw_kit::{ElementReader, RefOrValue};
use std::time::Duration;

const ELEMENT: &str = "CacheExpiryInSeconds";
pub const DEFAULT_SECONDS: u64 = 180;
const VALID: std::ops::RangeInclusive<u64> = 1..=DEFAULT_SECONDS;

pub struct CacheExpiry(Option<RefOrValue<u64>>);

impl CacheExpiry {
    /// Read the element; a literal of 0 or above `most` is refused
    /// (VerifyAPIKey: 180; OAuthV2 documents any positive integer).
    pub fn read(reader: &ElementReader, most: u64) -> Result<CacheExpiry, ConfigError> {
        let value = RefOrValue::<u64>::read(reader, ELEMENT)?;
        let literal = value.as_ref().and_then(|v| v.literal_value().copied());
        if literal.is_some_and(|seconds| seconds == 0 || seconds > most) {
            let problem = format!("must be an integer from 1 to {most}");
            return Err(reader.error(ELEMENT, &problem));
        }
        Ok(CacheExpiry(value))
    }

    /// The age limit for this call. A variable holding a number outside
    /// 1 to 180 is brought inside it.
    pub fn max_age(&self, vars: &dyn Variables) -> Duration {
        let seconds = self.0.as_ref().and_then(|v| v.resolve(vars));
        let seconds = seconds.unwrap_or(DEFAULT_SECONDS);
        Duration::from_secs(seconds.clamp(*VALID.start(), *VALID.end()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gw_core::MessageContext;

    // Apigee: reference/policies/oauthv2-policy#cache_expiry ("The supported
    // range is between 1 and 180 seconds"). @assumed: a larger OAuthV2
    // literal deploys and is used as 180, since the page lists no error.
    #[test]
    fn an_age_over_180_seconds_is_used_as_180() {
        let ctx = MessageContext::new(gw_core::Message::default());
        let expiry = CacheExpiry(Some(RefOrValue::literal(300)));
        assert_eq!(expiry.max_age(&ctx), Duration::from_secs(180));
        let mut ctx = ctx;
        ctx.set("ttl", "999");
        let referenced = CacheExpiry(Some(RefOrValue::new(Some("ttl"), Some(30))));
        assert_eq!(referenced.max_age(&ctx), Duration::from_secs(180));
        assert_eq!(CacheExpiry(None).max_age(&ctx), Duration::from_secs(180));
    }
}
