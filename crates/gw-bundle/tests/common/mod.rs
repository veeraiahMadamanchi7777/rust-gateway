#![allow(dead_code)]
use gw_bundle::{BundleSource, DirSource, MemorySource, RawBundle};
use std::path::PathBuf;

pub fn example(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../examples")
        .join(name)
}

/// The files of an example bundle, ready to be changed by a test.
pub fn raw(name: &str) -> RawBundle {
    DirSource::new(example(name)).read().expect("example reads")
}

pub fn memory(raw: RawBundle) -> MemorySource {
    MemorySource::new(raw.kind, raw.files)
}

/// Replace `from` with `to` in one file, failing when `from` is absent.
pub fn edit(raw: &mut RawBundle, file: &str, from: &str, to: &str) {
    let text = String::from_utf8(raw.files[file].clone()).unwrap();
    assert!(text.contains(from), "{file} does not contain {from}");
    raw.files
        .insert(file.to_string(), text.replace(from, to).into_bytes());
}

/// A fresh, empty directory under the target directory.
pub fn scratch(name: &str) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}
