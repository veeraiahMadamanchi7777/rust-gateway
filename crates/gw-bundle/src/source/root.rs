use super::{BundleKind, RawBundle};
use crate::error::LoadError;
use std::collections::BTreeMap;

const KINDS: [BundleKind; 2] = [BundleKind::ApiProxy, BundleKind::SharedFlow];

/// Find the bundle inside a set of files: under `apiproxy/` or
/// `sharedflowbundle/`, or at the top when the files are the bundle root.
pub fn locate(origin: &str, files: BTreeMap<String, Vec<u8>>) -> Result<RawBundle, LoadError> {
    for kind in KINDS {
        let prefix = format!("{}/", kind.dir());
        if files.keys().any(|path| path.starts_with(&prefix)) {
            let files = files
                .into_iter()
                .filter_map(|(path, bytes)| Some((path.strip_prefix(&prefix)?.to_string(), bytes)))
                .collect();
            return Ok(RawBundle { kind, files });
        }
    }
    match kind_of_contents(&files) {
        Some(kind) => Ok(RawBundle { kind, files }),
        None => Err(LoadError::not_a_bundle(
            origin,
            "expected apiproxy/ or sharedflowbundle/, or their contents",
        )),
    }
}

/// The kind of a bundle root, judged by the directories only it has.
fn kind_of_contents(files: &BTreeMap<String, Vec<u8>>) -> Option<BundleKind> {
    let has = |dir: &str| files.keys().any(|path| path.starts_with(dir));
    if has("sharedflows/") {
        Some(BundleKind::SharedFlow)
    } else if has("proxies/") {
        Some(BundleKind::ApiProxy)
    } else {
        None
    }
}
