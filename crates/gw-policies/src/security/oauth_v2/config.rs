//! The OAuthV2 policy's configuration, with Apigee's element names and
//! defaults. What cannot be deployed is refused in `config_check`.

use super::config_check;
use super::jwt_config::{self, JwtConfig};
use crate::security::cache_expiry::CacheExpiry;
use gw_core::{ConfigError, PolicyDef};
use gw_kit::{ElementReader, RefOrValue};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Operation {
    Generate,
    Implicit,
    AuthorizationCode,
    Refresh,
    Verify,
    Invalidate,
    Validate,
}

/// A custom token attribute: `<Attribute name ref display>default</Attribute>`.
pub struct AttributeSpec {
    pub name: String,
    pub value: RefOrValue<String>,
    /// Whether the attribute appears in the token response.
    pub display: bool,
}

/// `<Tokens><Token type cascade>variable</Token></Tokens>`.
pub struct TokenSpec {
    pub variable: String,
    /// `accesstoken` or `refreshtoken`; anything else fails at runtime.
    pub kind: String,
    pub cascade: bool,
}

pub struct OAuthConfig {
    pub name: String,
    pub operation: Operation,
    /// Set for the JWT access token operations.
    pub jwt: Option<JwtConfig>,
    /// Lifetime of access tokens and authorization codes, milliseconds.
    pub expires_in: Option<RefOrValue<u64>>,
    /// Refresh token lifetime in milliseconds.
    pub refresh_expires_in: RefOrValue<u64>,
    pub supported_grant_types: Vec<String>,
    pub generate_response: bool,
    pub rfc_compliant: bool,
    pub reuse_refresh_token: bool,
    pub external_authorization: bool,
    pub store_token: bool,
    pub attributes: Vec<AttributeSpec>,
    /// For VerifyAccessToken: scopes of which the token needs one.
    pub required_scopes: Vec<String>,
    pub access_token_prefix: Option<String>,
    pub cache_expiry: CacheExpiry,
    pub tokens: Vec<TokenSpec>,
    /// Variables that replace the default location of a parameter.
    pub locations: Locations,
}

/// Where request parameters are read from when the default location is
/// not the one to use. Each is the text of the element of the same name.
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
    pub code: Option<String>,
    pub redirect_uri: Option<String>,
    pub response_type: Option<String>,
    pub state: Option<String>,
    pub external_access_token: Option<String>,
    pub external_refresh_token: Option<String>,
    pub external_authorization_code: Option<String>,
}

/// Assumed: Apigee's "system level" default is not documented.
const DEFAULT_EXPIRES_IN_MS: u64 = 3_600_000;
/// Assumed: ten minutes for an authorization code (RFC 6749 4.1.2).
const DEFAULT_CODE_EXPIRES_IN_MS: u64 = 600_000;
/// Documented: 30 days.
const DEFAULT_REFRESH_EXPIRES_IN_MS: u64 = 2_592_000_000;

impl OAuthConfig {
    /// The lifetime of what this policy issues, in milliseconds.
    pub fn lifetime(&self, vars: &dyn gw_core::Variables) -> i64 {
        let default = match self.operation {
            Operation::AuthorizationCode => DEFAULT_CODE_EXPIRES_IN_MS,
            _ => DEFAULT_EXPIRES_IN_MS,
        };
        let configured = self.expires_in.as_ref().and_then(|e| e.resolve(vars));
        configured.filter(|ms| *ms > 0).unwrap_or(default) as i64
    }

    pub fn refresh_lifetime(&self, vars: &dyn gw_core::Variables) -> i64 {
        let configured = self.refresh_expires_in.resolve(vars).filter(|ms| *ms > 0);
        configured.unwrap_or(DEFAULT_REFRESH_EXPIRES_IN_MS) as i64
    }

    /// JWT access tokens are RFC compliant by default.
    pub fn rfc(&self) -> bool {
        self.rfc_compliant || self.jwt.is_some()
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

fn tokens(reader: &ElementReader) -> Vec<TokenSpec> {
    let holder = reader.child("Tokens");
    let listed = holder.iter().flat_map(|h| h.children("Token"));
    let read = |token: ElementReader| TokenSpec {
        variable: token.element().text.trim().to_string(),
        kind: token.attr("type").unwrap_or_default().to_string(),
        cascade: token.element().bool_attr("cascade", true),
    };
    listed.map(read).collect()
}

fn locations(reader: &ElementReader, verifying: bool) -> Locations {
    let text = |child: &str| reader.text(child).map(|t| t.trim().to_string());
    Locations {
        grant_type: text("GrantType"),
        client_id: text("ClientId"),
        user_name: text("UserName"),
        password: text("PassWord"),
        scope: text("Scope").filter(|_| !verifying),
        refresh_token: text("RefreshToken"),
        access_token: text("AccessToken"),
        app_end_user: text("AppEndUser"),
        code: text("Code"),
        redirect_uri: text("RedirectUri"),
        response_type: text("ResponseType"),
        state: text("State"),
        external_access_token: text("ExternalAccessToken"),
        external_refresh_token: text("ExternalRefreshToken"),
        external_authorization_code: text("ExternalAuthorizationCode"),
    }
}

fn grant_types(reader: &ElementReader) -> Vec<String> {
    let holder = reader.child("SupportedGrantTypes");
    let listed = holder.iter().flat_map(|g| g.children("GrantType"));
    listed
        .map(|g| g.element().text.trim().to_string())
        .collect()
}

pub fn read(def: &PolicyDef) -> Result<OAuthConfig, ConfigError> {
    let reader = ElementReader::new(&def.name, &def.config);
    let (operation, jwt) = config_check::operation(&reader)?;
    let verifying = operation == Operation::Verify;
    let scopes = reader.text("Scope").filter(|_| verifying).unwrap_or("");
    let respond = reader.child("GenerateResponse");
    let config = OAuthConfig {
        name: def.name.clone(),
        operation,
        jwt: jwt_config::read(&reader, jwt)?,
        expires_in: config_check::lifetime(&reader, "ExpiresIn")?,
        refresh_expires_in: config_check::lifetime(&reader, "RefreshTokenExpiresIn")?
            .unwrap_or(RefOrValue::literal(0)),
        supported_grant_types: grant_types(&reader),
        generate_response: respond.is_some_and(|r| r.element().bool_attr("enabled", true)),
        rfc_compliant: reader.bool("RFCCompliantRequestResponse", false)?,
        reuse_refresh_token: reader.bool("ReuseRefreshToken", false)?,
        external_authorization: reader.bool("ExternalAuthorization", false)?,
        store_token: reader.bool("StoreToken", false)?,
        attributes: attributes(&reader)?,
        required_scopes: scopes.split_whitespace().map(str::to_string).collect(),
        access_token_prefix: reader.text("AccessTokenPrefix").map(str::to_string),
        cache_expiry: CacheExpiry::read(&reader, u64::MAX)?,
        tokens: tokens(&reader),
        locations: locations(&reader, verifying),
    };
    config_check::check(&reader, &config)?;
    Ok(config)
}
