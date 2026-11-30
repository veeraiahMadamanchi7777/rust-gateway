use super::root::locate;
use super::{BundleSource, RawBundle};
use crate::error::LoadError;
use std::collections::BTreeMap;
use std::io::{Cursor, Read};
use std::path::Path;

/// The most a bundle may unpack to, so a hostile archive cannot fill memory.
const MAX_UNPACKED_BYTES: u64 = 64 * 1024 * 1024;

/// A bundle archive as Apigee tooling produces it: a zip with `apiproxy/`
/// or `sharedflowbundle/` at its root.
pub struct ZipSource {
    origin: String,
    bytes: Vec<u8>,
}

impl ZipSource {
    pub fn from_bytes(bytes: Vec<u8>) -> Self {
        ZipSource {
            origin: "zip archive".to_string(),
            bytes,
        }
    }

    pub fn from_path(path: impl AsRef<Path>) -> Result<Self, LoadError> {
        let origin = path.as_ref().display().to_string();
        let bytes = std::fs::read(path.as_ref()).map_err(|e| LoadError::io(&origin, e))?;
        Ok(ZipSource { origin, bytes })
    }
}

impl BundleSource for ZipSource {
    fn read(&self) -> Result<RawBundle, LoadError> {
        let failed =
            |e: zip::result::ZipError| LoadError::not_a_bundle(&self.origin, &e.to_string());
        let mut archive = zip::ZipArchive::new(Cursor::new(&self.bytes)).map_err(failed)?;
        let mut files = BTreeMap::new();
        let mut budget = MAX_UNPACKED_BYTES;
        for index in 0..archive.len() {
            let entry = archive.by_index(index).map_err(failed)?;
            if entry.is_dir() {
                continue;
            }
            let name = entry.name().map_err(failed)?.replace('\\', "/");
            let mut bytes = Vec::new();
            let read = entry.take(budget + 1).read_to_end(&mut bytes);
            let read = read.map_err(|e| LoadError::io(&self.origin, e))? as u64;
            if read > budget {
                return Err(LoadError::not_a_bundle(
                    &self.origin,
                    "archive unpacks to over 64 MB",
                ));
            }
            budget -= read;
            files.insert(name.trim_start_matches('/').to_string(), bytes);
        }
        locate(&self.origin, files)
    }
}
