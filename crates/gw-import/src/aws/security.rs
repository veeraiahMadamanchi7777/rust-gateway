//! A method's `security` (or the API's, when the method has none): the
//! security schemes it names, as plugins for the jumps. A method whose
//! authorization cannot be translated is not translated at all, so that
//! nothing is served without the check it had on AWS.

use super::server::ApiSeen;
use super::Reading;
use serde_json::{json, Value};

/// A plugin a method's security asks for: jump name and configuration.
pub type Wanted = (String, Value);

/// The API key check, with what the usage plans of the API need.
fn api_key(scheme: &Value, api: &ApiSeen, cx: &Reading) -> Wanted {
    let plans = cx.plans.iter().filter(|p| p.proxies.contains(&api.name));
    let (quota, throttle) = plans.fold((false, false), |(q, t), p| (q || p.quota, t || p.throttle));
    let config = json!({
        "name": scheme["name"],
        "in": scheme["in"],
        "quota": quota,
        "throttle": throttle,
    });
    ("api-key".into(), config)
}

/// An authorizer's configuration with what the jump also needs: the
/// method's scopes and the header the scheme names.
fn authorizer(scheme: &Value, scopes: &Value) -> Value {
    let mut config = scheme["x-amazon-apigateway-authorizer"].clone();
    if let Value::Object(map) = &mut config {
        map.insert("scopes".into(), scopes.clone());
        if scheme["in"] == "header" {
            map.insert("header".into(), scheme["name"].clone());
        }
    }
    config
}

const LAMBDA: &str = "a Lambda authorizer runs code on AWS Lambda, which is not translated \
                      (plan K2b: a ServiceCallout to it over HTTP); check the caller by hand";

/// The jump for one security scheme, with the method's scopes.
fn scheme(
    name: &str,
    scheme: &Value,
    scopes: &Value,
    api: &ApiSeen,
    cx: &Reading,
) -> Result<Wanted, String> {
    let authtype = scheme["x-amazon-apigateway-authtype"]
        .as_str()
        .unwrap_or_default();
    let authorizer_type = scheme["x-amazon-apigateway-authorizer"]["type"].as_str();
    let kind = authorizer_type.unwrap_or(authtype).to_lowercase();
    match (scheme["type"].as_str(), kind.as_str()) {
        (Some("apiKey"), "") => Ok(api_key(scheme, api, cx)),
        (_, "jwt" | "cognito_user_pools") => Ok((kind.clone(), authorizer(scheme, scopes))),
        (_, "token" | "request") => Err(format!("its authorizer `{name}`: {LAMBDA}")),
        (_, "awssigv4") => Err(format!(
            "its authorization `{name}` is AWS_IAM (callers sign with SigV4), which is not \
             translated: callers must authenticate another way"
        )),
        (_, other) => Err(format!(
            "its authorizer `{name}` (`{other}`) is not translated"
        )),
    }
}

/// The older `x-amazon-apigateway-auth` of a method: `NONE`, or
/// `AWS_IAM`, which is not translated.
pub fn legacy(auth: Option<Value>) -> Result<(), String> {
    let kind = auth.as_ref().and_then(|a| a["type"].as_str());
    match kind.map(str::to_lowercase).as_deref() {
        None | Some("none") => Ok(()),
        Some("aws_iam") => Err(
            "its `x-amazon-apigateway-auth` is AWS_IAM (callers sign with \
                                SigV4), which is not translated: callers must authenticate \
                                another way"
                .into(),
        ),
        Some(other) => Err(format!(
            "its `x-amazon-apigateway-auth` `{other}` is not translated"
        )),
    }
}

/// The plugins a method's security requirement asks for.
pub fn plugins(security: &Value, api: &ApiSeen, cx: &Reading) -> Result<Vec<Wanted>, String> {
    let requirements = security.as_array().cloned().unwrap_or_default();
    let Some(first) = requirements.first() else {
        return Ok(Vec::new());
    };
    if requirements.len() > 1 {
        let reason = "it accepts any of several security requirements, which is not translated";
        return Err(reason.into());
    }
    let mut found = Vec::new();
    for (name, scopes) in first.as_object().into_iter().flatten() {
        let defined = &api.schemes[name];
        if defined.is_null() {
            return Err(format!("its security scheme `{name}` is not defined"));
        }
        found.push(scheme(name, defined, scopes, api, cx)?);
    }
    Ok(found)
}
