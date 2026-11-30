//! The gateway's policies, one per file, grouped by category. Each category
//! exposes `register(&mut PolicyRegistry)`.

pub mod extension;
pub mod mediation;
