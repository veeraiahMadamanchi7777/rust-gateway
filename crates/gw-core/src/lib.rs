//! Shared types every other gateway crate builds on: flow variable values,
//! the generic configuration element tree, and the ports (traits) through
//! which the gateway reaches storage. This crate does no I/O.

pub mod element;
pub mod ports;
pub mod value;

pub use element::Element;
pub use value::{Value, Variables};
