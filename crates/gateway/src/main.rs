//! The `rust-gateway` binary. Wiring only: each command is its own file.

mod convert;
mod validate;

use clap::{Parser, Subcommand};
use std::process::ExitCode;

#[derive(Parser)]
#[command(
    name = "rust-gateway",
    version,
    about = "An Apigee-compatible API gateway"
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Load a bundle and check it; exits 1 when it has problems.
    Validate(validate::Args),
    /// Rewrite a bundle's configuration files as XML or YAML.
    Convert(convert::Args),
}

fn main() -> ExitCode {
    match Cli::parse().command {
        Command::Validate(args) => validate::run(&args),
        Command::Convert(args) => convert::run(&args),
    }
}
