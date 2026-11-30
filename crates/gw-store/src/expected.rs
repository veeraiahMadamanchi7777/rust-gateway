//! The version rule every entity adapter applies before a write.

use gw_core::ports::{EntityKey, Expected, StoreError, StoreResult};

/// Checks what the writer expects against the stored version (`None`
/// when there is no record).
pub(crate) fn check(key: &EntityKey, expected: Expected, found: Option<u64>) -> StoreResult<()> {
    let holds = match expected {
        Expected::Any => true,
        Expected::Absent => found.is_none(),
        Expected::Version(version) => found == Some(version),
    };
    if holds {
        Ok(())
    } else {
        Err(conflict(key, expected, found))
    }
}

pub(crate) fn conflict(key: &EntityKey, expected: Expected, found: Option<u64>) -> StoreError {
    let expected = match expected {
        Expected::Any => "any".to_string(),
        Expected::Absent => "absent".to_string(),
        Expected::Version(version) => format!("version {version}"),
    };
    let found = match found {
        Some(version) => format!("version {version}"),
        None => "absent".to_string(),
    };
    StoreError::Conflict {
        key: key.path(),
        expected,
        found,
    }
}
