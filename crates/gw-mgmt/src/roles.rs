//! The roles a management token may have, and what each allows. A first
//! step toward role-based access (gateway-only; Apigee uses Cloud IAM).
//!
//! | Role        | May                                                        |
//! |-------------|------------------------------------------------------------|
//! | `read-only` | every `GET`, except on the tokens themselves                |
//! | `deployer`  | the same, plus import and delete API proxies and shared     |
//! |             | flows and their revisions, deploy and undeploy             |
//! | `admin`     | everything                                                 |

use axum::http::Method;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    ReadOnly,
    Deployer,
    Admin,
}

impl Role {
    pub fn parse(name: &str) -> Option<Role> {
        match name {
            "read-only" => Some(Role::ReadOnly),
            "deployer" => Some(Role::Deployer),
            "admin" => Some(Role::Admin),
            _ => None,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Role::ReadOnly => "read-only",
            Role::Deployer => "deployer",
            Role::Admin => "admin",
        }
    }

    /// Whether the role may make this request. `path` is the full
    /// request path, `/v1/organizations/{org}/...`.
    pub fn allows(self, method: &Method, path: &str) -> bool {
        let mut segments = path.trim_matches('/').split('/').skip(3);
        let rest: Vec<&str> = segments.by_ref().collect();
        let tokens = rest.first() == Some(&"gatewaytokens");
        match self {
            Role::Admin => true,
            _ if tokens => false,
            _ if method == Method::GET => true,
            Role::Deployer => deploys(&rest),
            Role::ReadOnly => false,
        }
    }
}

fn is_bundle(collection: &str) -> bool {
    matches!(collection, "apis" | "sharedflows")
}

/// A write a deployer makes: under `apis` or `sharedflows` (but not a
/// proxy's key value maps), or a deployment in an environment.
fn deploys(rest: &[&str]) -> bool {
    match rest {
        [collection, tail @ ..] if is_bundle(collection) => !tail.contains(&"keyvaluemaps"),
        ["environments", _, collection, _, "revisions", _, "deployments"] => is_bundle(collection),
        _ => false,
    }
}
