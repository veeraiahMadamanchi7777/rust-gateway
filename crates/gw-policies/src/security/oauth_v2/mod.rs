//! OAuthV2: issues, refreshes and verifies OAuth 2.0 access tokens.
//! Supported operations: GenerateAccessToken (client_credentials and
//! password grants), RefreshAccessToken and VerifyAccessToken.

mod client;
mod config;
mod faults;
mod generate;
mod issue;
mod refresh;
mod verify;

use async_trait::async_trait;
use config::{OAuthConfig, Operation};
use gw_core::{ConfigError, Fault, MessageContext, Policy, PolicyDef};
use std::sync::Arc;

struct OAuthV2(OAuthConfig);

pub fn factory(def: &PolicyDef) -> Result<Arc<dyn Policy>, ConfigError> {
    Ok(Arc::new(OAuthV2(config::read(def)?)))
}

#[async_trait]
impl Policy for OAuthV2 {
    async fn execute(&self, ctx: &mut MessageContext) -> Result<(), Fault> {
        match self.0.operation {
            Operation::Generate => generate::execute(&self.0, ctx).await,
            Operation::Refresh => refresh::execute(&self.0, ctx).await,
            Operation::Verify => verify::execute(&self.0, ctx).await,
        }
    }
}
