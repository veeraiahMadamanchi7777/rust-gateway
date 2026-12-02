//! `--options delete` (and the first half of `sync`): delete every
//! entity the configuration lists, in the reverse of the order `apply`
//! writes them, so nothing is deleted while something still names it.
//! What is already gone is not an error. Keys go with their apps.

use super::{name_of, Config, Counts, Section};
use crate::client::{ok, MgmtClient};
use reqwest::Method;
use serde_json::Value;

/// Delete each path; returns how many there were.
async fn remove(client: &MgmtClient, paths: Vec<String>) -> Result<usize, String> {
    for path in &paths {
        let reply = client.call(Method::DELETE, path, None).await?;
        if reply.0 != 404 {
            ok(&format!("delete {path}"), reply)?;
        }
    }
    Ok(paths.len())
}

/// `<prefix>/<field of each item>` for the items of `kind`.
fn named(section: &Section, kind: &str, field: &str, prefix: &str) -> Result<Vec<String>, String> {
    let items = section.items(kind);
    let path = |item: &Value| Ok(format!("{prefix}/{}", name_of(item, field)?));
    items.iter().map(path).collect()
}

/// `/<owners>/<owner>/apps/<app>` for apps grouped under their owner.
fn owned_apps(section: &Section, kind: &str, owners: &str) -> Result<Vec<String>, String> {
    let mut paths = Vec::new();
    for file in section.files(kind) {
        for (owner, apps) in file.as_object().into_iter().flatten() {
            for app in apps.as_array().into_iter().flatten() {
                paths.push(format!("/{owners}/{owner}/apps/{}", name_of(app, "name")?));
            }
        }
    }
    Ok(paths)
}

fn hook_point(hook: &Value) -> Result<String, String> {
    name_of(hook, "flowHookPoint").or_else(|_| name_of(hook, "name"))
}

/// Paths built from two fields of each item of `kind`.
fn paired(
    section: &Section,
    kind: &str,
    fields: (&str, &str),
    path: impl Fn(String, String) -> String,
) -> Result<Vec<String>, String> {
    let pair = |item: &Value| Ok(path(name_of(item, fields.0)?, name_of(item, fields.1)?));
    section.items(kind).iter().map(pair).collect()
}

/// One environment's entities, each kind as the paths to delete.
fn env_paths(env: &str, section: &Section) -> Result<Vec<(String, Vec<String>)>, String> {
    let base = format!("/environments/{env}");
    let in_env = |kind: &str, collection: &str| {
        named(section, kind, "name", &format!("{base}/{collection}"))
    };
    let mut hooks = Vec::new();
    for hook in section.items("flowhooks") {
        hooks.push(format!("{base}/flowhooks/{}", hook_point(&hook)?));
    }
    let aliases = paired(section, "aliases", ("keystorename", "alias"), |k, a| {
        format!("{base}/keystores/{k}/aliases/{a}")
    })?;
    let files = paired(section, "resourcefiles", ("type", "name"), |t, n| {
        format!("{base}/resourcefiles/{t}/{n}")
    })?;
    Ok(vec![
        ("flow hooks".into(), hooks),
        ("references".into(), in_env("references", "references")?),
        ("aliases".into(), aliases),
        ("keystores".into(), in_env("keystores", "keystores")?),
        ("resource files".into(), files),
        ("kvms".into(), in_env("kvms", "keyvaluemaps")?),
        (
            "target servers".into(),
            in_env("targetServers", "targetservers")?,
        ),
    ])
}

/// The organization's entities, each kind as the paths to delete.
fn org_paths(section: &Section) -> Result<Vec<(String, Vec<String>)>, String> {
    Ok(vec![
        (
            "AppGroup apps".into(),
            owned_apps(section, "appGroupApps", "appgroups")?,
        ),
        (
            "AppGroups".into(),
            named(section, "appGroups", "name", "/appgroups")?,
        ),
        (
            "developer apps".into(),
            owned_apps(section, "developerApps", "developers")?,
        ),
        (
            "developers".into(),
            named(section, "developers", "email", "/developers")?,
        ),
        (
            "api products".into(),
            named(section, "apiProducts", "name", "/apiproducts")?,
        ),
        (
            "organization kvms".into(),
            named(section, "kvms", "name", "/keyvaluemaps")?,
        ),
    ])
}

/// Delete everything `config` lists; returns what was deleted.
pub async fn delete_config(client: &MgmtClient, config: &Config) -> Result<Counts, String> {
    let mut kinds = Vec::new();
    for (env, section) in &config.envs {
        let found = env_paths(env, section)?;
        kinds.extend(
            found
                .into_iter()
                .map(|(kind, paths)| (format!("{env} {kind}"), paths)),
        );
    }
    for (api, section) in &config.apis {
        let paths = named(
            section,
            "kvms",
            "name",
            &format!("/apis/{api}/keyvaluemaps"),
        )?;
        kinds.push((format!("{api} kvms"), paths));
    }
    kinds.extend(org_paths(&config.org)?);
    let mut counts = Counts::new();
    for (kind, paths) in kinds {
        let deleted = remove(client, paths).await?;
        if deleted > 0 {
            counts.push((format!("deleted {kind}"), deleted));
        }
    }
    Ok(counts)
}
