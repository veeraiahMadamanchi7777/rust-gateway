use super::{Balancer, Candidate};
use std::sync::atomic::{AtomicU64, Ordering};

/// Servers in turn, each taking as many turns in a row as its weight.
#[derive(Default)]
pub struct Weighted {
    next: AtomicU64,
}

impl Balancer for Weighted {
    fn pick(&self, candidates: &[Candidate]) -> Option<usize> {
        let weight = |c: &Candidate| u64::from(c.weight.max(1));
        let total: u64 = candidates.iter().map(weight).sum();
        if total == 0 {
            return None;
        }
        let mut turn = self.next.fetch_add(1, Ordering::Relaxed) % total;
        for candidate in candidates {
            if turn < weight(candidate) {
                return Some(candidate.index);
            }
            turn -= weight(candidate);
        }
        None
    }
}
