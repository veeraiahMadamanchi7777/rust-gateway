use super::faults::{refuse, Refusal, FAILED_TO_RESOLVE_VARIABLE};
use gw_core::{ConfigError, MessageContext};
use gw_kit::{strip_scheme, CredentialSource, ElementReader};

const DEFAULT_SOURCE: &str = "request.header.authorization";

/// Where a JWT policy finds the token: `<Source>`, or by default the
/// bearer token of the Authorization header.
pub struct TokenSource {
    variable: String,
    source: CredentialSource,
}

impl TokenSource {
    pub fn read(reader: &ElementReader) -> Result<TokenSource, ConfigError> {
        let variable = match (reader.child("Source"), reader.text("Source")) {
            (Some(_), None) => {
                return Err(reader.error("Source", "must name a variable (InvalidEmptyElement)"))
            }
            (_, given) => given.unwrap_or(DEFAULT_SOURCE),
        };
        Ok(TokenSource {
            variable: variable.to_string(),
            source: CredentialSource::variable(variable),
        })
    }

    /// The token, without a `Bearer ` prefix.
    pub fn token(&self, ctx: &MessageContext) -> Result<String, Refusal> {
        let value = self.source.read(ctx);
        let value = value.ok_or_else(|| refuse(FAILED_TO_RESOLVE_VARIABLE, &self.variable))?;
        Ok(strip_scheme(&value, "Bearer").unwrap_or(value))
    }
}
