//! `rust-gateway run --config <file>`: serve traffic and the management
//! API until SIGINT or SIGTERM, then shut down gracefully.

use gateway::{GatewayConfig, Instance};
use std::path::PathBuf;
use std::time::Duration;

#[derive(clap::Args)]
pub struct Args {
    #[arg(long)]
    pub config: PathBuf,
}

/// Returns on SIGINT (Ctrl-C) or SIGTERM, naming the signal.
async fn stop_signal() -> Result<&'static str, String> {
    use tokio::signal::unix::{signal, SignalKind};
    let mut terminate = signal(SignalKind::terminate()).map_err(|e| e.to_string())?;
    tokio::select! {
        interrupted = tokio::signal::ctrl_c() => interrupted.map_err(|e| e.to_string())?,
        _ = terminate.recv() => return Ok("SIGTERM"),
    }
    Ok("SIGINT")
}

pub async fn run(args: &Args) -> Result<(), String> {
    let config = GatewayConfig::load(&args.config)?;
    let instance = Instance::start(&config).await?;
    println!(
        "traffic on {}, management API on {}",
        instance.traffic, instance.management
    );
    let signal = stop_signal().await?;
    let grace = Duration::from_secs(config.shutdown_grace_seconds);
    println!("{signal}: no new connections; waiting up to {grace:?} for requests in flight");
    instance.shutdown(grace).await;
    println!("stopped");
    Ok(())
}
