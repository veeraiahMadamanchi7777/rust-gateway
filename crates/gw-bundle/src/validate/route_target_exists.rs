use super::{Diagnostic, ValidationRule};
use crate::bundle::{Bundle, Role};
use crate::describe::describe;

/// Every `<RouteRule>` with a `<TargetEndpoint>` names one from `targets/`.
pub struct RouteTargetExists;

impl ValidationRule for RouteTargetExists {
    fn id(&self) -> &'static str {
        "route-target-exists"
    }

    fn check(&self, bundle: &Bundle, out: &mut Vec<Diagnostic>) {
        let Some(proxy) = bundle.as_proxy() else {
            return;
        };
        let exists = |name: &str| proxy.target_endpoints.iter().any(|t| t.name == name);
        for doc in bundle.documents_of(Role::ProxyEndpoint) {
            for rule in doc.element.children_named("RouteRule") {
                let Some(target) = rule.child_text("TargetEndpoint").filter(|t| !exists(t)) else {
                    continue;
                };
                let path = format!(
                    "{}/{}/TargetEndpoint",
                    describe(&doc.element),
                    describe(rule)
                );
                let message = format!(
                    "the route rule names target endpoint `{target}`, which is not in targets/"
                );
                out.push(Diagnostic::new(self.id(), doc, &path, message));
            }
        }
    }
}
