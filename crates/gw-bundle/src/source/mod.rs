//! Strategies that fetch the files of a bundle: from a directory, from a
//! zip archive, or from memory.

mod dir;
mod memory;
mod pack;
mod root;
mod zip;

use crate::error::LoadError;
use std::collections::BTreeMap;
use std::path::Path;

pub use self::zip::ZipSource;
pub use dir::DirSource;
pub use memory::MemorySource;
pub use pack::{zip_bundle, zip_directory};

/// Which of Apigee's two bundle layouts a bundle follows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BundleKind {
    ApiProxy,
    SharedFlow,
}

impl BundleKind {
    /// The name of the bundle's root directory.
    pub fn dir(self) -> &'static str {
        match self {
            BundleKind::ApiProxy => "apiproxy",
            BundleKind::SharedFlow => "sharedflowbundle",
        }
    }
}

/// The files of a bundle, by `/`-separated path below its root directory,
/// such as `proxies/default.xml`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RawBundle {
    pub kind: BundleKind,
    pub files: BTreeMap<String, Vec<u8>>,
}

/// Somewhere a bundle's files can be read from.
pub trait BundleSource {
    fn read(&self) -> Result<RawBundle, LoadError>;
}

/// The source for a path: a directory, or a zip archive file.
pub fn source_for(path: impl AsRef<Path>) -> Result<Box<dyn BundleSource>, LoadError> {
    let path = path.as_ref();
    let meta = std::fs::metadata(path).map_err(|e| LoadError::io(path.display(), e))?;
    if meta.is_dir() {
        Ok(Box::new(DirSource::new(path)))
    } else {
        Ok(Box::new(ZipSource::from_path(path)?))
    }
}
