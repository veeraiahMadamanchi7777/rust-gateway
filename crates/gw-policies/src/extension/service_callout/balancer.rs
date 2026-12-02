//! `<LoadBalancer>` inside a ServiceCallout: the named target servers of
//! the environment, in the order to try them for one call.

use gw_core::ConfigError;
use gw_core::Services;
use gw_domain::balancer::{self as algorithms, Candidate};
use gw_domain::TargetServer;
use gw_kit::ElementReader;
use std::sync::atomic::{AtomicU32, AtomicUsize, Ordering};
use tokio::sync::OnceCell;

struct Member {
    name: String,
    weight: usize,
    fallback: bool,
    enabled: bool,
    failures: AtomicU32,
    active: AtomicUsize,
}

pub struct Balancer {
    members: Vec<Member>,
    /// The algorithm target endpoints use too; it makes the first choice.
    algorithm: Box<dyn algorithms::Balancer>,
    /// LeastConnections: retries go to the idlest of the others first.
    least: bool,
    /// Failures after which a server leaves the rotation; 0 means never.
    max_failures: u32,
    retry: bool,
    /// The servers' records, read from the store on the first call. A
    /// change to a target server rebuilds the deployment and this policy.
    records: OnceCell<Vec<TargetServer>>,
}

fn algorithm(
    load_balancer: ElementReader<'_>,
) -> Result<Box<dyn algorithms::Balancer>, ConfigError> {
    let name = load_balancer.text("Algorithm").unwrap_or("RoundRobin");
    algorithms::for_algorithm(Some(name)).map_err(|_| {
        let problem = format!("`{name}` is not RoundRobin, Weighted or LeastConnections");
        load_balancer.error("Algorithm", &problem)
    })
}

fn member(server: ElementReader<'_>) -> Result<Member, ConfigError> {
    let name = server.attr("name").filter(|n| !n.is_empty());
    let name = name.ok_or_else(|| server.error("Server", "needs a `name` attribute"))?;
    let weight = server.integer("Weight")?.unwrap_or(1).max(1);
    Ok(Member {
        name: name.to_string(),
        weight: weight as usize,
        fallback: server.bool("IsFallback", false)?,
        enabled: server.bool("IsEnabled", true)?,
        failures: AtomicU32::new(0),
        active: AtomicUsize::new(0),
    })
}

impl Balancer {
    pub fn parse(load_balancer: ElementReader<'_>) -> Result<Self, ConfigError> {
        let members: Result<Vec<_>, _> = load_balancer.children("Server").map(member).collect();
        let members = members?;
        if members.is_empty() {
            return Err(load_balancer.error("Server", "is required, at least once"));
        }
        let max_failures = load_balancer.integer("MaxFailures")?.unwrap_or(0);
        Ok(Balancer {
            members,
            algorithm: algorithm(load_balancer)?,
            least: load_balancer.text("Algorithm") == Some("LeastConnections"),
            max_failures: max_failures.max(0) as u32,
            retry: load_balancer.bool("RetryEnabled", true)?,
            records: OnceCell::new(),
        })
    }

    async fn records(&self, services: &Services) -> Result<&[TargetServer], String> {
        let load = || async {
            let mut records = Vec::new();
            for member in &self.members {
                records.push(TargetServer::load(services, &member.name).await?);
            }
            Ok::<_, String>(records)
        };
        self.records.get_or_try_init(load).await.map(Vec::as_slice)
    }

    fn in_rotation(&self, index: usize, records: &[TargetServer]) -> bool {
        let member = &self.members[index];
        let failed_out =
            self.max_failures > 0 && member.failures.load(Ordering::Relaxed) >= self.max_failures;
        member.enabled && records[index].enabled && !failed_out
    }

    /// The first choice by the algorithm, then the others for retries:
    /// in list order from the one after it (the idlest first under
    /// LeastConnections).
    fn order(&self, usable: Vec<usize>) -> Vec<usize> {
        let active = |i: usize| self.members[i].active.load(Ordering::Relaxed);
        let candidates: Vec<Candidate> = usable
            .iter()
            .map(|&index| Candidate {
                index,
                weight: self.members[index].weight as u32,
                active: active(index),
            })
            .collect();
        let first = self.algorithm.pick(&candidates).unwrap_or(usable[0]);
        let mut order = usable;
        let at = order.iter().position(|i| *i == first).unwrap_or(0);
        order.rotate_left(at);
        if self.least {
            order[1..].sort_by_key(|i| active(*i));
        }
        order
    }

    /// `(member, server)` for each attempt of one call, in order. The
    /// fallback server is used only when no other is in the rotation.
    pub async fn attempts<'a>(
        &'a self,
        services: &Services,
    ) -> Result<Vec<(usize, &'a TargetServer)>, String> {
        let records = self.records(services).await?;
        let usable = |fallback: bool| -> Vec<usize> {
            let all = 0..self.members.len();
            all.filter(|i| self.members[*i].fallback == fallback && self.in_rotation(*i, records))
                .collect()
        };
        let mut candidates = usable(false);
        if candidates.is_empty() {
            candidates = usable(true);
        }
        if candidates.is_empty() {
            return Err("no target server is available".to_string());
        }
        let mut order = self.order(candidates);
        if !self.retry {
            order.truncate(1);
        }
        Ok(order.into_iter().map(|i| (i, &records[i])).collect())
    }

    /// Count a call as in flight until `finished`.
    pub fn started(&self, index: usize) {
        self.members[index].active.fetch_add(1, Ordering::Relaxed);
    }

    /// A reply resets the failure count; an I/O error adds to it.
    pub fn finished(&self, index: usize, reached: bool) {
        let member = &self.members[index];
        member.active.fetch_sub(1, Ordering::Relaxed);
        match reached {
            true => member.failures.store(0, Ordering::Relaxed),
            false => drop(member.failures.fetch_add(1, Ordering::Relaxed)),
        }
    }
}
