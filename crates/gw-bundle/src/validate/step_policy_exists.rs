use super::walk::walk;
use super::{Diagnostic, ValidationRule};
use crate::bundle::{Bundle, Role};

/// Every `<Step>` names a policy that is in `policies/`.
pub struct StepPolicyExists;

impl ValidationRule for StepPolicyExists {
    fn id(&self) -> &'static str {
        "step-policy-exists"
    }

    fn check(&self, bundle: &Bundle, out: &mut Vec<Diagnostic>) {
        let policies = bundle.policies();
        let flows = [Role::ProxyEndpoint, Role::TargetEndpoint, Role::SharedFlow];
        for doc in bundle
            .documents
            .iter()
            .filter(|doc| flows.contains(&doc.role))
        {
            walk(&doc.element, &mut |path, el| {
                let Some(name) = el.child_text("Name").filter(|_| el.name == "Step") else {
                    return;
                };
                if !policies.contains_key(name) {
                    let message =
                        format!("the step names policy `{name}`, which is not in policies/");
                    out.push(Diagnostic::new(self.id(), doc, path, message));
                }
            });
        }
    }
}
