use super::root::locate;
use super::{BundleKind, BundleSource, RawBundle};
use crate::error::LoadError;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

/// A bundle on disk. The path is the bundle root, or a directory that
/// contains `apiproxy/` or `sharedflowbundle/`.
pub struct DirSource {
    path: PathBuf,
}

impl DirSource {
    pub fn new(path: impl Into<PathBuf>) -> Self {
        DirSource { path: path.into() }
    }
}

impl BundleSource for DirSource {
    fn read(&self) -> Result<RawBundle, LoadError> {
        let origin = self.path.display().to_string();
        for kind in [BundleKind::ApiProxy, BundleKind::SharedFlow] {
            let root = self.path.join(kind.dir());
            if root.is_dir() {
                return Ok(RawBundle {
                    kind,
                    files: read_tree(&root)?,
                });
            }
        }
        let files = read_tree(&self.path)?;
        match self.path.file_name().and_then(|name| name.to_str()) {
            Some("apiproxy") => Ok(RawBundle {
                kind: BundleKind::ApiProxy,
                files,
            }),
            Some("sharedflowbundle") => Ok(RawBundle {
                kind: BundleKind::SharedFlow,
                files,
            }),
            _ => locate(&origin, files),
        }
    }
}

fn read_tree(root: &Path) -> Result<BTreeMap<String, Vec<u8>>, LoadError> {
    let mut files = BTreeMap::new();
    read_dir(root, "", &mut files)?;
    Ok(files)
}

fn read_dir(
    dir: &Path,
    prefix: &str,
    files: &mut BTreeMap<String, Vec<u8>>,
) -> Result<(), LoadError> {
    let failed = |e: std::io::Error| LoadError::io(dir.display(), e);
    for entry in fs::read_dir(dir).map_err(failed)? {
        let entry = entry.map_err(failed)?;
        let name = entry.file_name().to_string_lossy().into_owned();
        let path = entry.path();
        if path.is_dir() {
            read_dir(&path, &format!("{prefix}{name}/"), files)?;
        } else {
            let bytes = fs::read(&path).map_err(|e| LoadError::io(path.display(), e))?;
            files.insert(format!("{prefix}{name}"), bytes);
        }
    }
    Ok(())
}
