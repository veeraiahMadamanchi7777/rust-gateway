use super::{Diagnostic, ValidationRule};
use crate::bundle::{Bundle, Role};
use crate::describe::describe;
use gw_core::PolicyRegistry;

/// Every policy is of a kind the gateway's policy registry can build.
/// Not among the default rules, because it needs the registry.
pub struct SupportedPolicies<'a> {
    registry: &'a PolicyRegistry,
}

impl<'a> SupportedPolicies<'a> {
    pub fn new(registry: &'a PolicyRegistry) -> Self {
        SupportedPolicies { registry }
    }
}

impl ValidationRule for SupportedPolicies<'_> {
    fn id(&self) -> &'static str {
        "supported-policies"
    }

    fn check(&self, bundle: &Bundle, out: &mut Vec<Diagnostic>) {
        for doc in bundle.documents_of(Role::Policy) {
            let kind = &doc.element.name;
            if !self.registry.supports(kind) {
                let message = format!("policy type `{kind}` is not supported by this gateway");
                out.push(Diagnostic::new(
                    self.id(),
                    doc,
                    &describe(&doc.element),
                    message,
                ));
            }
        }
    }
}
