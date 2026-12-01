//! Shared contracts every other gateway crate builds on: flow variable
//! values, the configuration element tree, messages, faults, the request
//! context, the `Policy` trait and its registry, and the ports (traits)
//! through which the gateway reaches storage and the network.
//! This crate does no I/O.

pub mod context;
pub mod element;
pub mod fault;
pub mod flow_signals;
pub mod headers;
pub mod message;
pub mod observer;
pub mod policy;
pub mod ports;
pub mod registry;
pub mod services;
pub mod value;
pub mod variables;

pub use context::MessageContext;
pub use element::Element;
pub use fault::Fault;
pub use flow_signals::SKIP_TO_RESPONSE;
pub use headers::Headers;
pub use message::Message;
pub use observer::FlowObserver;
pub use policy::{ConfigError, Policy, PolicyDef, PolicyFactory};
pub use registry::PolicyRegistry;
pub use services::Services;
pub use value::{Value, Variables};
