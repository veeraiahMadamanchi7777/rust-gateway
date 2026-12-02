//! What a jump adds: policies by stage and kind, differences to report,
//! and configuration records. The core names the policies (unique and
//! readable: `VerifyAPIKey-orders`, `Quota-orders-get-item`), writes the
//! policy element around what the jump builds, and places it.

use crate::emit::config::Record;
use crate::jump::Stage;
use crate::node::{leaf, Node};
use std::collections::BTreeSet;

/// A policy a jump asked for, before placement.
#[derive(Debug, Clone)]
pub struct Planned {
    pub stage: Stage,
    pub policy: Node,
    /// A step condition of the jump's own, such as which header is set.
    pub condition: Option<String>,
}

/// The policy just added: its name, and a step condition if it needs one.
pub struct PolicyRef<'p>(&'p mut Planned);

impl PolicyRef<'_> {
    /// The policy's name, for a later policy that reads its variables.
    pub fn name(&self) -> &str {
        self.0.policy.attribute("name").unwrap_or_default()
    }

    /// Run the policy only when `condition` holds.
    pub fn when(self, condition: impl Into<String>) -> Self {
        self.0.condition = Some(condition.into());
        self
    }
}

/// The jump's side of one plugin's translation.
pub struct Out<'a> {
    suffix: String,
    taken: &'a BTreeSet<String>,
    policies: Vec<Planned>,
    approximations: Vec<String>,
    records: Vec<Record>,
}

/// What a jump added, once it returned.
pub(crate) struct Added {
    pub policies: Vec<Planned>,
    pub approximations: Vec<String>,
    pub records: Vec<Record>,
}

fn clean(text: &str) -> String {
    let keep = |c: char| c.is_ascii_alphanumeric() || c == '_' || c == '-';
    text.chars()
        .map(|c| if keep(c) { c } else { '-' })
        .collect()
}

impl<'a> Out<'a> {
    /// `suffix` names where the plugin applies (`orders`, `global`);
    /// `taken` holds the policy names already given.
    pub(crate) fn new(suffix: &str, taken: &'a BTreeSet<String>) -> Out<'a> {
        Out {
            suffix: clean(suffix),
            taken,
            policies: Vec::new(),
            approximations: Vec::new(),
            records: Vec::new(),
        }
    }

    fn unique(&self, kind: &str) -> String {
        let base = format!("{kind}-{}", self.suffix);
        let used = |name: &String| {
            self.taken.contains(name)
                || self
                    .policies
                    .iter()
                    .any(|p| p.policy.attribute("name") == Some(name))
        };
        let mut name = base.clone();
        let mut n = 1;
        while used(&name) {
            n += 1;
            name = format!("{base}-{n}");
        }
        name
    }

    /// Add a policy of `kind` (`VerifyAPIKey`) at `stage`; `build` fills
    /// in its configuration. The result gives the policy's name and can
    /// add a step condition: `out.policy(..).when("request.header.x != null")`.
    pub fn policy(
        &mut self,
        stage: Stage,
        kind: &str,
        build: impl FnOnce(&mut Node),
    ) -> PolicyRef<'_> {
        let name = self.unique(kind);
        let mut policy = Node::new(kind);
        policy
            .attr("continueOnError", "false")
            .attr("enabled", "true")
            .attr("name", &name);
        policy.push(leaf("DisplayName", &name));
        build(&mut policy);
        self.policies.push(Planned {
            stage,
            policy,
            condition: None,
        });
        PolicyRef(self.policies.last_mut().expect("just pushed"))
    }

    /// As [`Out::policy`], with a condition on the step; gives the name.
    pub fn policy_if(
        &mut self,
        stage: Stage,
        kind: &str,
        condition: impl Into<String>,
        build: impl FnOnce(&mut Node),
    ) -> String {
        let added = self.policy(stage, kind, build).when(condition);
        added.name().to_string()
    }

    /// The translation differs from the source in this way; the plugin is
    /// then listed as approximated, with this sentence.
    pub fn approximated(&mut self, text: impl Into<String>) {
        self.approximations.push(text.into());
    }

    /// A configuration record (a key value map, an API product) for the
    /// files `apply` reads.
    pub fn config(&mut self, record: Record) {
        self.records.push(record);
    }

    pub(crate) fn finish(self) -> Added {
        Added {
            policies: self.policies,
            approximations: self.approximations,
            records: self.records,
        }
    }
}
