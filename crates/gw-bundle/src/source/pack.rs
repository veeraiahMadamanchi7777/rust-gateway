//! Packs a bundle into the zip archive Apigee tooling uploads: the files
//! under `apiproxy/` or `sharedflowbundle/` at the archive root.

use super::{BundleSource, DirSource, RawBundle};
use crate::error::LoadError;
use std::io::{Cursor, Write};
use std::path::Path;
use zip::write::SimpleFileOptions;

/// Zip a bundle directory (the bundle root, or a directory holding it).
pub fn zip_directory(path: impl AsRef<Path>) -> Result<Vec<u8>, LoadError> {
    let raw = DirSource::new(path.as_ref()).read()?;
    zip_bundle(&raw).map_err(|e| LoadError::io(path.as_ref().display(), e))
}

/// Zip bundle files that are already in memory.
pub fn zip_bundle(raw: &RawBundle) -> Result<Vec<u8>, zip::result::ZipError> {
    let mut writer = zip::ZipWriter::new(Cursor::new(Vec::new()));
    let options = SimpleFileOptions::default();
    for (path, bytes) in &raw.files {
        writer.start_file(format!("{}/{path}", raw.kind.dir()), options)?;
        writer.write_all(bytes)?;
    }
    Ok(writer.finish()?.into_inner())
}
