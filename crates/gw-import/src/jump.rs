//! A jump translates one source plugin into Apigee policies. It is a
//! plain function: it reads the plugin's configuration through
//! [`Fields`] and says what to add through [`Out`]. Everything else
//! (names, placement, order, the report) is the core's job.
//!
//! ```ignore
//! pub fn jump(cfg: &mut Fields, out: &mut Out) -> Result<(), Skip> {
//!     let rate = cfg.int("second").ok_or(Skip::because("no rate"))?;
//!     out.policy(Stage::Traffic, "SpikeArrest", |p| {
//!         p.child("Rate").text(format!("{rate}ps"));
//!     });
//!     Ok(())
//! }
//! ```

use crate::fields::Fields;
use crate::out::Out;

/// One plugin's translation.
pub type Jump = fn(&mut Fields, &mut Out) -> Result<(), Skip>;

/// When a policy runs, whatever the plugin's scope: steps are sorted by
/// stage, then by the source's own order (Kong's plugin priority).
/// Request-side stages run before the target, the others after it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Stage {
    /// Identify or refuse the caller (and answer CORS preflights, which
    /// Kong does before authentication).
    Auth,
    /// Rate limits and quotas.
    Traffic,
    /// Change the request.
    Request,
    /// Change the response.
    Response,
    /// Log after the response.
    Log,
    /// Answer a fault: the step runs in the API's DefaultFaultRule (give
    /// it a condition with `Out::policy_if`).
    Fault,
}

impl Stage {
    pub fn on_request(self) -> bool {
        matches!(self, Stage::Auth | Stage::Traffic | Stage::Request)
    }
}

/// A jump that cannot honour its configuration: the plugin is "not
/// translated" with this reason and nothing it added is kept.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Skip(pub String);

impl Skip {
    pub fn because(reason: impl Into<String>) -> Skip {
        Skip(reason.into())
    }
}

/// The jumps of one source, by plugin name.
#[derive(Debug, Clone)]
pub struct Registry {
    source: &'static str,
    jumps: Vec<(&'static str, Jump)>,
}

impl Registry {
    /// An empty registry for `source` (`kong`), the prefix of its
    /// scenario tags (`@jump-kong-cors`).
    pub fn new(source: &'static str) -> Registry {
        Registry {
            source,
            jumps: Vec::new(),
        }
    }

    /// The registry line of a jump.
    pub fn add(mut self, plugin: &'static str, jump: Jump) -> Registry {
        self.jumps.push((plugin, jump));
        self
    }

    pub fn get(&self, plugin: &str) -> Option<Jump> {
        let found = self.jumps.iter().find(|(name, _)| *name == plugin);
        found.map(|(_, jump)| *jump)
    }

    pub fn source(&self) -> &'static str {
        self.source
    }

    /// The plugin names that have a jump.
    pub fn names(&self) -> Vec<&'static str> {
        self.jumps.iter().map(|(name, _)| *name).collect()
    }
}
