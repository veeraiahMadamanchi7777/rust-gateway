use super::{BundleKind, BundleSource, RawBundle};
use crate::error::LoadError;
use std::collections::BTreeMap;

/// A bundle already held in memory, by path below the bundle root.
pub struct MemorySource(RawBundle);

impl MemorySource {
    pub fn new(kind: BundleKind, files: BTreeMap<String, Vec<u8>>) -> Self {
        MemorySource(RawBundle { kind, files })
    }
}

impl BundleSource for MemorySource {
    fn read(&self) -> Result<RawBundle, LoadError> {
        Ok(self.0.clone())
    }
}
