//! The variables Apigee's variables reference marks "Read only" among
//! those the gateway sets, and the error a bundle gets for writing one.

use std::fmt;

/// Read-only names the gateway sets.
const NAMES: [&str; 15] = [
    "organization.name",
    "environment.name",
    "apiproxy.name",
    "apiproxy.revision",
    "apiproxy.basepath",
    "proxy.name",
    "proxy.basepath",
    "proxy.pathsuffix",
    "proxy.url",
    "proxy.client.ip",
    "messageid",
    "target.name",
    "current.flow.name",
    "current.flow.description",
    crate::flow_signals::SKIP_TO_RESPONSE,
];

/// Families that are read only as a whole.
const PREFIXES: [&str; 3] = ["client.", "system.", "gateway."];

/// True for a variable no policy configured by a bundle may set or remove.
pub fn is_read_only(name: &str) -> bool {
    NAMES.contains(&name) || PREFIXES.iter().any(|prefix| name.starts_with(prefix))
}

/// A bundle tried to set or remove a read-only variable.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReadOnlyVariable(pub String);

impl fmt::Display for ReadOnlyVariable {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "the variable {} is read only", self.0)
    }
}

impl std::error::Error for ReadOnlyVariable {}
