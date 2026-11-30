//! A load balancer's servers and their health as this instance sees it.

use super::balancer::{Balancer, Candidate};
use super::codes::CodeSet;
use super::server::TargetServer;
use std::sync::atomic::{AtomicU32, AtomicUsize, Ordering};
use std::sync::Mutex;
use std::time::{Duration, Instant};

/// Without a health monitor, a removed server is tried again after this.
const RECHECK: Duration = Duration::from_secs(300);

pub struct Member {
    pub server: TargetServer,
    pub weight: u32,
    pub fallback: bool,
    failures: AtomicU32,
    removed: Mutex<Option<Instant>>,
    active: AtomicUsize,
}

impl Member {
    pub fn new(server: TargetServer, weight: u32, fallback: bool) -> Member {
        Member {
            server,
            weight,
            fallback,
            failures: AtomicU32::new(0),
            removed: Mutex::new(None),
            active: AtomicUsize::new(0),
        }
    }

    pub fn failures(&self) -> u32 {
        self.failures.load(Ordering::Relaxed)
    }
}

pub struct Pool {
    pub members: Vec<Member>,
    pub balancer: Box<dyn Balancer>,
    /// Failures after which a server leaves the rotation; 0 means never.
    pub max_failures: u32,
    pub retry: bool,
    /// Response codes that count as a failure (`ServerUnhealthyResponse`).
    pub unhealthy: CodeSet,
    /// True when a health monitor decides when a server comes back.
    pub monitored: bool,
}

/// Counts a request as in flight until dropped.
pub struct Lease<'a>(&'a AtomicUsize);

impl Drop for Lease<'_> {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::Relaxed);
    }
}

impl Pool {
    pub fn in_rotation(&self, index: usize) -> bool {
        let member = &self.members[index];
        let removed = *member.removed.lock().unwrap();
        member.server.enabled
            && match removed {
                None => true,
                Some(at) => !self.monitored && at.elapsed() >= RECHECK,
            }
    }

    fn candidates(&self, fallback: bool, tried: &[usize]) -> Vec<Candidate> {
        let usable = |i: &usize| self.members[*i].fallback == fallback && self.in_rotation(*i);
        let indexes = (0..self.members.len()).filter(usable);
        let fresh = indexes.filter(|i| !tried.contains(i));
        let candidate = |index: usize| Candidate {
            index,
            weight: self.members[index].weight,
            active: self.members[index].active.load(Ordering::Relaxed),
        };
        fresh.map(candidate).collect()
    }

    /// The server for the next attempt, skipping those already tried for
    /// this request. The fallback server is used only once every other
    /// server is out of the rotation.
    pub fn pick(&self, tried: &[usize]) -> Option<usize> {
        let regular_left =
            (0..self.members.len()).any(|i| !self.members[i].fallback && self.in_rotation(i));
        self.balancer.pick(&self.candidates(!regular_left, tried))
    }

    pub fn lease(&self, index: usize) -> Lease<'_> {
        let active = &self.members[index].active;
        active.fetch_add(1, Ordering::Relaxed);
        Lease(active)
    }

    /// An I/O error, a timeout, an unhealthy response code or a failed
    /// health check.
    pub fn failed(&self, index: usize) {
        let member = &self.members[index];
        let failures = member.failures.fetch_add(1, Ordering::Relaxed) + 1;
        if self.max_failures > 0 && failures >= self.max_failures {
            *member.removed.lock().unwrap() = Some(Instant::now());
        }
    }

    /// Any healthy response resets the count and restores the server.
    pub fn succeeded(&self, index: usize) {
        let member = &self.members[index];
        member.failures.store(0, Ordering::Relaxed);
        *member.removed.lock().unwrap() = None;
    }
}
