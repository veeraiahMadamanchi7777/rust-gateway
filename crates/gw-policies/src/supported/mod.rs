//! What each policy reads from its configuration, in one place, so a
//! bundle can be checked for elements and attributes this gateway would
//! not act on (`rust-gateway migrate-check`, `validate`; see
//! `docs/design/MIGRATION.md`). One table per category.
//!
//! An entry is matched by element name anywhere under the policy root:
//! - `"Rate"`: an element the policy reads,
//! - `"Rate@ref"`: an attribute it reads on that element,
//! - `"@type"`: an attribute it reads on the policy's root element,
//! - `"Payload/*"`: an element whose content belongs to the user and is
//!   not checked further.
//!
//! An entry written as a path from the policy root (`"Syslog/SSLInfo/KeyStore"`,
//! `"Syslog/Message@contentType"`, `"Set/Payload/*"`) matches only there.
//!
//! When a policy starts reading something, add it here in the same
//! change. `tests/supported.rs` fails for a registered policy with no
//! entry.

mod extension;
mod jwt;
mod mediation;
mod oauth;
mod security;
mod service_callout;
mod traffic;
mod validation;
mod xml_security;

use gw_core::Element;

pub struct PolicySupport {
    /// The policy's root element name, as registered.
    pub kind: &'static str,
    pub reads: &'static [&'static str],
}

/// Accepted on every policy.
pub const COMMON: &[&str] = &[
    "@name",
    "@enabled",
    "@continueOnError",
    "@async",
    "DisplayName",
    "Description",
];

/// Written empty into every policy by Apigee's tooling; an empty one
/// configures nothing, so it is not reported.
const EMPTY_OK: &[&str] = &["Properties", "FaultRules"];

fn is_empty_filler(element: &Element) -> bool {
    let empty = element.children.is_empty() && element.text.is_empty();
    empty && element.attrs.is_empty() && EMPTY_OK.contains(&element.name.as_str())
}

/// The entry of a policy kind, if it has one.
pub fn of(kind: &str) -> Option<&'static PolicySupport> {
    let tables = [
        traffic::POLICIES,
        security::POLICIES,
        jwt::POLICIES,
        oauth::POLICIES,
        mediation::POLICIES,
        extension::POLICIES,
        xml_security::POLICIES,
        validation::POLICIES,
    ];
    tables.into_iter().flatten().find(|p| p.kind == kind)
}

struct Walk<'a> {
    reads: &'a [&'static str],
    found: Vec<String>,
}

impl Walk<'_> {
    fn knows(&self, entry: &str) -> bool {
        self.reads.contains(&entry) || COMMON.contains(&entry)
    }

    /// Known by its name, or by its path from the policy root.
    fn knows_either(&self, (name, relative): (&str, &str), suffix: &str) -> bool {
        self.knows(&format!("{name}{suffix}")) || self.knows(&format!("{relative}{suffix}"))
    }

    /// `owner` is the element's name and its path from the policy root
    /// (both empty for the root itself).
    fn attrs(&mut self, element: &Element, owner: (&str, &str), path: &str) {
        for (attr, _) in &element.attrs {
            let namespace = attr == "xmlns" || attr.starts_with("xmlns:");
            if !namespace && !self.knows_either(owner, &format!("@{attr}")) {
                self.found.push(format!("{path}@{attr}"));
            }
        }
    }

    fn children(&mut self, parent: &Element, (path, relative): (&str, &str)) {
        for child in parent.children.iter().filter(|c| !is_empty_filler(c)) {
            let here = format!("{path}/{}", child.name);
            let rel = match relative {
                "" => child.name.clone(),
                _ => format!("{relative}/{}", child.name),
            };
            let names = (child.name.as_str(), rel.as_str());
            let open = self.knows_either(names, "/*");
            if !open && !self.knows_either(names, "") {
                self.found.push(here);
                continue;
            }
            self.attrs(child, names, &here);
            if !open {
                self.children(child, (&here, &rel));
            }
        }
    }
}

/// The elements and attributes under `root` that are not among `reads`,
/// as paths such as `Quota/Distributed` or `Quota/Allow@unit`. Also used
/// for endpoints, with the tables of what the loader and runtime read.
pub fn unread_in(root: &Element, reads: &[&'static str]) -> Vec<String> {
    let mut walk = Walk {
        reads,
        found: Vec::new(),
    };
    walk.attrs(root, ("", ""), &root.name);
    walk.children(root, (&root.name, ""));
    walk.found
}

/// What a policy's configuration holds that the policy does not read.
/// `None` when the kind has no entry.
pub fn unread(config: &Element) -> Option<Vec<String>> {
    of(&config.name).map(|support| unread_in(config, support.reads))
}
