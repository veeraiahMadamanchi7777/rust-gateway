//! Load-balancing algorithms: one strategy per file behind one trait, used by
//! target endpoints and by ServiceCallout's `<LoadBalancer>`.

mod least_connections;
mod round_robin;
mod weighted;

pub use least_connections::LeastConnections;
pub use round_robin::RoundRobin;
pub use weighted::Weighted;

/// A server the balancer may choose right now.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Candidate {
    /// The server's position in the load balancer's list.
    pub index: usize,
    pub weight: u32,
    /// Requests in flight to this server.
    pub active: usize,
}

pub trait Balancer: Send + Sync {
    /// The `index` of the chosen candidate, or `None` when there are none.
    fn pick(&self, candidates: &[Candidate]) -> Option<usize>;
}

/// The strategy for an `<Algorithm>` value; RoundRobin when absent.
pub fn for_algorithm(name: Option<&str>) -> Result<Box<dyn Balancer>, String> {
    match name.unwrap_or("RoundRobin") {
        "RoundRobin" => Ok(Box::new(RoundRobin::default())),
        "Weighted" => Ok(Box::new(Weighted::default())),
        "LeastConnections" => Ok(Box::new(LeastConnections)),
        other => Err(format!("unknown load balancer algorithm `{other}`")),
    }
}
