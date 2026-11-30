use gw_bundle::Format;
use std::path::PathBuf;
use std::process::ExitCode;

#[derive(clap::Args)]
pub struct Args {
    /// A bundle directory or zip archive.
    path: PathBuf,
    /// The format to write configuration files in: xml or yaml.
    #[arg(long)]
    to: Format,
    /// The directory to write the converted bundle into.
    #[arg(long)]
    out: PathBuf,
}

pub fn run(args: &Args) -> ExitCode {
    match gw_bundle::convert(&args.path, args.to, &args.out) {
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
