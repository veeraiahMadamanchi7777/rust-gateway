//! InvalidateCache: removes one entry, or every entry under the policy's
//! prefix or scope when `<PurgeChildEntries>` is true.

use super::{store_fault, CacheTarget};
use async_trait::async_trait;
use gw_core::{ConfigError, Fault, MessageContext, Policy, PolicyDef, Value, Variables};
use gw_kit::{ElementReader, RefOrValue};
use std::sync::Arc;

struct InvalidateCache {
    target: CacheTarget,
    purge_children: bool,
    /// `<CacheContext>`: names that replace this proxy's own in the key,
    /// to reach entries another proxy or endpoint stored.
    context: Vec<(&'static str, RefOrValue<String>)>,
}

/// Flow variables with the cache context's names laid over them.
struct WithContext<'a> {
    base: &'a MessageContext,
    names: Vec<(&'static str, String)>,
}

impl Variables for WithContext<'_> {
    fn get(&self, name: &str) -> Option<Value> {
        let replaced = self.names.iter().find(|(n, _)| *n == name);
        match replaced {
            Some((_, value)) => Some(Value::from(value.as_str())),
            None => self.base.get(name),
        }
    }
}

pub fn factory(def: &PolicyDef) -> Result<Arc<dyn Policy>, ConfigError> {
    let reader = ElementReader::new(&def.name, &def.config);
    let mut context = Vec::new();
    if let Some(given) = reader.child("CacheContext") {
        let names = [
            ("APIProxyName", "apiproxy.name"),
            ("ProxyName", "proxy.name"),
            ("TargetName", "target.name"),
        ];
        for (element, variable) in names {
            if let Some(value) = RefOrValue::read(&given, element)? {
                context.push((variable, value));
            }
        }
    }
    Ok(Arc::new(InvalidateCache {
        target: CacheTarget::read(def)?,
        purge_children: reader.bool("PurgeChildEntries", false)?,
        context,
    }))
}

#[async_trait]
impl Policy for InvalidateCache {
    async fn execute(&self, ctx: &mut MessageContext) -> Result<(), Fault> {
        let services = ctx.services()?;
        let names = self.context.iter();
        let names = names.filter_map(|(name, value)| Some((*name, value.resolve(ctx)?)));
        let vars = WithContext {
            base: ctx,
            names: names.collect(),
        };
        let (org, env) = (&services.organization, &services.environment);
        let removed = if self.purge_children {
            let prefix = self.target.keys.scope_prefix(org, env, &vars);
            services.cache.remove_prefix(&prefix).await
        } else {
            services
                .cache
                .remove(&self.target.keys.build(org, env, &vars))
                .await
        };
        removed.map_err(|e| store_fault(&self.target.policy, e))
    }
}
