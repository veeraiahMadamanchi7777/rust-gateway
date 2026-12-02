use serde::{Deserialize, Serialize};

/// The kinds of record the gateway keeps. Names follow Apigee's entities.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum EntityKind {
    ApiProxy,
    ProxyRevision,
    SharedFlow,
    SharedFlowRevision,
    Deployment,
    TargetServer,
    KeyValueMap,
    FlowHook,
    Reference,
    EnvGroup,
    ApiProduct,
    Developer,
    App,
    Credential,
    /// No longer written: OAuth tokens live in the
    /// [`TokenStore`](super::TokenStore). Records of this kind written
    /// before are left alone and never read.
    AccessToken,
    /// An environment of the organization (Apigee `Environment`).
    Environment,
    /// An environment attached to an environment group.
    EnvGroupAttachment,
    /// A keystore or truststore of an environment (Apigee `Keystore`).
    Keystore,
    /// An AppGroup (Apigee `AppGroup`).
    AppGroup,
    /// A resource file at environment or organization scope; the record
    /// name is `type.name`.
    ResourceFile,
    /// A named management API token with a role (gateway-only).
    MgmtToken,
}

/// What a change of a record of some kind feeds on an instance.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Feeds {
    /// The deployment snapshot, from an organization- or
    /// environment-level record the version check also watches.
    Snapshot,
    /// The snapshot, from a bundle or its revisions: a deployment record
    /// names what is in service, so these are not version-checked.
    SnapshotBundle,
    /// The per-instance cache of consumer records.
    ConsumerCache,
    /// The key value map read cache.
    KvmCache,
    /// Nothing kept on an instance.
    Nothing,
}

impl EntityKind {
    /// The one list of what each kind feeds; adding a kind means adding
    /// it here, and the compiler asks for it.
    pub fn feeds(self) -> Feeds {
        use EntityKind::*;
        match self {
            Deployment | TargetServer | FlowHook | Reference | Keystore | EnvGroup
            | EnvGroupAttachment | Environment => Feeds::Snapshot,
            ApiProxy | ProxyRevision | SharedFlow | SharedFlowRevision => Feeds::SnapshotBundle,
            Credential | App | Developer | ApiProduct | AppGroup => Feeds::ConsumerCache,
            KeyValueMap => Feeds::KvmCache,
            AccessToken | ResourceFile | MgmtToken => Feeds::Nothing,
        }
    }
}

/// Where a record lives inside an organization.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Scope {
    Organization,
    Environment(String),
    Proxy(String),
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct EntityKey {
    pub org: String,
    pub scope: Scope,
    pub kind: EntityKind,
    pub name: String,
}

impl EntityKey {
    pub fn new(org: &str, scope: Scope, kind: EntityKind, name: &str) -> Self {
        EntityKey {
            org: org.to_string(),
            scope,
            kind,
            name: name.to_string(),
        }
    }

    /// A stable path for the record, usable as a file path or a store key,
    /// for example `acme/env/test/TargetServer/target1`.
    pub fn path(&self) -> String {
        let scope = match &self.scope {
            Scope::Organization => "org".to_string(),
            Scope::Environment(env) => format!("env/{env}"),
            Scope::Proxy(proxy) => format!("proxy/{proxy}"),
        };
        format!("{}/{}/{:?}/{}", self.org, scope, self.kind, self.name)
    }
}

/// A stored record. `version` increases by one on every write.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Record {
    pub key: EntityKey,
    pub version: u64,
    pub body: serde_json::Value,
}
