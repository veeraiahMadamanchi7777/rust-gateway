//! Equality of loaded bundles. `PolicyDef` belongs to `gw-core` and has no
//! `PartialEq`, so policies are compared field by field here.

use crate::model::{ApiProxy, SharedFlowBundle};
use gw_core::PolicyDef;
use std::collections::BTreeMap;

impl PartialEq for ApiProxy {
    fn eq(&self, other: &Self) -> bool {
        self.name == other.name
            && self.revision == other.revision
            && self.proxy_endpoints == other.proxy_endpoints
            && self.target_endpoints == other.target_endpoints
            && same_policies(&self.policies, &other.policies)
            && self.resources == other.resources
    }
}

impl PartialEq for SharedFlowBundle {
    fn eq(&self, other: &Self) -> bool {
        self.name == other.name
            && self.revision == other.revision
            && self.flows == other.flows
            && same_policies(&self.policies, &other.policies)
            && self.resources == other.resources
    }
}

type Policies = BTreeMap<String, PolicyDef>;

fn same_policies(a: &Policies, b: &Policies) -> bool {
    a.len() == b.len()
        && a.iter()
            .zip(b)
            .all(|(x, y)| x.0 == y.0 && same_policy(x.1, y.1))
}

fn same_policy(a: &PolicyDef, b: &PolicyDef) -> bool {
    a.kind == b.kind
        && a.name == b.name
        && a.enabled == b.enabled
        && a.continue_on_error == b.continue_on_error
        && a.config == b.config
        && a.resources == b.resources
}
