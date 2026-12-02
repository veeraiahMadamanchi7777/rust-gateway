//! `rust-gateway import <kind> <export> --out <dir>`: translate another
//! gateway's export into Apigee bundles, the config files `apply` reads
//! and `REPORT.md` (`gw-import`; `docs/design/MIGRATION-KITS.md`).
//! Exits 1 when something was not translated, 2 when the export could
//! not be read or the output not written.

use gw_import::Kind;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

/// The kinds of export.
#[derive(Debug, Clone, Copy, clap::ValueEnum)]
pub enum Source {
    /// One API or a list: `name`, `base_path`, `upstream`.
    Generic,
    /// A decK declarative file (`deck gateway dump`), format 3.0.
    Kong,
    /// An AWS API Gateway OpenAPI 3.0 export with its extensions, plus
    /// optional AWS CLI output (stages, domain names, keys, usage plans).
    Aws,
}

impl From<Source> for Kind {
    fn from(source: Source) -> Kind {
        match source {
            Source::Generic => Kind::Generic,
            Source::Kong => Kind::Kong,
            Source::Aws => Kind::Aws,
        }
    }
}

#[derive(clap::Args)]
pub struct Args {
    /// What the export comes from.
    #[arg(value_enum)]
    pub kind: Source,
    /// The export file (YAML or JSON).
    pub path: PathBuf,
    /// More files of the same export (AWS: the AWS CLI's JSON output).
    pub more: Vec<PathBuf>,
    /// The output directory; created, and refused when it is not empty.
    #[arg(long)]
    pub out: PathBuf,
    /// The environment the configuration files are written for.
    #[arg(long, default_value = "test")]
    pub env: String,
}

fn empty_or_missing(dir: &Path) -> bool {
    std::fs::read_dir(dir).map_or(true, |mut entries| entries.next().is_none())
}

/// Read, translate and write; the import, or why it failed.
pub fn import(args: &Args) -> Result<gw_import::Import, String> {
    let mut files = Vec::new();
    for path in std::iter::once(&args.path).chain(&args.more) {
        let text = std::fs::read_to_string(path)
            .map_err(|e| format!("cannot read {}: {e}", path.display()))?;
        let file = path.file_name().unwrap_or_default().to_string_lossy();
        files.push((file.to_string(), text));
    }
    if !empty_or_missing(&args.out) {
        return Err(format!("{} is not empty", args.out.display()));
    }
    let imported = gw_import::import_files(args.kind.into(), &files, &args.env)?;
    imported
        .write(&args.out)
        .map_err(|e| format!("cannot write {}: {e}", args.out.display()))?;
    Ok(imported)
}

pub fn run(args: &Args) -> ExitCode {
    match import(args) {
        Ok(imported) => {
            print!("{}", imported.report);
            println!("\nWritten to {}", args.out.display());
            ExitCode::from(imported.report.exit_code())
        }
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::from(2)
        }
    }
}
