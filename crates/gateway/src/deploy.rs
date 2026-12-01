//! `rust-gateway deploy`: import a bundle directory or zip through the
//! management API and deploy the new revision, replacing the one in
//! service.

use crate::client::{ok, MgmtClient, Target};
use gw_bundle::{load_from, BundleKind, ZipSource};
use reqwest::Method;
use std::path::PathBuf;

#[derive(clap::Args)]
pub struct Args {
    /// A bundle directory or zip archive.
    pub path: PathBuf,
    #[arg(long)]
    pub env: String,
    /// The proxy or shared flow name; defaults to the bundle's own.
    #[arg(long)]
    pub name: Option<String>,
    /// A Maven deploy plugin `config.json` to apply while packaging;
    /// defaults to the one beside the bundle's `apiproxy/`, if any.
    #[arg(long)]
    pub config: Option<PathBuf>,
    /// The configuration of `config.json` to apply (the Maven profile);
    /// defaults to the environment name.
    #[arg(long)]
    pub profile: Option<String>,
    #[command(flatten)]
    pub target: Target,
}

/// Returns the deployed revision.
pub async fn deploy(args: &Args) -> Result<String, String> {
    let zip = crate::package::package(args)?;
    let bundle = load_from(&ZipSource::from_bytes(zip.clone())).map_err(|e| e.to_string())?;
    let name = args
        .name
        .clone()
        .unwrap_or_else(|| bundle.name().to_string());
    let collection = match bundle.kind() {
        BundleKind::ApiProxy => "apis",
        BundleKind::SharedFlow => "sharedflows",
    };
    let client = MgmtClient::new(&args.target);
    let revision = ok("import", client.import(collection, &name, zip).await?)?;
    let rev = revision["revision"]
        .as_str()
        .unwrap_or_default()
        .to_string();
    let path = format!(
        "/environments/{}/{collection}/{name}/revisions/{rev}/deployments?override=true",
        args.env
    );
    ok("deploy", client.call(Method::POST, &path, None).await?)?;
    Ok(rev)
}

pub async fn run(args: &Args) -> Result<(), String> {
    if let Ok(bundle) = gw_bundle::load_bundle(&args.path) {
        for warning in crate::migrate::warnings(&bundle) {
            println!("warning: {warning}");
        }
    }
    let rev = deploy(args).await?;
    println!("deployed revision {rev} to {}", args.env);
    Ok(())
}
