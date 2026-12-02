//! One environment's keystores, aliases and references, in that order
//! (a reference must name a keystore that exists, an alias goes into
//! one). As the Maven config plugin's samples keep them:
//!
//! ```text
//! keystores.json  [{ name }]
//! aliases.json    [{ alias, keystorename, format, ... }]  (see `aliases.rs`)
//! references.json [Reference]
//! ```

use super::Writer;
use super::{name_of, upsert, Config, Counts, Section};
use crate::client::ok;
use reqwest::Method;

/// What one environment's TLS entities came to.
pub struct Outcome {
    pub counts: Counts,
    pub skipped: Vec<String>,
}

pub async fn apply(
    client: &Writer<'_>,
    config: &Config,
    env: &str,
    section: &Section,
) -> Result<Outcome, String> {
    let keystores = section.items("keystores");
    let collection = format!("/environments/{env}/keystores");
    for keystore in &keystores {
        let created = client
            .call(Method::POST, &collection, Some(keystore))
            .await?;
        if created.0 != 409 {
            let name = name_of(keystore, "name")?;
            ok(&format!("create keystore {name}"), created)?;
        }
    }
    let (aliases, skipped) = super::aliases::apply(client, config, env, section).await?;
    let references = section.items("references");
    for reference in &references {
        let collection = format!("/environments/{env}/references");
        upsert(client, &collection, &name_of(reference, "name")?, reference).await?;
    }
    let counts = vec![
        (format!("{env} keystores"), keystores.len()),
        (format!("{env} aliases"), aliases),
        (format!("{env} references"), references.len()),
    ];
    Ok(Outcome { counts, skipped })
}
