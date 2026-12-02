//! `AwsSigV4` resolved for one call: region, service and keys read from
//! the flow variables (or the process environment), then used to sign
//! each attempt. A missing or empty credential is an error that names
//! where it was looked for, never a value.

use super::element::{AwsSigV4, CredentialSource, Setting};
use super::{Credentials, Options, Request, Signer};
use gw_core::{Headers, Variables};
use std::time::SystemTime;

/// What `AwsSigV4` resolved to for one call.
#[derive(Debug, Clone)]
pub struct Resolved {
    pub region: String,
    pub service: String,
    pub credentials: Credentials,
}

/// Reads a variable of the gateway's process environment.
pub type Environment<'a> = &'a dyn Fn(&str) -> Option<String>;

/// The process environment, read at each call.
pub fn process_environment(name: &str) -> Option<String> {
    std::env::var(name).ok()
}

fn value(setting: &Setting, vars: &dyn Variables) -> Option<String> {
    let text = match setting {
        Setting::Text(text) => Some(text.clone()),
        Setting::Ref(name) => vars.get(name).map(|v| v.to_string()),
    };
    text.filter(|t| !t.trim().is_empty())
}

fn needed(setting: &Setting, vars: &dyn Variables, what: &str) -> Result<String, String> {
    value(setting, vars).ok_or_else(|| match setting {
        Setting::Ref(name) => format!("the variable `{name}` for <{what}> is missing or empty"),
        Setting::Text(_) => format!("<{what}> is empty"),
    })
}

fn from_environment(env: Environment<'_>) -> Result<Credentials, String> {
    let read = |name: &str| env(name).filter(|v| !v.trim().is_empty());
    let needed = |name: &str| {
        read(name).ok_or_else(|| format!("the environment variable {name} is missing or empty"))
    };
    Ok(Credentials {
        access_key_id: needed("AWS_ACCESS_KEY_ID")?,
        secret_access_key: needed("AWS_SECRET_ACCESS_KEY")?,
        session_token: read("AWS_SESSION_TOKEN"),
    })
}

impl AwsSigV4 {
    /// Read everything the signature needs, before any call is made.
    pub fn resolve(&self, vars: &dyn Variables, env: Environment<'_>) -> Result<Resolved, String> {
        let credentials = match &self.credentials {
            CredentialSource::Environment => from_environment(env)?,
            CredentialSource::Settings {
                key_id,
                secret,
                token,
            } => Credentials {
                access_key_id: needed(key_id, vars, "AccessKeyId")?,
                secret_access_key: needed(secret, vars, "SecretAccessKey")?,
                session_token: token.as_ref().and_then(|t| value(t, vars)),
            },
        };
        Ok(Resolved {
            region: needed(&self.region, vars, "Region")?,
            service: needed(&self.service, vars, "Service")?,
            credentials,
        })
    }
}

impl Resolved {
    /// Sign the request as it will be sent, adding its headers.
    pub fn sign(
        &self,
        method: &str,
        url: &str,
        headers: &mut Headers,
        body: &[u8],
        now: SystemTime,
    ) {
        let signer = Signer {
            credentials: &self.credentials,
            region: &self.region,
            service: &self.service,
            options: Options::GATEWAY,
        };
        let method = if method.is_empty() { "GET" } else { method };
        let request = Request {
            method,
            url,
            headers,
            body,
        };
        signer.sign(request, now);
    }
}
