//! Validation of a loaded bundle: rule objects, one per file, each
//! reporting diagnostics that name the file and the element at fault.

mod base_path;
mod diagnostic;
mod route_target_exists;
mod step_policy_exists;
mod supported_policies;
mod unique_policy_names;
mod walk;

use crate::bundle::Bundle;

pub use base_path::BasePath;
pub use diagnostic::Diagnostic;
pub use route_target_exists::RouteTargetExists;
pub use step_policy_exists::StepPolicyExists;
pub use supported_policies::SupportedPolicies;
pub use unique_policy_names::UniquePolicyNames;

/// One check run over a loaded bundle.
pub trait ValidationRule {
    /// A short stable name, shown with each diagnostic.
    fn id(&self) -> &'static str;
    fn check(&self, bundle: &Bundle, out: &mut Vec<Diagnostic>);
}

/// The rules that need nothing but the bundle.
pub fn default_rules() -> Vec<Box<dyn ValidationRule>> {
    vec![
        Box::new(StepPolicyExists),
        Box::new(RouteTargetExists),
        Box::new(BasePath),
        Box::new(UniquePolicyNames),
    ]
}

/// Run the default rules.
pub fn validate(bundle: &Bundle) -> Vec<Diagnostic> {
    validate_with(bundle, &default_rules())
}

/// Run the given rules, in order.
pub fn validate_with(bundle: &Bundle, rules: &[Box<dyn ValidationRule + '_>]) -> Vec<Diagnostic> {
    let mut found = Vec::new();
    for rule in rules {
        rule.check(bundle, &mut found);
    }
    found
}
