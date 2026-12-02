//! Where translated policies run: the plugin's scope and the policy's
//! stage decide the flow and the step order. One table, used by every
//! kit; a jump never says where.

use crate::model::{Api, Plugin, Scope};
use crate::node::Node;
use crate::place_fault::{self, At};
use crate::translate::Translated;
use std::collections::BTreeMap;

/// One `<Step>`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Step {
    pub name: String,
    pub condition: Option<String>,
}

/// The steps of the request and the response side of one flow.
#[derive(Debug, Clone, Default)]
pub struct Sides {
    pub request: Vec<Step>,
    pub response: Vec<Step>,
}

/// The steps of one API: its PreFlow and PostFlow (`flow`), and the
/// conditional flow of each route, by route name.
#[derive(Debug, Clone, Default)]
pub struct ApiSteps {
    pub flow: Sides,
    pub routes: BTreeMap<String, Sides>,
    /// The steps of the proxy endpoints' DefaultFaultRule.
    pub fault: Vec<Step>,
}

/// Which bundle a policy file goes to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Owner {
    /// The global shared flows.
    Shared,
    Api(String),
    /// Every API proxy (a consumer's plugin that is not tied to one API).
    EveryApi,
}

/// Everything the emitter needs about translated policies.
#[derive(Debug, Clone, Default)]
pub struct Placement {
    /// The global shared flows: `request` on the pre-proxy flow hook,
    /// `response` on the post-proxy flow hook.
    pub hooks: Sides,
    pub apis: BTreeMap<String, ApiSteps>,
    pub policies: Vec<(Owner, Node)>,
}

impl Placement {
    /// The steps of an API (none when nothing was placed there).
    pub fn api(&self, name: &str) -> ApiSteps {
        self.apis.get(name).cloned().unwrap_or_default()
    }

    /// The policies that belong in an API's bundle.
    pub fn policies_of(&self, api: &str) -> Vec<&Node> {
        let mine = |owner: &Owner| match owner {
            Owner::Api(name) => name == api,
            Owner::EveryApi => true,
            Owner::Shared => false,
        };
        let found = self.policies.iter().filter(|(owner, _)| mine(owner));
        found.map(|(_, node)| node).collect()
    }

    pub fn shared_policies(&self) -> Vec<&Node> {
        let found = self.policies.iter().filter(|(o, _)| *o == Owner::Shared);
        found.map(|(_, node)| node).collect()
    }
}

/// Where a plugin's steps go.
enum Target {
    Hooks,
    Flow(String),
    Route(String, String),
}

/// A step with what it is sorted by: stage, the source's order, then
/// the order plugins and policies came in.
struct Sorted {
    key: (crate::jump::Stage, i64, usize, usize),
    step: Step,
}

/// Two optional step conditions, both to hold.
fn both(first: &Option<String>, second: &Option<String>) -> Option<String> {
    match (first, second) {
        (Some(a), Some(b)) => Some(format!("({a}) and ({b})")),
        (a, b) => a.clone().or(b.clone()),
    }
}

/// The condition of a consumer's plugin: the app VerifyAPIKey found.
fn consumer_condition(consumer: &str) -> String {
    format!("developer.app.name = \"{consumer}\"")
}

fn owner(plugin: &Plugin) -> Owner {
    match (&plugin.scope, &plugin.consumer) {
        (Scope::Global, None) => Owner::Shared,
        (Scope::Global, Some(_)) => Owner::EveryApi,
        (Scope::Api(api), _) | (Scope::Route(api, _), _) => Owner::Api(api.clone()),
    }
}

/// Every place one plugin's steps go: a consumer's plugin that is not
/// tied to an API goes to every API's flow, after its Auth stage.
fn targets(plugin: &Plugin, apis: &[Api]) -> Vec<Target> {
    match (&plugin.scope, &plugin.consumer) {
        (Scope::Global, None) => vec![Target::Hooks],
        (Scope::Global, Some(_)) => apis.iter().map(|a| Target::Flow(a.name.clone())).collect(),
        (Scope::Api(api), _) => vec![Target::Flow(api.clone())],
        (Scope::Route(api, route), _) => vec![Target::Route(api.clone(), route.clone())],
    }
}

type Buckets = BTreeMap<(String, String, bool), Vec<Sorted>>;

fn bucket_key(target: &Target, request: bool) -> (String, String, bool) {
    match target {
        Target::Hooks => (String::new(), String::new(), request),
        Target::Flow(api) => (api.clone(), String::new(), request),
        Target::Route(api, route) => (api.clone(), route.clone(), request),
    }
}

fn fill(buckets: Buckets, placement: &mut Placement) {
    for ((api, route, request), mut steps) in buckets {
        steps.sort_by_key(|s| s.key);
        let steps: Vec<Step> = steps.into_iter().map(|s| s.step).collect();
        let sides = match (api.is_empty(), route.is_empty()) {
            (true, _) => &mut placement.hooks,
            (false, true) => &mut placement.apis.entry(api).or_default().flow,
            (false, false) => {
                let at = placement.apis.entry(api).or_default();
                at.routes.entry(route).or_default()
            }
        };
        match request {
            true => sides.request = steps,
            false => sides.response = steps,
        }
    }
}

/// Place every translated plugin's policies by its scope and stage.
pub fn place(translated: &[Translated], apis: &[Api]) -> Placement {
    let mut placement = Placement::default();
    let mut buckets = Buckets::new();
    for (index, item) in translated.iter().enumerate() {
        let condition = item.plugin.consumer.as_deref().map(consumer_condition);
        for target in targets(&item.plugin, apis) {
            for (seq, planned) in item.policies.iter().enumerate() {
                let name = planned.policy.attribute("name").unwrap_or_default();
                let step = Step {
                    name: name.to_string(),
                    condition: both(&condition, &planned.condition),
                };
                if planned.stage == crate::jump::Stage::Fault {
                    let at = match &target {
                        Target::Hooks => At::Everywhere,
                        Target::Flow(api) | Target::Route(api, _) => At::Api(api),
                    };
                    place_fault::add(at, apis, step, &mut placement);
                    continue;
                }
                let key = (planned.stage, item.plugin.order, index, seq);
                let bucket = bucket_key(&target, planned.stage.on_request());
                buckets
                    .entry(bucket)
                    .or_default()
                    .push(Sorted { key, step });
            }
        }
        let owner = owner(&item.plugin);
        let policies = item
            .policies
            .iter()
            .map(|p| (place_fault::owner(&owner, p.stage), p.policy.clone()));
        placement.policies.extend(policies);
    }
    fill(buckets, &mut placement);
    placement
}
