//! The deployment errors of the OAuthV2 reference page: configuration
//! the policy cannot run with is refused, naming Apigee's error.

use super::config::{OAuthConfig, Operation};
use super::jwt_config::JwtUse;
use gw_core::ConfigError;
use gw_kit::{ElementReader, RefOrValue};

const GRANT_TYPES: [&str; 5] = [
    "authorization_code",
    "client_credentials",
    "implicit",
    "password",
    // Not in the documented list; accepted because refresh policies carry it.
    "refresh_token",
];

/// The operation, and which JWT access token operation it is, if any.
/// Without `<Operation>` the policy issues tokens for its grant types.
pub fn operation(reader: &ElementReader) -> Result<(Operation, Option<JwtUse>), ConfigError> {
    let found = match reader.text("Operation").map(str::trim) {
        Some("GenerateAccessToken") | None => (Operation::Generate, None),
        Some("GenerateAccessTokenImplicitGrant") => (Operation::Implicit, None),
        Some("GenerateAuthorizationCode") => (Operation::AuthorizationCode, None),
        Some("RefreshAccessToken") => (Operation::Refresh, None),
        Some("VerifyAccessToken") => (Operation::Verify, None),
        Some("InvalidateToken") => (Operation::Invalidate, None),
        Some("ValidateToken") => (Operation::Validate, None),
        Some("GenerateJWTAccessToken") => (Operation::Generate, Some(JwtUse::Sign)),
        Some("GenerateJWTAccessTokenImplicitGrant") => (Operation::Implicit, Some(JwtUse::Sign)),
        Some("RefreshJWTAccessToken") => (Operation::Refresh, Some(JwtUse::Sign)),
        Some("VerifyJWTAccessToken") => (Operation::Verify, Some(JwtUse::Verify)),
        Some(other) => {
            let problem = format!("InvalidOperation: `{other}` is not an OAuthV2 operation");
            return Err(reader.error("Operation", &problem));
        }
    };
    Ok(found)
}

/// `<ExpiresIn>` or `<RefreshTokenExpiresIn>`: a positive integer, with
/// an optional `ref`.
pub fn lifetime(
    reader: &ElementReader,
    child: &str,
) -> Result<Option<RefOrValue<u64>>, ConfigError> {
    let Some(element) = reader.child(child) else {
        return Ok(None);
    };
    let text = element.element().text.trim();
    let literal = match text.parse::<u64>() {
        Ok(value) if value > 0 => Some(value),
        _ if text.is_empty() => None,
        _ => {
            let problem = format!("InvalidValueFor{child}: valid values are positive integers");
            return Err(reader.error(child, &problem));
        }
    };
    Ok(Some(RefOrValue::new(element.attr("ref"), literal)))
}

fn refuse(reader: &ElementReader, child: &str, error: &str, why: &str) -> ConfigError {
    reader.error(child, &format!("{error}: {why}"))
}

fn check_applicable(reader: &ElementReader, config: &OAuthConfig) -> Result<(), ConfigError> {
    use Operation::*;
    let issues = matches!(
        config.operation,
        Generate | Implicit | AuthorizationCode | Refresh
    );
    let why = "the operation does not issue anything that expires";
    if config.expires_in.is_some() && !issues {
        let error = "ExpiresInNotApplicableForOperation";
        return Err(refuse(reader, "ExpiresIn", error, why));
    }
    let refreshes = matches!(config.operation, Generate | Refresh);
    if reader.child("RefreshTokenExpiresIn").is_some() && !refreshes {
        let error = "RefreshTokenExpiresInNotApplicableForOperation";
        return Err(refuse(reader, "RefreshTokenExpiresIn", error, why));
    }
    if !config.supported_grant_types.is_empty() && !issues {
        let error = "GrantTypesNotApplicableForOperation";
        let why = "the operation does not take grant types";
        return Err(refuse(reader, "SupportedGrantTypes", error, why));
    }
    Ok(())
}

pub fn check(reader: &ElementReader, config: &OAuthConfig) -> Result<(), ConfigError> {
    let unknown = |g: &&String| !GRANT_TYPES.contains(&g.as_str());
    if let Some(grant) = config.supported_grant_types.iter().find(unknown) {
        let why = format!("`{grant}` is not a grant type");
        return Err(refuse(
            reader,
            "SupportedGrantTypes",
            "InvalidGrantType",
            &why,
        ));
    }
    check_applicable(reader, config)?;
    let on_tokens = matches!(
        config.operation,
        Operation::Invalidate | Operation::Validate
    );
    let named = config.tokens.iter().any(|t| !t.variable.is_empty());
    if on_tokens && !named {
        let why = "a <Token> naming the token variable is required";
        return Err(refuse(reader, "Tokens", "TokenValueRequired", why));
    }
    Ok(())
}
