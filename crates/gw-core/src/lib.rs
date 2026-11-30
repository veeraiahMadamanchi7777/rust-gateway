//! Shared types every other gateway crate builds on: flow variable values
//! and the generic configuration element tree. This crate does no I/O.

pub mod element;
pub mod value;

pub use element::Element;
pub use value::{Value, Variables};
