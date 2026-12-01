use crate::{ElementReader, RefOrValue};
use gw_core::{ConfigError, Variables};

/// The `<Scope>` of a cache policy: how much of the deployment is put in
/// front of the key fragments when no `<Prefix>` is given.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CacheScope {
    Global,
    Application,
    Proxy,
    Target,
    Exclusive,
}

/// Builds cache keys from `<CacheKey>`, `<Scope>` and `<CacheResource>`,
/// the way every Apigee cache policy does: prefix (or scope), then the
/// resolved key fragments, joined by `__`.
#[derive(Debug, Clone)]
pub struct CacheKeyBuilder {
    resource: Option<String>,
    prefix: Option<String>,
    scope: CacheScope,
    fragments: Vec<RefOrValue<String>>,
}

impl CacheKeyBuilder {
    /// Read the key configuration from a cache policy's root element.
    pub fn read(policy: &ElementReader) -> Result<Self, ConfigError> {
        let key = policy
            .child("CacheKey")
            .ok_or_else(|| policy.error("CacheKey", "is required"))?;
        let fragments = key
            .children("KeyFragment")
            .map(|f| match f.attr("ref").filter(|r| !r.is_empty()) {
                Some(reference) => RefOrValue::variable(reference),
                None => RefOrValue::literal(f.element().text.clone()),
            })
            .collect();
        Ok(CacheKeyBuilder {
            resource: policy.text("CacheResource").map(str::to_string),
            prefix: key.text("Prefix").map(str::to_string),
            scope: scope(policy)?,
            fragments,
        })
    }

    /// The `<CacheResource>` name; `None` for the shared default cache.
    pub fn resource(&self) -> Option<&str> {
        self.resource.as_deref()
    }

    /// The part of the key every entry of this policy's scope shares.
    /// Removing by this prefix purges the scope (`PurgeChildEntries`).
    pub fn scope_prefix(&self, org: &str, env: &str, vars: &dyn Variables) -> String {
        let var = |name: &str| vars.get(name).map(|v| v.to_string()).unwrap_or_default();
        let mut parts = vec![org.to_string(), env.to_string()];
        if let Some(resource) = &self.resource {
            parts.push(format!("cache:{resource}"));
        }
        let endpoint = || match var("target.name") {
            target if !target.is_empty() => target,
            _ => var("proxy.name"),
        };
        match (&self.prefix, self.scope) {
            (Some(prefix), _) => parts.push(prefix.clone()),
            (None, CacheScope::Global) => {}
            (None, CacheScope::Application) => parts.push(var("apiproxy.name")),
            (None, CacheScope::Proxy) => parts.extend([var("apiproxy.name"), var("proxy.name")]),
            (None, CacheScope::Target) => parts.extend([var("apiproxy.name"), var("target.name")]),
            (None, CacheScope::Exclusive) => parts.extend([var("apiproxy.name"), endpoint()]),
        }
        parts.join("__")
    }

    /// The key as the Apigee documentation writes it: the scope's
    /// `org__env__...` form, or the `<Prefix>` alone, then the fragments.
    /// Entries are stored under [`build`](Self::build), which also keeps
    /// cache resources and organizations apart.
    pub fn shown(&self, org: &str, env: &str, vars: &dyn Variables) -> String {
        let unnamed = CacheKeyBuilder {
            resource: None,
            ..self.clone()
        };
        let mut key = match &self.prefix {
            Some(prefix) => prefix.clone(),
            None => unnamed.scope_prefix(org, env, vars),
        };
        for fragment in &self.fragments {
            key.push_str("__");
            key.push_str(&fragment.resolve(vars).unwrap_or_default());
        }
        key
    }

    /// The full key: scope prefix, then each fragment's value.
    pub fn build(&self, org: &str, env: &str, vars: &dyn Variables) -> String {
        let mut key = self.scope_prefix(org, env, vars);
        for fragment in &self.fragments {
            key.push_str("__");
            key.push_str(&fragment.resolve(vars).unwrap_or_default());
        }
        key
    }
}

fn scope(policy: &ElementReader) -> Result<CacheScope, ConfigError> {
    match policy.text("Scope") {
        None | Some("Exclusive") => Ok(CacheScope::Exclusive),
        Some("Global") => Ok(CacheScope::Global),
        Some("Application") => Ok(CacheScope::Application),
        Some("Proxy") => Ok(CacheScope::Proxy),
        Some("Target") => Ok(CacheScope::Target),
        Some(other) => Err(policy.error("Scope", &format!("has an unknown value `{other}`"))),
    }
}
