//! OAuthV2: the OAuth 2.0 authorization server of an Apigee proxy.
//! Operations: GenerateAccessToken (client_credentials, password and
//! authorization_code grants), GenerateAccessTokenImplicitGrant,
//! GenerateAuthorizationCode, RefreshAccessToken, VerifyAccessToken,
//! InvalidateToken, ValidateToken, and the JWT access token variants
//! (GenerateJWTAccessToken, GenerateJWTAccessTokenImplicitGrant,
//! RefreshJWTAccessToken, VerifyJWTAccessToken).

/// Unwrap the `Ok` of a refusal result, or return the refusal.
macro_rules! attempt {
    ($outcome:expr) => {
        match $outcome {
            Ok(value) => value,
            Err(refusal) => return Ok(Err(refusal)),
        }
    };
}

mod auth_code;
mod client;
mod code_grant;
mod config;
mod config_check;
mod error_response;
mod faults;
mod generate;
mod implicit;
mod issue;
mod jwt_config;
mod jwt_token;
mod params;
mod redirect;
mod refresh;
mod report;
mod scopes;
mod token_status;
mod verify;

use async_trait::async_trait;
use config::{OAuthConfig, Operation};
use faults::Refusal;
use gw_core::ports::StoreResult;
use gw_core::{ConfigError, Fault, MessageContext, Policy, PolicyDef};
use gw_kit::store_fault;
use std::sync::Arc;

/// The result of an operation: done, refused, or the store failed.
type Outcome<T> = StoreResult<Result<T, Refusal>>;

struct OAuthV2(OAuthConfig);

pub fn factory(def: &PolicyDef) -> Result<Arc<dyn Policy>, ConfigError> {
    Ok(Arc::new(OAuthV2(config::read(def)?)))
}

#[async_trait]
impl Policy for OAuthV2 {
    async fn execute(&self, ctx: &mut MessageContext) -> Result<(), Fault> {
        let config = &self.0;
        let services = ctx.services()?;
        let services = services.as_ref();
        let outcome = match config.operation {
            Operation::Generate => generate::run(config, ctx, services).await,
            Operation::Implicit => implicit::run(config, ctx, services).await,
            Operation::AuthorizationCode => auth_code::run(config, ctx, services).await,
            Operation::Refresh => refresh::run(config, ctx, services).await,
            Operation::Verify => verify::run(config, ctx, services).await,
            Operation::Invalidate | Operation::Validate => {
                token_status::run(config, ctx, services).await
            }
        };
        let issues = !matches!(
            config.operation,
            Operation::Verify | Operation::Invalidate | Operation::Validate
        );
        match outcome.map_err(|e| store_fault(&config.name, e))? {
            Ok(()) => Ok(()),
            Err(refusal) if issues => Err(refusal.into_fault(ctx, config)),
            Err(refusal) => Err(refusal.plain_fault(ctx, &config.name)),
        }
    }
}
