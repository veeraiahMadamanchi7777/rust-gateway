//! DeleteOAuthV2Info: deletes an access token or an authorization code.

use super::faults::{self, delete};
use super::subject::{covered_consumer, Subject};
use super::{finish, Outcome};
use crate::security::oauth_v2::denied;
use async_trait::async_trait;
use gw_core::{ConfigError, Fault, MessageContext, Policy, PolicyDef, Services};
use gw_domain::entities::tokens;
use gw_kit::ElementReader;
use std::sync::Arc;

struct DeleteInfo {
    name: String,
    access_token: Option<Subject>,
    code: Option<Subject>,
}

pub fn factory(def: &PolicyDef) -> Result<Arc<dyn Policy>, ConfigError> {
    let reader = ElementReader::new(&def.name, &def.config);
    let access_token = Subject::read(&reader, "AccessToken", "request.formparam.access_token");
    let code = Subject::read(&reader, "AuthorizationCode", "request.formparam.code");
    if access_token.is_none() && code.is_none() {
        let problem = "or <AuthorizationCode> is required";
        return Err(reader.error("AccessToken", problem));
    }
    Ok(Arc::new(DeleteInfo {
        name: def.name.clone(),
        access_token,
        code,
    }))
}

impl DeleteInfo {
    async fn run(&self, ctx: &mut MessageContext, services: &Services) -> Outcome<()> {
        if let Some(subject) = &self.access_token {
            let token = subject.resolve(ctx).unwrap_or_default();
            let Some(access) = tokens::access(services, &token).await? else {
                return Ok(Err(denied(delete::INVALID_ACCESS_TOKEN)));
            };
            attempt!(covered_consumer(ctx, services, &access.client_id).await?);
            tokens::delete_access(services, &token).await?;
        }
        if let Some(subject) = &self.code {
            let code = subject.resolve(ctx).unwrap_or_default();
            if tokens::code(services, &code).await?.is_none() {
                return Ok(Err(denied(faults::INVALID_CODE_ON_DELETE)));
            }
            tokens::delete_code(services, &code).await?;
        }
        Ok(Ok(()))
    }
}

#[async_trait]
impl Policy for DeleteInfo {
    async fn execute(&self, ctx: &mut MessageContext) -> Result<(), Fault> {
        let services = ctx.services()?;
        let outcome = self.run(ctx, &services).await;
        finish(ctx, &self.name, outcome)
    }
}
