//! What a template says about an API beside its definition: the stage
//! it is deployed to, SAM's `Globals`, and the properties SAM applies to
//! the definition when the stack is deployed. `Auth` with a default
//! authorizer or a required API key adds a check to every method, which
//! the kit cannot see in the definition: such an API is not translated,
//! so that nothing is served without the check it has on AWS.

use super::intrinsic;
use serde_json::{Map, Value};

/// A template's resources and SAM globals.
pub struct Template {
    pub resources: Value,
    globals: Value,
}

impl Template {
    pub fn new(doc: &Value) -> Template {
        Template {
            resources: doc["Resources"].clone(),
            globals: doc["Globals"].clone(),
        }
    }

    /// The resource's properties over SAM's globals for its type.
    fn properties(&self, name: &str, kind: &str) -> Map<String, Value> {
        let section = match kind {
            "AWS::Serverless::Api" => "Api",
            "AWS::Serverless::HttpApi" => "HttpApi",
            _ => "",
        };
        let mut merged = self.globals[section]
            .as_object()
            .cloned()
            .unwrap_or_default();
        let own = self.resources[name]["Properties"].as_object();
        merged.extend(own.cloned().unwrap_or_default());
        merged
    }

    /// The `StageName` and `Variables` of the stage resource that names
    /// the API `name` (`RestApiId` or `ApiId`: `{"Ref": name}`).
    fn stage_resource(&self, name: &str) -> Option<&Value> {
        let names_api = |p: &Value| {
            let id = if p["RestApiId"].is_null() {
                &p["ApiId"]
            } else {
                &p["RestApiId"]
            };
            id["Ref"] == name && !p["StageName"].is_null()
        };
        let all = self.resources.as_object()?.values();
        let mut stages = all.filter(|r| {
            let kind = r["Type"].as_str().unwrap_or_default();
            kind.ends_with("::Stage") || kind.ends_with("::Deployment")
        });
        stages
            .find(|r| names_api(&r["Properties"]))
            .map(|r| &r["Properties"])
    }
}

/// The properties of an API resource the kit reads, or that change
/// nothing the gateway does.
const READ: [&str; 21] = [
    "DefinitionBody",
    "Body",
    "StageName",
    "Variables",
    "Name",
    "Description",
    "Tags",
    "OpenApiVersion",
    "TracingEnabled",
    "EndpointConfiguration",
    "PropagateTags",
    "AlwaysDeploy",
    "MergeDefinitions",
    "FailOnWarnings",
    "Mode",
    "Parameters",
    "DisableExecuteApiEndpoint",
    "AccessLogSetting",
    "AccessLogSettings",
    "ProtocolType",
    "Version",
];

/// The stage the API is deployed to and its variables.
pub fn stage(name: &str, kind: &str, t: &Template) -> (Option<String>, Vec<(String, String)>) {
    let own = t.properties(name, kind);
    let found = match kind.starts_with("AWS::Serverless::") {
        true => Some(Value::Object(own)),
        false => t.stage_resource(name).cloned(),
    };
    let found = found.unwrap_or_default();
    let mut stage = found["StageName"].as_str().map(str::to_string);
    if stage.is_none() && kind == "AWS::Serverless::HttpApi" {
        stage = Some("$default".into());
    }
    let variables = found["Variables"].as_object().into_iter().flatten();
    let strings = variables.filter_map(|(k, v)| Some((k.clone(), v.as_str()?.to_string())));
    (stage, strings.collect())
}

/// Why SAM's `Auth` keeps the API from being translated, if it does.
pub fn refuse(name: &str, kind: &str, t: &Template) -> Result<(), String> {
    let auth = t.properties(name, kind).remove("Auth").unwrap_or_default();
    let default = auth["DefaultAuthorizer"].as_str().filter(|d| *d != "NONE");
    let what = match (default, auth["ApiKeyRequired"] == true) {
        (Some(authorizer), _) => format!("the default authorizer `{authorizer}`"),
        (None, true) => "a required API key".to_string(),
        _ if !auth["ResourcePolicy"].is_null() => "a resource policy".to_string(),
        _ => return Ok(()),
    };
    Err(format!(
        "SAM's `Auth` property adds {what} to its methods when the stack is deployed, which \
         is not in its `DefinitionBody`; import the processed template (`aws cloudformation \
         get-template --template-stage Processed`) or the deployed API's export"
    ))
}

/// The properties SAM or CloudFormation applies that are not read.
pub fn unread(name: &str, kind: &str, t: &Template) -> Vec<String> {
    let properties = t.properties(name, kind);
    let skipped = properties.keys().filter(|k| !READ.contains(&k.as_str()));
    let mut notes: Vec<String> = skipped
        .map(|k| format!("the template property `{k}` of `{name}` was not translated"))
        .collect();
    if let Some(value) = properties.get("StageName").filter(|v| !v.is_string()) {
        let how = intrinsic::describe(value);
        notes.push(format!(
            "its stage name is built by {how}; it is served under `/`"
        ));
    }
    notes
}

/// Why an `AWS::ApiGatewayV2::Api` without a `Body` cannot be read.
pub fn quick(properties: &Value) -> String {
    if properties["ProtocolType"] == "WEBSOCKET" {
        return "a WebSocket API, which the gateway does not proxy (plan item G5)".into();
    }
    super::template::no_definition().to_string()
}
