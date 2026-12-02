//! The MuleSoft jumps: one file per policy, one line each in the list
//! below, keyed by the policy's name without Flex's `-flex` ending (the
//! API Manager asset id). Flex and API Manager write the same policy's
//! configuration alike; where they differ, the reader maps the keys, not
//! the jump. A registered jump needs a scenario tagged
//! `@jump-mulesoft-<policy>` (`tests/mulesoft_jumps.rs`).

use crate::jump::Registry;

/// `"policy" => module`: declares the module and registers its `jump`.
macro_rules! jumps {
    ($($policy:literal => $module:ident),* $(,)?) => {
        $(mod $module;)*

        /// Every MuleSoft jump, by policy name.
        pub fn registry() -> Registry {
            Registry::new("mulesoft")$(.add($policy, $module::jump))*
        }
    };
}

jumps! {}
