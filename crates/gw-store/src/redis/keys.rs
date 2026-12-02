use crate::escape::escape;
use gw_core::ports::{EntityKey, EntityKind, Scope};

/// Builds every Redis key the adapters use, under one prefix.
#[derive(Debug, Clone)]
pub(crate) struct Keys {
    prefix: String,
}

impl Keys {
    pub fn new(prefix: &str) -> Self {
        Keys {
            prefix: prefix.to_string(),
        }
    }

    /// The set naming every record of one org, scope and kind. Parts are
    /// escaped, so no name can make two different sets share a key.
    pub fn index(&self, org: &str, scope: &Scope, kind: EntityKind) -> String {
        let scope = match scope {
            Scope::Organization => "org".to_string(),
            Scope::Environment(env) => format!("env/{}", escape(env)),
            Scope::Proxy(proxy) => format!("proxy/{}", escape(proxy)),
        };
        format!("{}:i:{}/{scope}/{kind:?}", self.prefix, escape(org))
    }

    /// The hash holding one record. Follows `EntityKey::path()`.
    pub fn entity(&self, key: &EntityKey) -> String {
        let index = self.index(&key.org, &key.scope, key.kind);
        let rest = &index[self.prefix.len() + 3..];
        format!("{}:e:{rest}/{}", self.prefix, escape(&key.name))
    }

    pub fn blob(&self, key: &str) -> String {
        format!("{}:b:{key}", self.prefix)
    }

    pub fn counter(&self, key: &str) -> String {
        format!("{}:n:{key}", self.prefix)
    }

    /// The sliding-window log of a counter and the hash with its total.
    pub fn window(&self, key: &str) -> (String, String) {
        let log = format!("{}:w:{key}", self.prefix);
        let meta = format!("{}:wm:{key}", self.prefix);
        (log, meta)
    }

    /// One OAuth token record.
    pub fn token(&self, org: &str, kind: &str, name: &str) -> String {
        format!("{}:t:{}/{kind}/{}", self.prefix, escape(org), escape(name))
    }

    /// The set naming the tokens of one kind issued to an app (`app`) or
    /// to an app end user (`user`).
    pub fn token_index(&self, org: &str, kind: &str, by: &str, owner: &str) -> String {
        format!(
            "{}:ti:{}/{kind}/{by}/{}",
            self.prefix,
            escape(org),
            escape(owner)
        )
    }

    pub fn cache(&self, key: &str) -> String {
        format!("{}:c:{key}", self.prefix)
    }

    /// The pub/sub channel entity changes are announced on.
    pub fn channel(&self) -> String {
        format!("{}:changes", self.prefix)
    }
}
