//! The `rust-gateway` binary. Wiring only: each command is its own file.

mod convert;
mod run;
mod validate;

use clap::{Parser, Subcommand};
use gateway::{apply, deploy, migrate};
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
    /// Run the gateway: traffic and the management API.
    Run(run::Args),
    /// Import and deploy a bundle through the management API.
    Deploy(deploy::Args),
    /// Load Apigee-style configuration files through the management API.
    Apply(apply::Args),
    /// Report what in an Apigee bundle this gateway supports; exits 1
    /// when something in it would not work unchanged.
    MigrateCheck(migrate::Args),
}

fn finish(outcome: Result<(), String>) -> ExitCode {
    match outcome {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::FAILURE
        }
    }
}

fn main() -> ExitCode {
    let command = Cli::parse().command;
    let runtime = tokio::runtime::Runtime::new().expect("a tokio runtime");
    match command {
        Command::Validate(args) => validate::run(&args),
        Command::Convert(args) => convert::run(&args),
        Command::Run(args) => finish(runtime.block_on(run::run(&args))),
        Command::Deploy(args) => finish(runtime.block_on(deploy::run(&args))),
        Command::Apply(args) => finish(runtime.block_on(apply::run(&args))),
        Command::MigrateCheck(args) => migrate::run(&args),
    }
}
