//! `rust-gateway apply <dir | edge.json>`: load Apigee environment and
//! organization configuration, as the Apigee Maven config plugin keeps
//! it, through the management API. Multi-file layout:
//!
//! ```text
//! org/apiProducts.json         [ApiProduct]
//! org/developers.json          [Developer]
//! org/developerApps.json       { "<developer email>": [DeveloperApp] }
//! org/importKeys.json          { "<email>": [{name, consumerKey, consumerSecret, apiProducts}] }
//! org/kvms.json                [{ name, entry: [{name, value}] }]
//! env/<env>/targetServers.json [TargetServer]
//! env/<env>/kvms.json          (as org/kvms.json)
//! env/<env>/flowhooks.json     [{ flowHookPoint, sharedFlow, continueOnError }]
//! env/<env>/keystores.json    [{ name }]
//! env/<env>/aliases.json       [{ alias, keystorename, format: keycertfile, certFilePath, keyFilePath }]
//! env/<env>/references.json   [Reference]
//! env/<env>/resourcefiles.json [{ name, type, file }]
//! org/appGroups.json           [AppGroup]
//! org/appGroupApps.json        { "<AppGroup>": [AppGroupApp] }
//! org/importAppGroupAppKeys.json { "<AppGroup>": [{name, consumerKey, consumerSecret, apiProducts}] }
//! api/<proxy>/kvms.json        (as org/kvms.json)
//! ```
//!
//! Caches are read and reported as not supported: Apigee X has no
//! method that creates one.
//!
//! Files with a suffix (`kvms-targets.json`) are read like the plain
//! file. The single-file form, `edge.json`, holds the same entities
//! under `orgConfig`, `envConfig.<env>` and `apiConfig.<proxy>`.
//! `--options` is the plugin's `apigee.config.options` (`options.rs`);
//! the default, `update`, can be run again. Entities the gateway has no
//! resource for (reports, spaces, ...) are listed as not applied.

mod aliases;
mod delete;
mod env;
mod kvms;
mod options;
mod org;
mod resource_files;
mod source;
mod tls;

pub use options::Options;
pub use source::{Config, Section};

use options::Writer;

use crate::client::{ok, MgmtClient, Target};
use reqwest::Method;
use serde_json::Value;
use std::path::PathBuf;

#[derive(clap::Args)]
pub struct Args {
    /// The configuration directory (holding org/, env/ and api/), or an
    /// edge.json file.
    pub dir: PathBuf,
    #[command(flatten)]
    pub target: Target,
    /// What to do with the configuration: none, create, update, delete or
    /// sync, as the config plugin's `apigee.config.options`.
    #[arg(long, value_enum, default_value_t = Options::Update)]
    pub options: Options,
}

pub(crate) type Counts = Vec<(String, usize)>;

/// What `apply` did.
#[derive(Debug, Default, Clone)]
pub struct Applied {
    /// How many of each kind were written.
    pub counts: Counts,
    /// Entities in the configuration that were not applied, and why.
    pub skipped: Vec<String>,
}

/// Create a resource, or replace it when it already exists (and the
/// option is `update`).
pub(crate) async fn upsert(
    client: &Writer<'_>,
    collection: &str,
    name: &str,
    body: &Value,
) -> Result<(), String> {
    let created = client.call(Method::POST, collection, Some(body)).await?;
    if created.0 == 409 && !client.replace {
        return Ok(());
    }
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

const ORG_KINDS: &[&str] = &[
    "apiProducts",
    "developers",
    "developerApps",
    "importKeys",
    "kvms",
    "appGroups",
    "appGroupApps",
    "importAppGroupAppKeys",
];
const ENV_KINDS: &[&str] = &[
    "targetServers",
    "kvms",
    "flowhooks",
    "keystores",
    "aliases",
    "references",
    "resourcefiles",
];

/// The kinds of a section the gateway has no resource for.
fn unknown(section: &Section, known: &[&str], scope: &str) -> Vec<String> {
    let strangers = section
        .kinds()
        .filter(|kind| !known.contains(&kind.as_str()));
    let line = |kind: &String| format!("{scope} {kind}: not supported by this gateway");
    strangers.map(line).collect()
}

fn skipped(config: &Config) -> Vec<String> {
    let mut found = unknown(&config.org, ORG_KINDS, "organization");
    for (env, section) in &config.envs {
        found.extend(unknown(section, ENV_KINDS, &format!("environment {env}")));
    }
    for (api, section) in &config.apis {
        found.extend(unknown(section, &["kvms"], &format!("proxy {api}")));
    }
    found
}

/// Apply everything in `config`.
pub(crate) async fn apply_config(client: &Writer<'_>, config: &Config) -> Result<Applied, String> {
    let (mut counts, mut skipped) = (Counts::new(), self::skipped(config));
    for (name, section) in &config.envs {
        counts.extend(env::apply(client, name, section).await?);
        let tls = tls::apply(client, config, name, section).await?;
        counts.extend(tls.counts);
        skipped.extend(tls.skipped);
        counts.push(resource_files::apply(client, config, name, section).await?);
    }
    let maps = kvms::apply(client, &config.org, "/keyvaluemaps").await?;
    counts.push(("organization kvms".into(), maps));
    counts.extend(org::apply(client, &config.org).await?);
    for (api, section) in &config.apis {
        let prefix = format!("/apis/{api}/keyvaluemaps");
        let maps = kvms::apply(client, section, &prefix).await?;
        counts.push((format!("{api} kvms"), maps));
    }
    // Flow hooks last: they name shared flows, which must exist by then.
    for (name, section) in &config.envs {
        counts.push(env::apply_hooks(client, name, section).await?);
    }
    counts.retain(|(_, count)| *count > 0);
    Ok(Applied { counts, skipped })
}

/// Load the configuration at `args.dir` and apply it as `args.options`
/// says.
pub async fn apply(args: &Args) -> Result<Applied, String> {
    let config = source::load(&args.dir)?;
    let client = MgmtClient::new(&args.target);
    let deleted = match args.options {
        Options::Delete | Options::Sync => delete::delete_config(&client, &config).await?,
        Options::None | Options::Create | Options::Update => Counts::new(),
    };
    let mut applied = match args.options {
        Options::None | Options::Delete => Applied::default(),
        Options::Create => apply_config(&Writer::new(&client, false), &config).await?,
        Options::Update | Options::Sync => {
            apply_config(&Writer::new(&client, true), &config).await?
        }
    };
    applied.counts.splice(0..0, deleted);
    Ok(applied)
}

pub async fn run(args: &Args) -> Result<(), String> {
    let applied = apply(args).await?;
    for (what, count) in &applied.counts {
        println!("{what}: {count}");
    }
    for skipped in &applied.skipped {
        println!("not applied: {skipped}");
    }
    Ok(())
}
