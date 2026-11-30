//! One finding per policy: unsupported when the gateway has no such
//! policy or the policy refuses its configuration, partially supported
//! when the configuration holds something the policy does not read
//! (`gw_policies::supported`), supported otherwise.

use super::report::{Finding, Section, Status};
use gw_bundle::{Bundle, Document, Role};
use gw_core::PolicyRegistry;
use gw_policies::supported::unread;

fn judge(bundle: &Bundle, doc: &Document, registry: &PolicyRegistry) -> (Status, Vec<String>) {
    let kind = &doc.element.name;
    if !registry.supports(kind) {
        let note = format!("policy type `{kind}` is not supported by this gateway");
        return (Status::Unsupported, vec![note]);
    }
    let name = doc.element.attr("name").unwrap_or_default();
    let built = bundle.policies().get(name).map(|def| registry.build(def));
    if let Some(Err(refused)) = built {
        return (Status::Unsupported, vec![refused.message]);
    }
    match unread(&doc.element).unwrap_or_default() {
        ignored if ignored.is_empty() => (Status::Supported, Vec::new()),
        ignored => {
            let note = format!("not read by this gateway: {}", ignored.join(", "));
            (Status::Partial, vec![note])
        }
    }
}

pub fn findings(bundle: &Bundle, registry: &PolicyRegistry) -> Vec<Finding> {
    let policies = bundle.documents_of(Role::Policy);
    let finding = |doc: &Document| {
        let (status, notes) = judge(bundle, doc, registry);
        let name = doc.element.attr("name").unwrap_or_default().to_string();
        Finding {
            section: Section::Policies,
            label: format!("{} `{name}`", doc.element.name),
            name,
            file: doc.path.clone(),
            status,
            notes,
        }
    };
    policies.map(finding).collect()
}
