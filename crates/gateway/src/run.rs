//! `rust-gateway run --config <file>`: serve traffic and the management
//! API until interrupted.

use gateway::{GatewayConfig, Instance};
use std::path::PathBuf;

#[derive(clap::Args)]
pub struct Args {
    #[arg(long)]
    pub config: PathBuf,
}

pub async fn run(args: &Args) -> Result<(), String> {
    let config = GatewayConfig::load(&args.config)?;
    let instance = Instance::start(&config).await?;
    println!(
        "traffic on {}, management API on {}",
        instance.traffic, instance.management
    );
    tokio::signal::ctrl_c().await.map_err(|e| e.to_string())?;
    instance.stop();
    Ok(())
}
