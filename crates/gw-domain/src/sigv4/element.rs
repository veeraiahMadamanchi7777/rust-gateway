//! `<Authentication><AwsSigV4>` of an `<HTTPTargetConnection>` (target
//! endpoint or ServiceCallout), a gateway-only addition: read once,
//! resolved against the flow variables at each call.
//!
//! ```xml
//! <Authentication>
//!   <AwsSigV4>
//!     <Region>eu-west-1</Region>                 <!-- text or ref -->
//!     <Service>lambda</Service>
//!     <AccessKeyId ref="private.aws.key_id"/>
//!     <SecretAccessKey ref="private.aws.secret"/>
//!     <SessionToken ref="private.aws.token"/>    <!-- optional -->
//!     <!-- or, in place of the three: <Credentials source="environment"/> -->
//!   </AwsSigV4>
//! </Authentication>
//! ```

use gw_core::Element;

/// A value written in the element or named by `ref`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Setting {
    Text(String),
    Ref(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CredentialSource {
    /// `AccessKeyId`, `SecretAccessKey` and the optional `SessionToken`.
    Settings {
        key_id: Setting,
        secret: Setting,
        token: Option<Setting>,
    },
    /// `AWS_ACCESS_KEY_ID`, `AWS_SECRET_ACCESS_KEY` and
    /// `AWS_SESSION_TOKEN` of the gateway's process, read at each call.
    Environment,
}

/// The parsed element.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AwsSigV4 {
    pub region: Setting,
    pub service: Setting,
    pub credentials: CredentialSource,
}

const KNOWN: [&str; 6] = [
    "Region",
    "Service",
    "AccessKeyId",
    "SecretAccessKey",
    "SessionToken",
    "Credentials",
];

const WHAT: &str = "<Authentication><AwsSigV4>";

fn setting(element: &Element, name: &str) -> Result<Option<Setting>, String> {
    let Some(child) = element.child(name) else {
        return Ok(None);
    };
    if let Some(name) = child.attr("ref").map(str::trim) {
        return match name.is_empty() {
            true => Err(format!("{WHAT}: <{}> has an empty ref", child.name)),
            false => Ok(Some(Setting::Ref(name.to_string()))),
        };
    }
    match child.text.trim() {
        "" => Err(format!("{WHAT}: <{}> is empty and has no ref", child.name)),
        text => Ok(Some(Setting::Text(text.to_string()))),
    }
}

fn required(element: &Element, name: &str) -> Result<Setting, String> {
    setting(element, name)?.ok_or_else(|| format!("{WHAT}: <{name}> is required"))
}

fn credentials(element: &Element) -> Result<CredentialSource, String> {
    let keys = ["AccessKeyId", "SecretAccessKey", "SessionToken"];
    let any_key = keys.iter().any(|k| element.child(k).is_some());
    match (element.child("Credentials"), any_key) {
        (Some(_), true) => Err(format!(
            "{WHAT}: <Credentials> and <AccessKeyId>/<SecretAccessKey> cannot both be given"
        )),
        (Some(source), false) => match source.attr("source").map(str::trim) {
            Some("environment") => Ok(CredentialSource::Environment),
            other => Err(format!(
                "{WHAT}: <Credentials source=\"{}\"> is not supported; only \"environment\" is",
                other.unwrap_or_default()
            )),
        },
        (None, _) => Ok(CredentialSource::Settings {
            key_id: required(element, "AccessKeyId")?,
            secret: required(element, "SecretAccessKey")?,
            token: setting(element, "SessionToken")?,
        }),
    }
}

impl AwsSigV4 {
    /// From `<Authentication>`, which must hold `<AwsSigV4>` and nothing
    /// else (Apigee's Google token children are refused by name).
    pub fn parse_authentication(authentication: &Element) -> Result<AwsSigV4, String> {
        let other = authentication
            .children
            .iter()
            .find(|c| c.name != "AwsSigV4");
        if let Some(other) = other {
            return Err(format!(
                "<Authentication>: <{}> (Google authentication) is not supported by this gateway; \
                 only <AwsSigV4> is",
                other.name
            ));
        }
        let element = authentication.child("AwsSigV4");
        let element = element.ok_or("<Authentication> needs an <AwsSigV4> child")?;
        AwsSigV4::parse(element)
    }

    /// From `<AwsSigV4>`.
    pub fn parse(element: &Element) -> Result<AwsSigV4, String> {
        let unknown = element
            .children
            .iter()
            .find(|c| !KNOWN.contains(&c.name.as_str()));
        if let Some(unknown) = unknown {
            return Err(format!("{WHAT}: <{}> is not known", unknown.name));
        }
        Ok(AwsSigV4 {
            region: required(element, "Region")?,
            service: required(element, "Service")?,
            credentials: credentials(element)?,
        })
    }
}
