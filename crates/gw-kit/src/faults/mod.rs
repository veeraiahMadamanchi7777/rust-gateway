//! Fault catalogs: the name, code, status and message of every fault a
//! policy raises, and the signals a policy gives the flow.

mod fault_spec;
mod flow_signals;

pub use fault_spec::{store_fault, FaultSpec};
pub use flow_signals::SKIP_TO_RESPONSE;
