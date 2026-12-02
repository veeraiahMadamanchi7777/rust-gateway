//! The gateway's policies, one per module, grouped by category. Each category
//! exposes `register(&mut PolicyRegistry)`.

pub mod extension;
pub mod mediation;
pub mod security;
pub mod supported;
pub mod traffic;
pub mod validation;

/// Register every policy of every category.
pub fn register_all(registry: &mut gw_core::PolicyRegistry) {
    traffic::register(registry);
    security::register(registry);
    mediation::register(registry);
    extension::register(registry);
    validation::register(registry);
}
