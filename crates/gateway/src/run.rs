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

/// Installs the SIGINT (Ctrl-C) and SIGTERM handlers at once; the
/// future returns on either, naming the signal. Installed before the
/// listeners open, so a signal that arrives as soon as the gateway is up
/// stops it gracefully instead of killing it.
fn stop_signal() -> Result<impl std::future::Future<Output = &'static str>, String> {
    use tokio::signal::unix::{signal, SignalKind};
    let mut terminate = signal(SignalKind::terminate()).map_err(|e| e.to_string())?;
    let mut interrupt = signal(SignalKind::interrupt()).map_err(|e| e.to_string())?;
    Ok(async move {
        tokio::select! {
            _ = interrupt.recv() => "SIGINT",
            _ = terminate.recv() => "SIGTERM",
        }
    })
}

pub async fn run(args: &Args) -> Result<(), String> {
    let config = GatewayConfig::load(&args.config)?;
    let signal = stop_signal()?;
    let instance = Instance::start(&config).await?;
    println!(
        "traffic on {}, management API on {}",
        instance.traffic, instance.management
    );
    let signal = signal.await;
    let grace = Duration::from_secs(config.shutdown_grace_seconds);
    println!("{signal}: no new connections; waiting up to {grace:?} for requests in flight");
    instance.shutdown(grace).await;
    println!("stopped");
    Ok(())
}
