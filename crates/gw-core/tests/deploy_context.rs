//! A factory registered with `register_deployed` sees where its policy is
//! deployed; one built on its own sees an empty context.

use async_trait::async_trait;
use gw_core::{
    ConfigError, DeployContext, Element, Fault, MessageContext, Policy, PolicyDef, PolicyRegistry,
};
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

struct Nothing;

#[async_trait]
impl Policy for Nothing {
    async fn execute(&self, _: &mut MessageContext) -> Result<(), Fault> {
        Ok(())
    }
}

static SEEN: Mutex<Vec<(Option<String>, usize)>> = Mutex::new(Vec::new());

fn remember(_: &PolicyDef, context: &DeployContext) -> Result<Arc<dyn Policy>, ConfigError> {
    let siblings = context.policies_of_kind("Seen").map_or(0, Iterator::count);
    SEEN.lock().unwrap().push((context.proxy.clone(), siblings));
    Ok(Arc::new(Nothing))
}

fn definition(name: &str) -> PolicyDef {
    PolicyDef::from_element(Element {
        name: "Seen".into(),
        attrs: vec![("name".into(), name.into())],
        ..Default::default()
    })
    .unwrap()
}

#[test]
fn a_deployed_factory_sees_its_proxy_and_the_bundles_other_policies() {
    let mut registry = PolicyRegistry::default();
    registry.register_deployed("Seen", remember);
    let policies: BTreeMap<_, _> = ["A", "B"]
        .into_iter()
        .map(|n| (n.to_string(), definition(n)))
        .collect();
    let context = DeployContext::proxy("org", "test", "weather", Arc::new(policies));
    registry.build_in(&definition("A"), &context).unwrap();
    registry.build(&definition("A")).unwrap();
    let seen = SEEN.lock().unwrap().clone();
    assert_eq!(seen, vec![(Some("weather".into()), 2), (None, 0)]);
}
