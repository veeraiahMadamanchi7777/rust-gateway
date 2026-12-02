//! Shared test helpers. Other crates use this as a dev-dependency:
//! - [`FakeClock`]: a `Clock` that tests set and advance,
//! - [`FakeEntities`]: an `EntityStore` without a change feed,
//! - [`TestServices`]: `gw_core::Services` on memory stores, with a
//!   scriptable [`FakeHttpClient`] and [`FakeFlowInvoker`],
//! - [`MockBackend`]: a real local HTTP server with scripted responses,
//! - [`request`]: builds a `MessageContext` for a policy test.

mod clock;
mod context;
mod entities;
mod flows;
mod http;
mod mock_backend;
mod script;
mod services;
mod test_ca;
mod tls_backend;

pub use clock::FakeClock;
pub use context::{request, ContextBuilder};
pub use entities::FakeEntities;
pub use flows::FakeFlowInvoker;
pub use http::FakeHttpClient;
pub use mock_backend::MockBackend;
pub use services::TestServices;
pub use test_ca::{self_signed, Issued, TestCa};
pub use tls_backend::{server_config, TlsBackend, TlsBackendOptions, TlsSeen};
