//! `rust-gateway apply <dir>`: load Apigee environment and organization
//! configuration files, in the multi-file layout of the Apigee Maven
//! config plugin, through the management API:
//!
//! ```text
//! org/apiProducts.json        [ApiProduct]
//! org/developers.json         [Developer]
//! org/developerApps.json      { "<developer email>": [DeveloperApp] }
//! org/importKeys.json         { "<email>": { "<app>": [{consumerKey, consumerSecret, apiProducts}] } }
//! org/kvms.json               [{ name, entry: [{name, value}] }]
//! env/<env>/targetServers.json [TargetServer]
//! env/<env>/kvms.json          (as org/kvms.json)
//! env/<env>/flowhooks.json     [{ flowHookPoint, sharedFlow, continueOnError }]
//! api/<proxy>/kvms.json        (as org/kvms.json)
//! ```
//!
//! Files with a suffix (`kvms-targets.json`, `targetServers-backend.json`)
//! are read like the plain file. Existing resources are updated, so the
//! command can be run again.

mod env;
mod kvms;
mod org;

use crate::client::{ok, MgmtClient, Target};
use reqwest::Method;
use serde_json::Value;
use std::path::{Path, PathBuf};

#[derive(clap::Args)]
pub struct Args {
    /// The configuration directory (holding org/, env/ and api/).
    pub dir: PathBuf,
    #[command(flatten)]
    pub target: Target,
}

/// The JSON of every file in `dir` named `<stem>.json` or `<stem>-*.json`.
pub(crate) fn files(dir: &Path, stem: &str) -> Result<Vec<Value>, String> {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Ok(Vec::new());
    };
    let mut paths: Vec<PathBuf> = entries.filter_map(|e| e.ok().map(|e| e.path())).collect();
    paths.sort();
    let wanted = |p: &PathBuf| {
        let name = p.file_name().and_then(|n| n.to_str()).unwrap_or_default();
        name == format!("{stem}.json")
            || (name.starts_with(&format!("{stem}-")) && name.ends_with(".json"))
    };
    let mut out = Vec::new();
    for path in paths.into_iter().filter(wanted) {
        let text =
            std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        out.push(serde_json::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))?);
    }
    Ok(out)
}

/// The items of every such file that holds a JSON array.
pub(crate) fn items(dir: &Path, stem: &str) -> Result<Vec<Value>, String> {
    let all = files(dir, stem)?.into_iter();
    Ok(all
        .flat_map(|f| f.as_array().cloned().unwrap_or_default())
        .collect())
}

/// Create a resource, or replace it when it already exists.
pub(crate) async fn upsert(
    client: &MgmtClient,
    collection: &str,
    name: &str,
    body: &Value,
) -> Result<(), String> {
    let created = client.call(Method::POST, collection, Some(body)).await?;
    if created.0 == 409 {
        let replaced = client
            .call(Method::PUT, &format!("{collection}/{name}"), Some(body))
            .await?;
        return ok(&format!("update {collection}/{name}"), replaced).map(|_| ());
    }
    ok(&format!("create {collection}/{name}"), created).map(|_| ())
}

pub(crate) fn name_of(item: &Value, field: &str) -> Result<String, String> {
    let name = item[field].as_str().filter(|n| !n.is_empty());
    name.map(str::to_string)
        .ok_or_else(|| format!("an item has no `{field}`: {item}"))
}

/// Apply everything; returns a count of what was written, per kind.
pub async fn apply(args: &Args) -> Result<Vec<(String, usize)>, String> {
    let client = MgmtClient::new(&args.target);
    let mut counts = Vec::new();
    counts.extend(env::apply(&client, &args.dir.join("env")).await?);
    counts.push((
        "organization kvms".into(),
        kvms::apply(&client, &args.dir.join("org"), "/keyvaluemaps").await?,
    ));
    counts.extend(org::apply(&client, &args.dir.join("org")).await?);
    counts.extend(kvms::apply_proxies(&client, &args.dir.join("api")).await?);
    counts.extend(env::apply_hooks(&client, &args.dir.join("env")).await?);
    Ok(counts)
}

pub async fn run(args: &Args) -> Result<(), String> {
    for (what, count) in apply(args).await? {
        println!("{what}: {count}");
    }
    Ok(())
}
