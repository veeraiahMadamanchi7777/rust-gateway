//! The routing analysis of a `DeploymentChangeReport`: which base paths
//! of a deployment change would collide with base paths already deployed
//! in the same environment group, and which traffic would move.

use serde::Serialize;

/// A base path of a deployed (or about to be deployed) proxy revision
/// (Apigee `DeploymentChangeReport.RoutingDeployment`).
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Placed {
    pub api_proxy: String,
    pub revision: String,
    pub environment: String,
    pub basepath: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RoutingChange {
    pub environment_group: String,
    pub from_deployment: Placed,
    pub to_deployment: Option<Placed>,
    pub should_sequence_rollout: bool,
    pub description: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RoutingConflict {
    pub environment_group: String,
    pub conflicting_deployment: Placed,
    pub description: String,
}

#[derive(Debug, Default)]
pub struct Routing {
    pub changes: Vec<RoutingChange>,
    pub conflicts: Vec<RoutingConflict>,
}

/// Whether `prefix` is a base path that serves requests to `path`.
fn serves(prefix: &str, path: &str) -> bool {
    let prefix = prefix.trim_end_matches('/');
    path == prefix || path.starts_with(&format!("{prefix}/")) || prefix.is_empty()
}

/// The deployment with the longest base path serving `path`, if any.
fn best<'a>(path: &str, among: impl Iterator<Item = &'a Placed>) -> Option<&'a Placed> {
    among
        .filter(|p| serves(&p.basepath, path))
        .max_by_key(|p| p.basepath.trim_end_matches('/').len())
}

fn change(group: &str, from: &Placed, to: Option<&Placed>) -> RoutingChange {
    let target = to.map_or("no deployment".to_string(), |t| {
        format!("{} revision {} ({})", t.api_proxy, t.revision, t.basepath)
    });
    RoutingChange {
        environment_group: group.to_string(),
        description: format!(
            "traffic to {} served by {} revision {} would go to {target}",
            from.basepath, from.api_proxy, from.revision
        ),
        from_deployment: from.clone(),
        to_deployment: to.cloned(),
        should_sequence_rollout: false,
    }
}

/// One environment group: `existing` is what is deployed in its
/// environments, `leaving` what the change removes and `arriving` what it
/// adds.
pub fn analyse(
    group: &str,
    existing: &[Placed],
    leaving: &[Placed],
    arriving: &[Placed],
) -> Routing {
    let staying: Vec<&Placed> = existing.iter().filter(|p| !leaving.contains(p)).collect();
    let mut routing = Routing::default();
    for new in arriving.iter().filter(|new| !leaving.contains(new)) {
        let claimed = staying.iter().find(|p| p.basepath == new.basepath);
        if let Some(owner) = claimed {
            routing.conflicts.push(RoutingConflict {
                environment_group: group.to_string(),
                conflicting_deployment: (*owner).clone(),
                description: format!(
                    "base path {} is already deployed by {} revision {} in {}",
                    new.basepath, owner.api_proxy, owner.revision, owner.environment
                ),
            });
        } else if let Some(shorter) = best(&new.basepath, staying.iter().copied()) {
            routing.changes.push(change(group, shorter, Some(new)));
        }
    }
    for old in leaving.iter().filter(|old| !arriving.contains(old)) {
        let after = staying.iter().copied().chain(arriving.iter());
        routing
            .changes
            .push(change(group, old, best(&old.basepath, after)));
    }
    routing
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(proxy: &str, rev: &str, basepath: &str) -> Placed {
        let (api_proxy, revision) = (proxy.into(), rev.into());
        let (environment, basepath) = ("test".into(), basepath.into());
        Placed {
            api_proxy,
            revision,
            environment,
            basepath,
        }
    }

    #[test]
    fn a_new_revision_of_the_same_base_path_takes_its_traffic() {
        let old = at("orders", "1", "/orders");
        let new = at("orders", "2", "/orders");
        let routing = analyse(
            "g",
            std::slice::from_ref(&old),
            std::slice::from_ref(&old),
            std::slice::from_ref(&new),
        );
        assert!(routing.conflicts.is_empty());
        assert_eq!(routing.changes.len(), 1);
        assert_eq!(routing.changes[0].to_deployment, Some(new));
    }

    #[test]
    fn a_removed_base_path_falls_back_to_a_shorter_one() {
        let root = at("root", "1", "/");
        let gone = at("orders", "1", "/orders");
        let routing = analyse("g", &[root.clone(), gone.clone()], &[gone], &[]);
        assert_eq!(routing.changes[0].to_deployment, Some(root));
    }

    #[test]
    fn a_base_path_is_not_a_prefix_of_a_longer_segment() {
        assert!(!serves("/order", "/orders"));
        assert!(serves("/orders/", "/orders/items"));
    }
}
