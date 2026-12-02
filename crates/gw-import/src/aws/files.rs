//! The files of an AWS import, told apart by their content: OpenAPI
//! exports, and the JSON the AWS CLI prints for stages, domain names,
//! base path mappings, API keys, usage plans and usage plan keys.

use serde_json::Value;

/// The files, by kind; each holds `(file name, document)`.
#[derive(Debug, Default)]
pub(crate) struct Sorted {
    pub apis: Vec<(String, Value)>,
    pub unknown: Vec<String>,
}

/// The OpenAPI version of a document, if it is one.
fn openapi_version(doc: &Value) -> Option<String> {
    let version = doc.get("openapi")?;
    Some(match version {
        Value::String(text) => text.clone(),
        other => other.to_string(),
    })
}

/// Sort the files; an OpenAPI document of another version is refused.
pub fn sort(files: &[(String, Value)]) -> Result<Sorted, String> {
    let mut sorted = Sorted::default();
    for (file, doc) in files {
        if doc.get("swagger").is_some() {
            return Err(format!(
                "`{file}` is a Swagger 2.0 export; export the API as OpenAPI 3.0 \
                 (`--export-type oas30`)"
            ));
        }
        match openapi_version(doc) {
            Some(version) if version.starts_with("3.") => {
                sorted.apis.push((file.clone(), doc.clone()));
            }
            Some(version) => {
                return Err(format!("`{file}` is OpenAPI {version}; 3.0 is read"));
            }
            None => sorted.unknown.push(file.clone()),
        }
    }
    Ok(sorted)
}
