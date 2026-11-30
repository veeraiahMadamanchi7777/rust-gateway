use crate::error::LoadError;
use crate::format::Format;
use crate::source::source_for;
use std::fs;
use std::path::{Path, PathBuf};

/// Rewrite a bundle into `out`, with every configuration file in the
/// format `to`. Resources and any other files are copied unchanged. The
/// bundle lands in `out/apiproxy/` or `out/sharedflowbundle/`; the files
/// written are returned.
pub fn convert(
    bundle: impl AsRef<Path>,
    to: Format,
    out: impl AsRef<Path>,
) -> Result<Vec<PathBuf>, LoadError> {
    let raw = source_for(bundle)?.read()?;
    let root = out.as_ref().join(raw.kind.dir());
    let mut written = Vec::new();
    for (path, bytes) in &raw.files {
        let source = format!("{}/{path}", raw.kind.dir());
        let (path, bytes) = match config_format(path).filter(|from| *from != to) {
            Some(from) => (retarget(path, to), rewrite(&source, bytes, from, to)?),
            None => (path.clone(), bytes.clone()),
        };
        let target = root.join(path);
        write(&target, &bytes)?;
        written.push(target);
    }
    Ok(written)
}

/// The format of a configuration file; `None` for resources and others.
fn config_format(path: &str) -> Option<Format> {
    if path.starts_with("resources/") {
        return None;
    }
    Format::of_path(path)
}

fn retarget(path: &str, to: Format) -> String {
    let stem = path.rsplit_once('.').map_or(path, |(stem, _)| stem);
    format!("{stem}.{}", to.extension())
}

fn rewrite(file: &str, bytes: &[u8], from: Format, to: Format) -> Result<Vec<u8>, LoadError> {
    let parsed = std::str::from_utf8(bytes)
        .map_err(|e| e.to_string())
        .and_then(|text| from.source().parse(text).map_err(|e| e.to_string()));
    let element = parsed.map_err(|message| LoadError::Parse {
        file: file.to_string(),
        message,
    })?;
    Ok(to.source().render(&element).into_bytes())
}

fn write(target: &Path, bytes: &[u8]) -> Result<(), LoadError> {
    let failed = |e: std::io::Error| LoadError::io(target.display(), e);
    if let Some(parent) = target.parent() {
        fs::create_dir_all(parent).map_err(failed)?;
    }
    fs::write(target, bytes).map_err(failed)
}
