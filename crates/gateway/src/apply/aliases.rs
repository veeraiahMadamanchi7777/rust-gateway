//! One environment's keystore aliases, as the Maven config plugin's
//! `aliases.json` keeps them:
//!
//! ```text
//! keycertfile     { alias, keystorename, certFilePath, keyFilePath, password }
//! pkcs12          { alias, keystorename, filePath, password }
//! selfsignedcert  { alias, keystorename, keySize, sigAlg, subject, ... }
//! ```
//!
//! An alias that exists is replaced (left as it is with `create`); an alias
//! in another format is named as not applied.

use super::{name_of, Config, Section, Writer};
use crate::client::{ok, Reply};
use reqwest::Method;
use serde_json::Value;

/// How one alias is sent to the management API.
#[derive(Clone)]
enum Upload {
    /// `keycertfile` and `pkcs12`: files and text fields of a form.
    Form(Vec<(&'static str, Vec<u8>)>, Vec<(&'static str, String)>),
    /// `selfsignedcert`: the `CertificateGenerationSpec` as JSON.
    Spec(Value),
}

/// The aliases applied, and those named as not applied.
pub async fn apply(
    client: &Writer<'_>,
    config: &Config,
    env: &str,
    section: &Section,
) -> Result<(usize, Vec<String>), String> {
    let (mut applied, mut skipped) = (0, Vec::new());
    for alias in section.items("aliases") {
        let name = name_of(&alias, "alias")?;
        let format = alias["format"].as_str().unwrap_or_default();
        let Some(upload) = upload(config, &name, format, &alias)? else {
            let shown = if format.is_empty() { "(none)" } else { format };
            skipped.push(format!(
                "environment {env} alias {name}: format {shown} is not supported by this gateway"
            ));
            continue;
        };
        let keystore = name_of(&alias, "keystorename")?;
        let base = format!("/environments/{env}/keystores/{keystore}/aliases");
        create(client, (&base, &name, format), upload).await?;
        applied += 1;
    }
    Ok((applied, skipped))
}

/// The file an entry names under `field`, if it names one.
fn file(config: &Config, alias: &Value, field: &str) -> Result<Option<Vec<u8>>, String> {
    match alias[field].as_str().filter(|p| !p.is_empty()) {
        Some(path) => config.file(path).map(Some),
        None => Ok(None),
    }
}

fn upload(
    config: &Config,
    name: &str,
    format: &str,
    alias: &Value,
) -> Result<Option<Upload>, String> {
    let password = alias["password"].as_str().map(str::to_string);
    let texts: Vec<(&'static str, String)> =
        password.into_iter().map(|p| ("password", p)).collect();
    let needs = |field: &str, found: Option<Vec<u8>>| {
        found.ok_or_else(|| format!("alias {name} has no {field}"))
    };
    match format {
        "keycertfile" => {
            let cert = needs("certFilePath", file(config, alias, "certFilePath")?)?;
            let mut files = vec![("certFile", cert)];
            if let Some(key) = file(config, alias, "keyFilePath")? {
                files.push(("keyFile", key));
            }
            Ok(Some(Upload::Form(files, texts)))
        }
        "pkcs12" => {
            let store = needs("filePath", file(config, alias, "filePath")?)?;
            Ok(Some(Upload::Form(vec![("file", store)], texts)))
        }
        "selfsignedcert" => Ok(Some(Upload::Spec(alias.clone()))),
        _ => Ok(None),
    }
}

async fn send(client: &Writer<'_>, path: &str, upload: Upload) -> Result<Reply, String> {
    match upload {
        Upload::Form(files, texts) => client.form(path, files, texts).await,
        Upload::Spec(spec) => client.call(Method::POST, path, Some(&spec)).await,
    }
}

async fn create(
    client: &Writer<'_>,
    (base, name, format): (&str, &str, &str),
    upload: Upload,
) -> Result<(), String> {
    let path = format!("{base}?alias={name}&format={format}");
    let mut created = send(client, &path, upload.clone()).await?;
    if created.0 == 409 && !client.replace {
        return Ok(());
    }
    if created.0 == 409 {
        let one = format!("{base}/{name}");
        let gone = client.call(Method::DELETE, &one, None).await?;
        ok(&format!("replace alias {name}"), gone)?;
        created = send(client, &path, upload).await?;
    }
    ok(&format!("create alias {name}"), created).map(|_| ())
}
