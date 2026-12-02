//! The files of an AWS import, told apart by their content: OpenAPI
//! exports, and the JSON the AWS CLI prints for stages, domain names,
//! base path mappings, API keys, usage plans and usage plan keys (the
//! `apigateway` and `apigatewayv2` forms).

use serde_json::Value;

/// The files, by kind; each holds `(file name, document)`.
#[derive(Debug, Default)]
pub(crate) struct Sorted {
    pub apis: Vec<(String, Value)>,
    pub stages: Vec<(String, Value)>,
    pub domains: Vec<(String, Value)>,
    pub mappings: Vec<(String, Value)>,
    pub keys: Vec<(String, Value)>,
    pub plans: Vec<(String, Value)>,
    pub plan_keys: Vec<(String, Value)>,
    /// AWS CLI output with no items.
    pub empty: Vec<String>,
    pub unknown: Vec<String>,
}

/// The items of AWS CLI output: `item` (get-stages), `items`, or
/// `Items` (apigatewayv2).
pub fn items(doc: &Value) -> Vec<Value> {
    let found = ["item", "items", "Items"].iter().find_map(|k| doc.get(*k));
    found.and_then(Value::as_array).cloned().unwrap_or_default()
}

/// The kind of AWS CLI output, by the fields of its first item.
fn cli_kind(doc: &Value) -> Option<&'static str> {
    let items = items(doc);
    let Some(first) = items.first() else {
        let listed = ["item", "items", "Items"]
            .iter()
            .any(|k| doc.get(*k).is_some());
        return listed.then_some("empty");
    };
    let has = |key: &str| first.get(key).is_some();
    let kind = match () {
        _ if has("stageName") || has("StageName") => "stages",
        _ if has("domainName") || has("DomainName") => "domains",
        _ if has("restApiId") || has("ApiMappingKey") || has("ApiMappingId") => "mappings",
        _ if has("apiStages") => "plans",
        _ if first["type"] == "API_KEY" => "plan keys",
        _ if has("stageKeys") || has("value") => "keys",
        _ => return None,
    };
    Some(kind)
}

fn openapi(file: &str, doc: &Value, sorted: &mut Sorted) -> Result<bool, String> {
    if doc.get("swagger").is_some() {
        return Err(format!(
            "`{file}` is a Swagger 2.0 export; export the API as OpenAPI 3.0 \
             (`--export-type oas30`)"
        ));
    }
    let Some(version) = doc.get("openapi") else {
        return Ok(false);
    };
    let version = version.as_str().map_or(version.to_string(), str::to_string);
    if !version.starts_with("3.") {
        return Err(format!("`{file}` is OpenAPI {version}; 3.0 is read"));
    }
    sorted.apis.push((file.to_string(), doc.clone()));
    Ok(true)
}

/// Sort the files; an OpenAPI document of another version is refused.
pub fn sort(files: &[(String, Value)]) -> Result<Sorted, String> {
    let mut sorted = Sorted::default();
    for (file, doc) in files {
        if openapi(file, doc, &mut sorted)? {
            continue;
        }
        let entry = (file.clone(), doc.clone());
        match cli_kind(doc) {
            Some("stages") => sorted.stages.push(entry),
            Some("domains") => sorted.domains.push(entry),
            Some("mappings") => sorted.mappings.push(entry),
            Some("plans") => sorted.plans.push(entry),
            Some("plan keys") => sorted.plan_keys.push(entry),
            Some("keys") => sorted.keys.push(entry),
            Some(_) => sorted.empty.push(file.clone()),
            None => sorted.unknown.push(file.clone()),
        }
    }
    Ok(sorted)
}
