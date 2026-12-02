//! The MuleSoft policies that are named and not translated, with the
//! reason and what to do by hand. A policy with no jump that is not in
//! this list is taken for a custom policy.

use super::jumps;
use super::policies::Raw;

const CUSTOM: &str = "a custom policy (Mule XML or Flex WebAssembly) is not translated; \
                      rewrite what it does by hand, usually as a JavaScript policy";

const NOT_TRANSLATED: &[(&str, &str)] = &[];

/// Why the policy is not translated, if it is not.
pub fn refusal(raw: &Raw) -> Option<String> {
    let known = NOT_TRANSLATED.iter().find(|(name, _)| *name == raw.short());
    if let Some((_, reason)) = known {
        return Some(reason.to_string());
    }
    let jump = jumps::registry().get(raw.short());
    (raw.custom || jump.is_none()).then(|| CUSTOM.to_string())
}
