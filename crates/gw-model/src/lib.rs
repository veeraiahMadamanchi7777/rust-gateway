//! Configuration model for the gateway: the API proxy bundle structure, the
//! condition language, message templates and flow variable values.
//!
//! This crate does no I/O. Loaders live in `gw-config`.

pub mod condition;
pub mod element;
pub mod template;
pub mod value;

pub use condition::Condition;
pub use element::Element;
pub use template::Template;
pub use value::{Value, Variables};
