//! Where translated policies run: the plugin's scope and the policy's
//! stage decide the flow and the step order. One table, used by every
//! kit; a jump never says where.

use crate::node::Node;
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
