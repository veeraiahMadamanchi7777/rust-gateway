//! An environment's resource files: `resourcefiles.json` is a list of
//! `{name, type, file}`, `file` naming the file to upload (from the
//! current directory, else from the configuration's). An existing file
//! is replaced (left as it is with `create`).

use super::Writer;
use super::{name_of, Config, Section};
use crate::client::ok;
use reqwest::Method;

pub async fn apply(
    client: &Writer<'_>,
    config: &Config,
    env: &str,
    section: &Section,
) -> Result<(String, usize), String> {
    let files = section.items("resourcefiles");
    for file in &files {
        let (name, kind) = (name_of(file, "name")?, name_of(file, "type")?);
        let bytes = config.file(&name_of(file, "file")?)?;
        let base = format!("/environments/{env}/resourcefiles");
        let create = format!("{base}?type={kind}&name={name}");
        let mut sent = client.upload(Method::POST, &create, bytes.clone()).await?;
        if sent.0 == 409 && !client.replace {
            continue;
        }
        if sent.0 == 409 {
            let one = format!("{base}/{kind}/{name}");
            sent = client.upload(Method::PUT, &one, bytes).await?;
        }
        ok(&format!("resource file {kind}/{name}"), sent)?;
    }
    Ok((format!("{env} resource files"), files.len()))
}
