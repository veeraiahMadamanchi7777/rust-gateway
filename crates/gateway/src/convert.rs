//! `rust-gateway convert <bundle> --to xml|yaml --out <dir>`: the bundle
//! is written to `<dir>/apiproxy` (or `sharedflowbundle`). That
//! directory must be empty or absent, so files of an earlier conversion
//! are never left beside the new ones; `--force` clears it first.

use gw_bundle::{source_for, Format};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

#[derive(clap::Args)]
pub struct Args {
    /// A bundle directory or zip archive.
    pub path: PathBuf,
    /// The format to write configuration files in: xml or yaml.
    #[arg(long)]
    pub to: Format,
    /// The directory to write the converted bundle into.
    #[arg(long)]
    pub out: PathBuf,
    /// Delete what the output bundle directory holds before writing.
    #[arg(long)]
    pub force: bool,
}

fn same(a: &Path, b: &Path) -> bool {
    match (a.canonicalize(), b.canonicalize()) {
        (Ok(a), Ok(b)) => a == b,
        _ => false,
    }
}

fn holds_files(dir: &Path) -> bool {
    std::fs::read_dir(dir).is_ok_and(|mut entries| entries.next().is_some())
}

/// Make sure `target` (the output bundle directory) holds nothing.
fn prepare(args: &Args, target: &Path, kind_dir: &str) -> Result<(), String> {
    if same(target, &args.path) || same(target, &args.path.join(kind_dir)) {
        let shown = target.display();
        return Err(format!(
            "{shown} is the bundle itself; choose another --out"
        ));
    }
    if !holds_files(target) {
        return Ok(());
    }
    if !args.force {
        let shown = target.display();
        return Err(format!(
            "{shown} is not empty; pass --force to delete what it holds, or choose another --out"
        ));
    }
    std::fs::remove_dir_all(target).map_err(|e| format!("{}: {e}", target.display()))
}

/// Convert, and return the files written.
pub fn convert(args: &Args) -> Result<Vec<PathBuf>, String> {
    let raw = source_for(&args.path).and_then(|source| source.read());
    let kind_dir = raw.map_err(|e| e.to_string())?.kind.dir();
    prepare(args, &args.out.join(kind_dir), kind_dir)?;
    gw_bundle::convert(&args.path, args.to, &args.out).map_err(|e| e.to_string())
}

pub fn run(args: &Args) -> ExitCode {
    match convert(args) {
        Ok(written) => {
            println!("wrote {} file(s) to {}", written.len(), args.out.display());
            ExitCode::SUCCESS
        }
        Err(error) => {
            println!("error: {error}");
            ExitCode::FAILURE
        }
    }
}
