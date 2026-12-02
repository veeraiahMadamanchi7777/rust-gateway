//! A Lambda proxy (`aws_proxy`) integration without a function URL: a
//! call to Lambda's Invoke API
//! (`POST /2015-03-31/functions/<function>/invocations`), signed with the
//! gateway's `<AwsSigV4>`. The function and its region come from the
//! integration URI, which must name them: a template's `Fn::Sub` of a
//! function's `Arn` is known only once the stack is deployed. An
//! integration that assumes a role (`credentials`) needs STS
//! `AssumeRole`, which the gateway does not do.

use super::integration::Read;
use super::intrinsic;
use super::server::ApiSeen;
use super::Reading;
use crate::model::{AwsSigning, Destination};
use serde_json::{json, Map, Value};

/// The key under which the reader hands the jump what it needs.
pub const KEY: &str = "x-rust-gateway-lambda";

/// The function an integration invokes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Invoked {
    /// The function's ARN (or name), as the URI gives it.
    pub function: String,
    pub region: String,
    /// `aws`, `aws-cn`, `aws-us-gov`.
    pub partition: String,
}

const DEPLOYED: &str = "its function and region are known only once the stack is deployed \
                        (the URI is built by `Fn::Sub` from the function's `Arn` and \
                        `AWS::Region`): import the API's export from API Gateway \
                        (`get-export`), whose URI names them";

/// `arn:<partition>:lambda:<region>:<account>:function:<name>`.
fn from_function_arn(arn: &str) -> Option<Invoked> {
    let parts: Vec<&str> = arn.splitn(7, ':').collect();
    let [_, partition, "lambda", region, _, "function", _] = parts.as_slice() else {
        return None;
    };
    Some(Invoked {
        function: arn.to_string(),
        region: region.to_string(),
        partition: partition.to_string(),
    })
}

/// `arn:<partition>:apigateway:<region>:lambda:path/2015-03-31/functions/<f>/invocations`.
fn from_uri(uri: &str) -> Option<Invoked> {
    if let Some(found) = from_function_arn(uri) {
        return Some(found);
    }
    let parts: Vec<&str> = uri.splitn(6, ':').collect();
    let [_, partition, "apigateway", region, "lambda", path] = parts.as_slice() else {
        return None;
    };
    let function = path.split_once("/functions/")?.1;
    let function = function.rsplit_once('/').map_or(function, |(f, _)| f);
    let named = from_function_arn(function).unwrap_or(Invoked {
        function: function.to_string(),
        region: region.to_string(),
        partition: partition.to_string(),
    });
    Some(named)
}

/// What the integration invokes; why it cannot be translated.
pub fn invoked(config: &Map<String, Value>) -> Result<Invoked, String> {
    if let Some(role) = config.get("credentials").and_then(Value::as_str) {
        return Err(format!(
            "its integration assumes the role `{role}` (`credentials`) to invoke the function, \
             which needs STS AssumeRole, which the gateway does not do (static keys only)"
        ));
    }
    let uri = config.get("uri").cloned().unwrap_or_default();
    let text = uri.as_str().or_else(|| intrinsic::sub_text(&uri));
    let text = text.ok_or_else(|| match uri.is_null() {
        true => "its integration has no `uri`".to_string(),
        false => format!("its URI is built by {}", intrinsic::describe(&uri)),
    })?;
    let deployed = [".Arn}", "AWS::Region}", "AWS::AccountId}"];
    if deployed.iter().any(|d| text.contains(d)) {
        return Err(DEPLOYED.to_string());
    }
    if text.contains("${") {
        return Err(format!(
            "its URI `{text}` holds variables that are filled in elsewhere; give the resolved value"
        ));
    }
    from_uri(text).ok_or_else(|| format!("its URI `{text}` does not name a Lambda function"))
}

/// The Invoke API's URL: `endpoint` or the region's own.
pub fn invoke_url(invoked: &Invoked, endpoint: Option<&str>) -> String {
    let domain = match invoked.partition.as_str() {
        "aws-cn" => "amazonaws.com.cn",
        _ => "amazonaws.com",
    };
    let base = endpoint.map_or_else(
        || format!("https://lambda.{}.{domain}", invoked.region),
        |e| e.trim_end_matches('/').to_string(),
    );
    let function = invoked.function.replace(':', "%3A");
    format!("{base}/2015-03-31/functions/{function}/invocations")
}

pub fn signing(invoked: &Invoked) -> AwsSigning {
    AwsSigning {
        region: invoked.region.clone(),
        service: "lambda".into(),
    }
}

/// What the jump needs beyond the integration: the method, the API's
/// stage and its variables.
pub fn for_jump(invoked: &Invoked, (resource, verb): (&str, &str), api: &ApiSeen) -> Value {
    json!({
        "function": invoked.function,
        "region": invoked.region,
        "resource": resource,
        "verb": verb,
        "stage": api.stage.clone().unwrap_or_else(|| "$default".into()),
        "apiId": api.id,
        "stageVariables": api.variables,
    })
}

/// A Lambda proxy integration: to its function URL when the user gave
/// one, else a signed call to Lambda's Invoke API.
pub fn read(
    mut config: Map<String, Value>,
    (resource, verb): (&str, &str),
    api: &ApiSeen,
    cx: &Reading,
) -> Result<Read, String> {
    let kind = "aws_proxy".to_string();
    if let Some(url) = super::function_urls::of(&config, &cx.function_urls) {
        config.remove("uri");
        let (destination, config) = (Destination::Url(url), Value::Object(config));
        let (notes, invoked) = (Vec::new(), None);
        return Ok(Read {
            destination,
            kind,
            config,
            notes,
            invoked,
        });
    }
    let invoked = invoked(&config)?;
    config.remove("uri");
    let url = invoke_url(&invoked, cx.lambda_endpoint.as_deref());
    let jump = for_jump(&invoked, (resource, verb), api);
    config.insert(KEY.into(), jump);
    Ok(Read {
        destination: Destination::Url(url),
        kind,
        config: Value::Object(config),
        notes: Vec::new(),
        invoked: Some(invoked),
    })
}
