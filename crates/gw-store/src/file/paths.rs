//! Maps keys to file paths that cannot leave the data directory.

use crate::escape::escape;
use gw_core::ports::{EntityKey, EntityKind, Scope, StoreError, StoreResult};
use std::path::{Path, PathBuf};

/// Most file systems limit a file name to 255 bytes.
const MAX_SEGMENT: usize = 240;

/// One path segment for `raw`, which cannot leave its directory whatever
/// the caller sent (see [`escape`]).
pub(crate) fn segment(raw: &str) -> StoreResult<String> {
    if raw.is_empty() {
        return Err(StoreError::Invalid("a name must not be empty".into()));
    }
    let out = escape(raw);
    if out.len() > MAX_SEGMENT {
        return Err(StoreError::Invalid(format!("name too long: {raw}")));
    }
    Ok(out)
}

/// The directory holding every record of one org, scope and kind. Its
/// layout follows `EntityKey::path()`.
pub(crate) fn entity_dir(
    root: &Path,
    org: &str,
    scope: &Scope,
    kind: EntityKind,
) -> StoreResult<PathBuf> {
    let mut dir = root.join("entities").join(segment(org)?);
    match scope {
        Scope::Organization => dir.push("org"),
        Scope::Environment(env) => dir.extend(["env", &segment(env)?]),
        Scope::Proxy(proxy) => dir.extend(["proxy", &segment(proxy)?]),
    }
    dir.push(format!("{kind:?}"));
    Ok(dir)
}

pub(crate) fn entity_file(root: &Path, key: &EntityKey) -> StoreResult<PathBuf> {
    let dir = entity_dir(root, &key.org, &key.scope, key.kind)?;
    Ok(dir.join(format!("{}.json", segment(&key.name)?)))
}

/// Blobs are kept flat: the whole key is one file name.
pub(crate) fn blob_file(root: &Path, key: &str) -> StoreResult<PathBuf> {
    Ok(root.join("blobs").join(segment(key)?))
}
