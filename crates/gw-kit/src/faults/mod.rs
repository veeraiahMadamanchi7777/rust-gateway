//! Fault catalogs: the name, code, status and message of every fault a
//! policy raises.

mod fault_spec;
mod refusal;

pub use fault_spec::{store_fault, FaultSpec};
pub use refusal::Refusal;
