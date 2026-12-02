//! Where `Stage::Fault` policies go: the DefaultFaultRule of the API's
//! proxy endpoints, in the order they were translated, each step with its
//! own condition. A global plugin's go to every API, since a shared flow
//! has no fault rules.

use crate::jump::Stage;
use crate::model::Api;
use crate::place::{Owner, Placement, Step};

/// Where a plugin's steps go, as `place` sees it.
pub(crate) enum At<'a> {
    Everywhere,
    Api(&'a str),
}

/// Add a fault step for one target of a plugin.
pub(crate) fn add(at: At, apis: &[Api], step: Step, placement: &mut Placement) {
    let names: Vec<&str> = match at {
        At::Everywhere => apis.iter().map(|a| a.name.as_str()).collect(),
        At::Api(api) => vec![api],
    };
    for name in names {
        let steps = placement.apis.entry(name.to_string()).or_default();
        steps.fault.push(step.clone());
    }
}

/// The bundle a policy goes to: a global plugin's fault policies go to
/// every API.
pub(crate) fn owner(owner: &Owner, stage: Stage) -> Owner {
    match (owner, stage) {
        (Owner::Shared, Stage::Fault) => Owner::EveryApi,
        (other, _) => other.clone(),
    }
}
