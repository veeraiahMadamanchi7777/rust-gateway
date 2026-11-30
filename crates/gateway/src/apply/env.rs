//! `env/<env>/`: the environment itself, target servers and flow hooks.

use super::{items, name_of, upsert};
use crate::client::{ok, MgmtClient};
use reqwest::Method;
use serde_json::json;
use std::path::{Path, PathBuf};

fn environments(dir: &Path) -> Vec<(String, PathBuf)> {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut found: Vec<(String, PathBuf)> = entries
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.is_dir())
        .filter_map(|p| Some((p.file_name()?.to_str()?.to_string(), p)))
        .collect();
    found.sort();
    found
}

/// Create the environment when missing, then its target servers and maps.
pub async fn apply(client: &MgmtClient, dir: &Path) -> Result<Vec<(String, usize)>, String> {
    let mut counts = Vec::new();
    for (env, path) in environments(dir) {
        let created = client
            .call(Method::POST, "/environments", Some(&json!({"name": env})))
            .await?;
        if created.0 != 409 {
            ok(&format!("create environment {env}"), created)?;
        }
        let servers = items(&path, "targetServers")?;
        for server in &servers {
            let collection = format!("/environments/{env}/targetservers");
            upsert(client, &collection, &name_of(server, "name")?, server).await?;
        }
        counts.push((format!("{env} target servers"), servers.len()));
        let prefix = format!("/environments/{env}/keyvaluemaps");
        counts.push((
            format!("{env} kvms"),
            super::kvms::apply(client, &path, &prefix).await?,
        ));
    }
    Ok(counts)
}

/// Flow hooks last: they name shared flows, which must exist by then.
pub async fn apply_hooks(client: &MgmtClient, dir: &Path) -> Result<Vec<(String, usize)>, String> {
    let mut counts = Vec::new();
    for (env, path) in environments(dir) {
        let hooks = items(&path, "flowhooks")?;
        for hook in &hooks {
            let point = name_of(hook, "flowHookPoint")?;
            let at = format!("/environments/{env}/flowhooks/{point}");
            ok(
                &format!("flow hook {point}"),
                client.call(Method::PUT, &at, Some(hook)).await?,
            )?;
        }
        counts.push((format!("{env} flow hooks"), hooks.len()));
    }
    Ok(counts)
}
