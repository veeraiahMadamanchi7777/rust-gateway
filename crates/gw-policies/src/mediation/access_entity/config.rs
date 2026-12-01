//! What an AccessEntity policy may ask for: the entity types and the
//! identifier types of Apigee's "Supported entity types and identifiers"
//! table, and which of them this gateway has records for.

use gw_core::ConfigError;
use gw_kit::ElementReader;

/// Entity type, entity identifier type, the secondary identifier types
/// allowed with it.
type Row = (&'static str, &'static str, &'static [&'static str]);

const BY_APP_NAME: &[&str] = &["developeremail", "developerid", "appgroupname"];
const PRODUCT_BY_APP_NAME: &[&str] = &[
    "apiresource",
    "developeremail",
    "developerid",
    "appgroupname",
];

const TABLE: [Row; 12] = [
    ("apiproduct", "appid", &["apiresource"]),
    ("apiproduct", "apiproductname", &[]),
    ("apiproduct", "appname", PRODUCT_BY_APP_NAME),
    ("apiproduct", "consumerkey", &["apiresource"]),
    ("app", "appid", &[]),
    ("app", "appname", BY_APP_NAME),
    ("app", "consumerkey", &[]),
    ("consumerkey", "consumerkey", &[]),
    ("developer", "appid", &[]),
    ("developer", "consumerkey", &[]),
    ("developer", "developeremail", &[]),
    ("developer", "developerid", &[]),
];

/// In Apigee's table, but there is nothing here to load them from (app
/// groups, OAuth 1.0a tokens, authorization codes), or the page gives no
/// profile to follow (`consumerkey_scope`). `appgroup` is the name the
/// page's prose uses for the `appgroupname` row.
const UNAVAILABLE: [&str; 6] = [
    "appgroup",
    "appgroupname",
    "authorizationcode",
    "consumerkey_scope",
    "requesttoken",
    "verifier",
];

/// The entity type of the policy, as one of the table's names.
pub fn entity_type(reader: &ElementReader<'_>, policy: &str) -> Result<&'static str, ConfigError> {
    let Some(element) = reader.child("EntityType") else {
        return Err(reader.error("EntityType", "is required"));
    };
    let kind = element.attr("value").unwrap_or_default();
    if let Some((entity, ..)) = TABLE.iter().find(|(entity, ..)| *entity == kind) {
        return Ok(entity);
    }
    let problem = if UNAVAILABLE.contains(&kind) {
        format!("entity type `{kind}` is not supported by this gateway")
    } else {
        format!("InvalidEntityType: Invalid type {kind} in ACCESSENTITYStepDefinition {policy}")
    };
    Err(ConfigError::new(policy, problem))
}

/// Check the identifier types against the table's rows for `entity`.
pub fn check_identifiers(
    reader: &ElementReader<'_>,
    entity: &str,
    primary: &str,
    secondary: Option<&str>,
) -> Result<(), ConfigError> {
    let row = TABLE
        .iter()
        .find(|(e, id, _)| *e == entity && *id == primary);
    let Some((_, _, secondaries)) = row else {
        let problem = format!("type `{primary}` cannot identify an entity of type `{entity}`");
        return Err(reader.error("EntityIdentifier", &problem));
    };
    let Some(secondary) = secondary else {
        return Ok(());
    };
    if !secondaries.contains(&secondary) {
        let problem = format!("type `{secondary}` cannot be used with `{primary}` for `{entity}`");
        return Err(reader.error("SecondaryIdentifier", &problem));
    }
    if secondary == "appgroupname" {
        let problem = "identifier type `appgroupname` is not supported by this gateway";
        return Err(reader.error("SecondaryIdentifier", problem));
    }
    Ok(())
}

/// The `type` and `ref` of an identifier element; both are required.
pub fn identifier(
    reader: &ElementReader<'_>,
    name: &str,
    element: ElementReader<'_>,
) -> Result<(String, String), ConfigError> {
    let attr = |attr: &str| {
        let value = element.attr(attr).filter(|v| !v.is_empty());
        value.ok_or_else(|| reader.error(name, &format!("needs a `{attr}` attribute")))
    };
    Ok((attr("type")?.to_lowercase(), attr("ref")?.to_string()))
}
