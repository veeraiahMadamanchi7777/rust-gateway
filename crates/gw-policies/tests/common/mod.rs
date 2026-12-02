//! Helpers shared by the policy tests: build a policy from its XML text
//! and run it against fake services.
#![allow(dead_code)]

pub mod fakes;

use fakes::{FakeClock, MemCache, MemCounters, MemEntities, NoFlows, NoHttp};
use gw_core::ports::{EntityKey, EntityKind, EntityStore, Expected, Scope};
use gw_core::{
    ConfigError, Element, Fault, Message, MessageContext, Policy, PolicyDef, PolicyRegistry,
    Services, Value, Variables,
};
use gw_domain::entities::{tokens, AccessToken};
use std::sync::Arc;

pub const ORG: &str = "acme";
pub const ENV: &str = "test";

fn element(node: roxmltree::Node) -> Element {
    let text: String = node
        .children()
        .filter(|c| c.is_text())
        .filter_map(|c| c.text())
        .collect();
    Element {
        name: node.tag_name().name().to_string(),
        attrs: node
            .attributes()
            .map(|a| (a.name().to_string(), a.value().to_string()))
            .collect(),
        text: text.trim().to_string(),
        children: node
            .children()
            .filter(|c| c.is_element())
            .map(element)
            .collect(),
        ..Default::default()
    }
}

pub fn xml(text: &str) -> Element {
    let doc = roxmltree::Document::parse(text).expect("test XML must parse");
    element(doc.root_element())
}

/// The text of `tests/fixtures/<path>`.
pub fn fixture(path: &str) -> String {
    let full = format!("{}/tests/fixtures/{path}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read_to_string(&full).unwrap_or_else(|e| panic!("{full}: {e}"))
}

pub fn try_policy(config: &str) -> Result<Arc<dyn Policy>, ConfigError> {
    let mut registry = PolicyRegistry::default();
    gw_policies::traffic::register(&mut registry);
    gw_policies::security::register(&mut registry);
    registry.build(&PolicyDef::from_element(xml(config))?)
}

pub fn policy(config: &str) -> Arc<dyn Policy> {
    try_policy(config).unwrap_or_else(|e| panic!("{e}"))
}

pub fn fixture_policy(path: &str) -> Arc<dyn Policy> {
    policy(&fixture(path))
}

/// Fake services plus handles to the fakes a test steers.
pub struct World {
    pub services: Arc<Services>,
    pub clock: Arc<FakeClock>,
    pub entities: Arc<MemEntities>,
}

impl World {
    pub fn new() -> World {
        let clock = Arc::new(FakeClock::default());
        let entities = Arc::new(MemEntities::default());
        let services = Arc::new(Services {
            organization: ORG.into(),
            environment: ENV.into(),
            entities: entities.clone(),
            counters: Arc::new(MemCounters::new(clock.clone())),
            local: gw_store::local_state(clock.clone()),
            cache: Arc::new(MemCache::new(clock.clone())),
            tokens: Arc::new(gw_store::memory::MemoryTokenStore::new(
                clock.clone(),
                gw_store::DEFAULT_TOKEN_PURGE,
            )),
            clock: clock.clone(),
            http: Arc::new(NoHttp),
            flows: Arc::new(NoFlows),
        });
        World {
            services,
            clock,
            entities,
        }
    }

    pub fn ctx(&self, request: Message) -> MessageContext {
        let mut ctx = MessageContext::with_services(request, self.services.clone());
        ctx.set("organization.name", ORG);
        ctx.set("environment.name", ENV);
        ctx.set("apiproxy.name", "weather");
        ctx.set("proxy.name", "default");
        ctx
    }

    pub fn get(&self) -> MessageContext {
        self.ctx(Message::request("GET", "/v1/weather/forecast"))
    }

    /// Store an organization-level record.
    pub async fn put(&self, kind: EntityKind, name: &str, body: serde_json::Value) {
        if kind == EntityKind::AccessToken {
            return self.put_token(body).await;
        }
        let key = EntityKey::new(ORG, Scope::Organization, kind, name);
        self.entities.put(&key, body, Expected::Any).await.unwrap();
    }

    /// The stored body of an organization-level record.
    pub async fn record(&self, kind: EntityKind, name: &str) -> serde_json::Value {
        if kind == EntityKind::AccessToken {
            return self.token(name).await;
        }
        let key = EntityKey::new(ORG, Scope::Organization, kind, name);
        self.entities
            .get(&key)
            .await
            .unwrap()
            .expect("the record exists")
            .body
    }
}

/// Access tokens are kept in the token store, not with the records.
impl World {
    async fn put_token(&self, body: serde_json::Value) {
        let token: AccessToken = serde_json::from_value(body).unwrap();
        tokens::save_access(&self.services, &token).await.unwrap();
    }

    async fn token(&self, name: &str) -> serde_json::Value {
        let token = tokens::access(&self.services, name).await.unwrap();
        serde_json::to_value(token.expect("the token exists")).unwrap()
    }
}

pub fn text(ctx: &MessageContext, name: &str) -> Option<String> {
    ctx.get(name).map(|v| v.to_string())
}

pub fn var(ctx: &MessageContext, name: &str) -> Value {
    ctx.get(name).unwrap_or(Value::Null)
}

pub async fn run(policy: &Arc<dyn Policy>, ctx: &mut MessageContext) -> Result<(), Fault> {
    policy.execute(ctx).await
}

/// Run a policy that must fail, returning (fault name, code, status).
pub async fn fault(policy: &Arc<dyn Policy>, ctx: &mut MessageContext) -> (String, String, u16) {
    let f = policy.execute(ctx).await.expect_err("expected a fault");
    (f.name, f.code, f.status)
}

/// Borrowed view of a fault triple, for comparing with literals.
pub fn named(f: &(String, String, u16)) -> (&str, &str, u16) {
    (f.0.as_str(), f.1.as_str(), f.2)
}
