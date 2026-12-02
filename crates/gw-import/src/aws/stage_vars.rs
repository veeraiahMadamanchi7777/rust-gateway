//! Stage variables in an integration URI (`${stageVariables.backend}`):
//! filled in at import time with the values of the export's stage, from
//! the `get-stages` output. The values of every stage are also written
//! as a key value map of that stage's environment.

use super::server::ApiSeen;

const OPEN: &str = "${stageVariables.";

/// The URI with its stage variables filled in, and the difference to
/// report; why not when a value is missing.
pub fn resolve(uri: &str, api: &ApiSeen) -> Result<(String, Vec<String>), String> {
    if !uri.contains(OPEN) {
        return Ok((uri.to_string(), Vec::new()));
    }
    let stage = api.stage.as_deref().unwrap_or("?");
    let mut text = uri.to_string();
    let mut used = Vec::new();
    while let Some(start) = text.find(OPEN) {
        let rest = &text[start + OPEN.len()..];
        let end = rest
            .find('}')
            .ok_or(format!("`{uri}` has an unclosed stage variable"))?;
        let name = rest[..end].to_string();
        let value = api.variables.get(&name).ok_or(format!(
            "the URI `{uri}` uses the stage variable `{name}`, which has no value in stage \
             `{stage}` (add the `get-stages` output to the import)"
        ))?;
        text.replace_range(start..start + OPEN.len() + end + 1, value);
        used.push(format!("`{name}`"));
    }
    let note = format!(
        "the stage variables {} were filled in with the values of stage `{stage}`; other \
         stages' values are in their environment's `stage-variables` key value map",
        used.join(", ")
    );
    Ok((text, vec![note]))
}
