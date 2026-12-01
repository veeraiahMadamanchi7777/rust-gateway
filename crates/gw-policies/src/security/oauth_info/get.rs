//! GetOAuthV2Info: puts the profile of an access token, a refresh
//! token, an authorization code or a client in flow variables.

use super::faults::{self, info};
use super::profile::{self, Profile};
use super::subject::{covered_consumer, Subject};
use super::{finish, Outcome};
use crate::security::consumer::Consumer;
use crate::security::consumer_vars;
use crate::security::oauth_v2::{denied, now_millis};
use async_trait::async_trait;
use gw_core::{ConfigError, Fault, MessageContext, Policy, PolicyDef, Services};
use gw_domain::entities::tokens;
use gw_kit::ElementReader;
use std::sync::Arc;

const DEFAULT: &str = "request.formparam.access_token";

struct GetInfo {
    name: String,
    access_token: Option<Subject>,
    refresh_token: Option<Subject>,
    code: Option<Subject>,
    client_id: Option<Subject>,
    ignore_status: bool,
}

pub fn factory(def: &PolicyDef) -> Result<Arc<dyn Policy>, ConfigError> {
    let reader = ElementReader::new(&def.name, &def.config);
    let subject = |child: &str| Subject::read(&reader, child, DEFAULT);
    Ok(Arc::new(GetInfo {
        name: def.name.clone(),
        access_token: subject("AccessToken"),
        refresh_token: subject("RefreshToken"),
        code: subject("AuthorizationCode"),
        client_id: subject("ClientId"),
        ignore_status: reader.bool("IgnoreAccessTokenStatus", false)?,
    }))
}

impl GetInfo {
    async fn access(
        &self,
        ctx: &mut MessageContext,
        services: &Services,
        token: &str,
    ) -> Outcome<()> {
        let now = now_millis(services);
        let Some(access) = tokens::access(services, token).await? else {
            return Ok(Err(denied(info::INVALID_ACCESS_TOKEN)));
        };
        if !self.ignore_status && access.status != "approved" {
            return Ok(Err(denied(info::INVALID_ACCESS_TOKEN)));
        }
        if !self.ignore_status && access.expires_at <= now {
            return Ok(Err(denied(info::ACCESS_TOKEN_EXPIRED)));
        }
        let consumer = attempt!(covered_consumer(ctx, services, &access.client_id).await?);
        let refresh = tokens::refresh(services, &access.refresh_token).await?;
        let profile = Profile {
            access: Some(&access),
            refresh: refresh.as_ref(),
            consumer: &consumer,
            organization: &services.organization,
            now,
        };
        profile::set(ctx, "oauthv2accesstoken", &self.name, &profile);
        Ok(Ok(()))
    }

    async fn refresh(
        &self,
        ctx: &mut MessageContext,
        services: &Services,
        token: &str,
    ) -> Outcome<()> {
        let now = now_millis(services);
        let Some(refresh) = tokens::refresh(services, token).await? else {
            return Ok(Err(denied(info::INVALID_REFRESH_TOKEN)));
        };
        if refresh.expires_at > 0 && refresh.expires_at <= now {
            return Ok(Err(denied(info::REFRESH_TOKEN_EXPIRED)));
        }
        let Ok(consumer) = Consumer::find(services, &refresh.client_id).await? else {
            return Ok(Err(denied(info::INVALID_REFRESH_TOKEN)));
        };
        let access = tokens::access(services, &refresh.access_token).await?;
        let profile = Profile {
            access: access.as_ref(),
            refresh: Some(&refresh),
            consumer: &consumer,
            organization: &services.organization,
            now,
        };
        profile::set(ctx, "oauthv2refreshtoken", &self.name, &profile);
        Ok(Ok(()))
    }

    async fn code(&self, ctx: &mut MessageContext, services: &Services, code: &str) -> Outcome<()> {
        let Some(code) = tokens::code(services, code).await? else {
            return Ok(Err(denied(faults::INVALID_CODE)));
        };
        if code.expires_at <= now_millis(services) {
            return Ok(Err(denied(info::AUTHORIZATION_CODE_EXPIRED)));
        }
        let prefix = format!("oauthv2authcode.{}", self.name);
        let values = [
            ("code", &code.code),
            ("scope", &code.scope),
            ("redirect_uri", &code.redirect_uri),
            ("client_id", &code.client_id),
        ];
        let custom = code.attributes.iter().map(|(n, v)| (n.as_str(), v));
        for (name, value) in values.into_iter().chain(custom) {
            ctx.set(&format!("{prefix}.{name}"), value.as_str());
        }
        Ok(Ok(()))
    }

    async fn client(&self, ctx: &mut MessageContext, services: &Services, id: &str) -> Outcome<()> {
        let Ok(consumer) = Consumer::find(services, id).await? else {
            return Ok(Err(denied(faults::INVALID_CLIENT_ID)));
        };
        let prefix = format!("oauthv2client.{}.", self.name);
        consumer_vars::set_consumer(ctx, &prefix, &consumer);
        Ok(Ok(()))
    }

    async fn run(&self, ctx: &mut MessageContext, services: &Services) -> Outcome<()> {
        let value = |subject: &Option<Subject>, ctx: &MessageContext| {
            subject.as_ref().map(|s| s.resolve(ctx).unwrap_or_default())
        };
        if let Some(token) = value(&self.access_token, ctx) {
            attempt!(self.access(ctx, services, &token).await?);
        }
        if let Some(token) = value(&self.refresh_token, ctx) {
            attempt!(self.refresh(ctx, services, &token).await?);
        }
        if let Some(code) = value(&self.code, ctx) {
            attempt!(self.code(ctx, services, &code).await?);
        }
        if let Some(id) = value(&self.client_id, ctx) {
            attempt!(self.client(ctx, services, &id).await?);
        }
        Ok(Ok(()))
    }
}

#[async_trait]
impl Policy for GetInfo {
    async fn execute(&self, ctx: &mut MessageContext) -> Result<(), Fault> {
        let services = ctx.services()?;
        let outcome = self.run(ctx, &services).await;
        finish(ctx, &self.name, outcome)
    }
}
