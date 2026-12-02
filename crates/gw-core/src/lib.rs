//! Shared contracts every other gateway crate builds on: flow variable
//! values, the configuration element tree, messages, faults, the request
//! context, the `Policy` trait and its registry, and the ports (traits)
//! through which the gateway reaches storage and the network.
//! This crate does no I/O.

pub mod context;
mod context_variables;
pub mod deploy_context;
pub mod element;
pub mod fault;
pub mod headers;
pub mod local_state;
pub mod message;
pub mod message_parts;
pub mod observer;
pub mod policy;
pub mod ports;
pub mod read_only;
pub mod registry;
pub mod request_info;
pub mod services;
pub mod url_code;
pub mod value;
pub mod variables;

pub use context::MessageContext;
pub use deploy_context::DeployContext;
pub use element::Element;
pub use fault::Fault;
pub use headers::Headers;
pub use local_state::LocalState;
pub use message::Message;
pub use observer::FlowObserver;
pub use policy::{ConfigError, Deployed, Policy, PolicyDef, PolicyFactory};
pub use read_only::SKIP_TO_RESPONSE;
pub use read_only::{is_read_only, ReadOnlyVariable};
pub use registry::{DeployedPolicyFactory, PolicyRegistry, ResponseFinalizer};
pub use request_info::{FlowStage, RequestInfo};
pub use services::Services;
pub use value::{Value, Variables};
