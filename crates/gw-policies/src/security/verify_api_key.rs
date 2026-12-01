//! VerifyAPIKey: checks the API key of a request and that one of the
//! key's API products allows the proxy, path and method being called.

use super::cache_expiry::CacheExpiry;
use super::consumer::Consumer;
use super::faults::{self, FAMILY};
use super::{consumer_vars, product_match};
use async_trait::async_trait;
use gw_core::{ConfigError, Fault, MessageContext, Policy, PolicyDef};
use gw_kit::{store_fault, CredentialSource, ElementReader, FaultSpec};
use product_match::RequestTarget;
use std::sync::Arc;

struct VerifyApiKey {
    name: String,
    reference: String,
    source: CredentialSource,
    cache_expiry: CacheExpiry,
}

pub fn factory(def: &PolicyDef) -> Result<Arc<dyn Policy>, ConfigError> {
    let reader = ElementReader::new(&def.name, &def.config);
    let key = reader.child("APIKey");
    let reference = key.and_then(|k| k.attr("ref")).filter(|r| !r.is_empty());
    let reference = reference
        .ok_or_else(|| reader.error("APIKey", "needs a ref attribute (SpecifyValueOrRefApiKey)"))?;
    Ok(Arc::new(VerifyApiKey {
        name: def.name.clone(),
        reference: reference.to_string(),
        source: CredentialSource::variable(reference),
        cache_expiry: CacheExpiry::read(&reader, 180)?,
    }))
}

impl VerifyApiKey {
    fn fail(&self, ctx: &mut MessageContext, spec: FaultSpec, args: &[&str]) -> Fault {
        ctx.set(&format!("verifyapikey.{}.failed", self.name), true);
        spec.fail(ctx, FAMILY, &self.name, args)
    }
}

#[async_trait]
impl Policy for VerifyApiKey {
    async fn execute(&self, ctx: &mut MessageContext) -> Result<(), Fault> {
        let services = ctx.services()?;
        let unavailable = |e| store_fault(&self.name, e);
        let Some(key) = self.source.read(ctx) else {
            let fault = faults::FAILED_TO_RESOLVE_API_KEY;
            return Err(self.fail(ctx, fault, &[&self.reference]));
        };
        let max_age = Some(self.cache_expiry.max_age(ctx));
        let found = Consumer::find_within(&services, &key, max_age).await;
        let consumer = match found.map_err(unavailable)? {
            Ok(consumer) => consumer,
            Err(denied) => return Err(self.fail(ctx, denied, &[])),
        };
        let target = RequestTarget::of(ctx, &services);
        let products = &consumer.credential.api_products;
        let authorized = product_match::authorize_within(&services, products, &target, max_age);
        let authorized = authorized.await;
        let authorized = match authorized.map_err(unavailable)? {
            Ok(authorized) => authorized,
            Err(denied) => return Err(self.fail(ctx, denied, &[])),
        };
        let prefix = format!("verifyapikey.{}.", self.name);
        consumer_vars::set_consumer(ctx, &prefix, &consumer);
        consumer_vars::set_product(ctx, &prefix, &key, &target, &authorized);
        Ok(())
    }
}
