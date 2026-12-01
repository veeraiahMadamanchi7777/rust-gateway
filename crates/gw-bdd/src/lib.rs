//! The shared behaviour-driven test harness (see `docs/design/BDD.md`).
//!
//! A crate's `tests/bdd.rs` calls [`run`] with its `tests/features`
//! directory. Each scenario gets a fresh [`GatewayWorld`]: the real
//! gateway wiring in-process on random ports, file stores in a temporary
//! directory, a scriptable mock backend and a clock the scenario moves.
//! The step library in [`steps`] covers bundles, consumers, the backend,
//! requests, responses, the management API, time and migration checks.

mod capture;
mod cluster;
mod conformance;
mod expand;
mod harness;
mod inline;
mod json;
mod reply;
mod reroute;
mod runner;
mod second;
pub mod steps;
mod syslog;
mod tls_fixture;
mod world;

pub use capture::CaptureLog;
pub use cluster::Cluster;
pub use conformance::{unsourced, unsourced_in};
pub use cucumber;
pub use harness::{repo_path, Running, ORG, TOKEN};
pub use inline::InlineBundle;
pub use json::{at, shown};
pub use reply::Reply;
pub use reroute::Reroute;
pub use runner::{run, KNOWN_GAP};
pub use second::Second;
pub use syslog::SyslogServer;
pub use tls_fixture::TlsFixture;
pub use world::GatewayWorld;
