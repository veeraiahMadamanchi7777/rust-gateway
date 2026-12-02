//! CloudFormation and SAM templates: every API resource with its
//! definition. `AWS::Serverless::Api` and `AWS::Serverless::HttpApi`
//! hold it in `DefinitionBody`, `AWS::ApiGateway::RestApi` and
//! `AWS::ApiGatewayV2::Api` in `Body`; each becomes an API named after
//! the resource. A definition kept elsewhere, or built by SAM from the
//! functions' events, is reported with what to import instead.

use super::intrinsic;
use super::template_props::{self, Template};
use serde_json::Value;

/// An API definition found in a file: an export, or one resource of a
/// template.
#[derive(Debug, Clone, Default)]
pub struct Definition {
    pub file: String,
    pub doc: Value,
    /// The resource's logical id; the export's `info.title` otherwise.
    pub name: Option<String>,
    /// The stage the template deploys it to.
    pub stage: Option<String>,
    /// The stage's variables, from the template.
    pub variables: Vec<(String, String)>,
    /// What the template says about the API that is not read.
    pub notes: Vec<String>,
}

/// An API resource whose definition cannot be read: its name, and why.
pub type Missing = (String, String);

const TYPES: [&str; 4] = [
    "AWS::Serverless::Api",
    "AWS::Serverless::HttpApi",
    "AWS::ApiGateway::RestApi",
    "AWS::ApiGatewayV2::Api",
];

/// True when the document is a CloudFormation or SAM template.
pub fn is_template(doc: &Value) -> bool {
    let typed = |r: &Value| r["Type"].as_str().is_some_and(|t| t.starts_with("AWS::"));
    let resources = doc["Resources"].as_object();
    resources.is_some_and(|r| r.values().any(typed))
}

/// The definition is elsewhere: in a file to import instead.
fn location(properties: &Value) -> Option<String> {
    let found = ["DefinitionUri", "BodyS3Location"]
        .iter()
        .find_map(|k| properties.get(*k))?;
    let text = match found {
        Value::String(uri) => uri.clone(),
        other => {
            let part = |k: &str| other[k].as_str().unwrap_or("?").to_string();
            format!("s3://{}/{}", part("Bucket"), part("Key"))
        }
    };
    Some(format!(
        "its definition is in `{text}`, not in the template; import that file"
    ))
}

const NO_DEFINITION: &str = "no API definition in this template (SAM builds one from the \
                             functions' events, or the methods are separate resources, when the \
                             stack is deployed); export the deployed API";

/// Why a definition built by an intrinsic function cannot be read.
fn built(body: &Value) -> String {
    let include = &body["Fn::Transform"];
    if include["Name"] == "AWS::Include" {
        let at = include["Parameters"]["Location"].as_str().unwrap_or("?");
        return format!(
            "its definition is included from `{at}` with `AWS::Include`; import that file"
        );
    }
    let how = intrinsic::describe(body);
    format!("its definition is built by {how} when the stack is deployed; export the deployed API")
}

/// The definition of one API resource, or why it has none here.
fn definition(file: &str, name: &str, kind: &str, t: &Template) -> Result<Definition, String> {
    let properties = &t.resources[name]["Properties"];
    let key = match kind.starts_with("AWS::Serverless::") {
        true => "DefinitionBody",
        false => "Body",
    };
    let body = &properties[key];
    if body.is_null() {
        return Err(location(properties).unwrap_or_else(|| template_props::quick(properties)));
    }
    if intrinsic::function(body).is_some() || !body.is_object() {
        return Err(built(body));
    }
    template_props::refuse(name, kind, t)?;
    let (stage, variables) = template_props::stage(name, kind, t);
    Ok(Definition {
        file: file.to_string(),
        doc: body.clone(),
        name: Some(name.to_string()),
        stage,
        variables,
        notes: template_props::unread(name, kind, t),
    })
}

/// Every API resource of a template, in file order.
pub fn read(file: &str, doc: &Value) -> Vec<Result<Definition, Missing>> {
    let t = Template::new(doc);
    let mut found = Vec::new();
    for (name, resource) in t.resources.as_object().into_iter().flatten() {
        let kind = resource["Type"].as_str().unwrap_or_default();
        if !TYPES.contains(&kind) {
            continue;
        }
        let read = definition(file, name, kind, &t);
        found.push(read.map_err(|reason| (name.clone(), reason)));
    }
    found
}

pub(super) fn no_definition() -> &'static str {
    NO_DEFINITION
}
