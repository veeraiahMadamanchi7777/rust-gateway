use gw_core::{ConfigError, PolicyDef};
use gw_kit::{ElementReader, RefOrValue};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Operation {
    Generate,
    Refresh,
    Verify,
}

/// A custom token attribute: `<Attribute name ref display>default</Attribute>`.
pub struct AttributeSpec {
    pub name: String,
    pub value: RefOrValue<String>,
    /// Whether the attribute appears in the token response.
    pub display: bool,
}

pub struct OAuthConfig {
    pub name: String,
    pub operation: Operation,
    /// Access token lifetime in milliseconds.
    pub expires_in: RefOrValue<u64>,
    /// Refresh token lifetime in milliseconds; zero means no expiry.
    pub refresh_expires_in: RefOrValue<u64>,
    pub supported_grant_types: Vec<String>,
    pub generate_response: bool,
    pub attributes: Vec<AttributeSpec>,
    /// For VerifyAccessToken: scopes of which the token needs one.
    pub required_scopes: Vec<String>,
    pub access_token_prefix: String,
    /// Variables that replace the default location of a parameter.
    pub locations: Locations,
}

/// Where request parameters are read from when the default location (the
/// form body, or the Authorization header) is not the one to use. Each
/// is the text of the element of the same name.
#[derive(Default)]
pub struct Locations {
    pub grant_type: Option<String>,
    pub client_id: Option<String>,
    pub user_name: Option<String>,
    pub password: Option<String>,
    pub scope: Option<String>,
    pub refresh_token: Option<String>,
    pub access_token: Option<String>,
    pub app_end_user: Option<String>,
}

const DEFAULT_EXPIRES_IN_MS: u64 = 3_600_000;

fn operation(reader: &ElementReader) -> Result<Operation, ConfigError> {
    match reader.text("Operation") {
        Some("GenerateAccessToken") | None => Ok(Operation::Generate),
        Some("RefreshAccessToken") => Ok(Operation::Refresh),
        Some("VerifyAccessToken") => Ok(Operation::Verify),
        Some(other) => {
            let problem = format!("`{other}` is not supported by this gateway yet");
            Err(reader.error("Operation", &problem))
        }
    }
}

fn attributes(reader: &ElementReader) -> Result<Vec<AttributeSpec>, ConfigError> {
    let Some(holder) = reader.child("Attributes") else {
        return Ok(Vec::new());
    };
    let read = |attribute: ElementReader| {
        let name = attribute.attr("name").filter(|n| !n.is_empty());
        let name = name.ok_or_else(|| holder.error("Attribute", "needs a name"))?;
        let literal = Some(attribute.element().text.clone()).filter(|t| !t.is_empty());
        Ok(AttributeSpec {
            name: name.to_string(),
            value: RefOrValue::new(attribute.attr("ref"), literal),
            display: attribute.element().bool_attr("display", true),
        })
    };
    holder.children("Attribute").map(read).collect()
}

pub fn read(def: &PolicyDef) -> Result<OAuthConfig, ConfigError> {
    let reader = ElementReader::new(&def.name, &def.config);
    let text = |child: &str| reader.text(child).map(str::to_string);
    let grant_types = reader.child("SupportedGrantTypes");
    let grant_types = grant_types.iter().flat_map(|g| g.children("GrantType"));
    let operation = operation(&reader)?;
    let verifying = operation == Operation::Verify;
    let scopes = text("Scope").filter(|_| verifying).unwrap_or_default();
    let respond = reader.child("GenerateResponse");
    Ok(OAuthConfig {
        name: def.name.clone(),
        operation,
        expires_in: RefOrValue::read(&reader, "ExpiresIn")?
            .unwrap_or(RefOrValue::literal(DEFAULT_EXPIRES_IN_MS)),
        refresh_expires_in: RefOrValue::read(&reader, "RefreshTokenExpiresIn")?
            .unwrap_or(RefOrValue::literal(0)),
        supported_grant_types: grant_types.map(|g| g.element().text.clone()).collect(),
        generate_response: respond.is_some_and(|r| r.element().bool_attr("enabled", true)),
        attributes: attributes(&reader)?,
        required_scopes: scopes.split_whitespace().map(str::to_string).collect(),
        access_token_prefix: text("AccessTokenPrefix").unwrap_or("Bearer".into()),
        locations: Locations {
            grant_type: text("GrantType"),
            client_id: text("ClientId"),
            user_name: text("UserName"),
            password: text("PassWord"),
            scope: text("Scope").filter(|_| !verifying),
            refresh_token: text("RefreshToken"),
            access_token: text("AccessToken"),
            app_end_user: text("AppEndUser"),
        },
    })
}
