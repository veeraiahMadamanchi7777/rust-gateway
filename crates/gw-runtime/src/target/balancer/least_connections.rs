use super::{Balancer, Candidate};

/// The server with the fewest requests in flight; the first on a tie.
pub struct LeastConnections;

impl Balancer for LeastConnections {
    fn pick(&self, candidates: &[Candidate]) -> Option<usize> {
        candidates.iter().min_by_key(|c| c.active).map(|c| c.index)
    }
}
