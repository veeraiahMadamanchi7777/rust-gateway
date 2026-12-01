//! SetOAuthV2Info: adds or updates custom attributes of an access token.

use super::faults::info;
use super::profile::{self, Profile};
use super::subject::{covered_consumer, Subject};
use super::{finish, Outcome};
use crate::security::oauth_v2::{denied, now_millis};
use async_trait::async_trait;
use gw_core::{ConfigError, Fault, MessageContext, Policy, PolicyDef, Services};
use gw_domain::entities::tokens;
use gw_kit::{ElementReader, RefOrValue};
use std::sync::Arc;

struct SetInfo {
    name: String,
    access_token: Subject,
    attributes: Vec<(String, RefOrValue<String>)>,
}

pub fn factory(def: &PolicyDef) -> Result<Arc<dyn Policy>, ConfigError> {
    let reader = ElementReader::new(&def.name, &def.config);
    let token = Subject::read(&reader, "AccessToken", "request.formparam.access_token");
    let token = token.ok_or_else(|| reader.error("AccessToken", "is required"))?;
    let holder = reader.child("Attributes");
    let holder = holder.ok_or_else(|| reader.error("Attributes", "is required"))?;
    let read = |attribute: ElementReader| {
        let name = attribute.attr("name").filter(|n| !n.is_empty());
        let name = name.ok_or_else(|| holder.error("Attribute", "needs a name"))?;
        Ok((name.to_string(), RefOrValue::parse(attribute.element())))
    };
    Ok(Arc::new(SetInfo {
        name: def.name.clone(),
        access_token: token,
        attributes: holder
            .children("Attribute")
            .map(read)
            .collect::<Result<_, _>>()?,
    }))
}

impl SetInfo {
    async fn run(&self, ctx: &mut MessageContext, services: &Services) -> Outcome<()> {
        let now = now_millis(services);
        let token = self.access_token.resolve(ctx).unwrap_or_default();
        let stored = tokens::access(services, &token).await?;
        let Some(mut access) = stored.filter(|a| a.status == "approved") else {
            return Ok(Err(denied(info::INVALID_ACCESS_TOKEN)));
        };
        if access.expires_at <= now {
            return Ok(Err(denied(info::ACCESS_TOKEN_EXPIRED)));
        }
        let consumer = attempt!(covered_consumer(ctx, services, &access.client_id).await?);
        for (name, value) in &self.attributes {
            if let Some(value) = value.resolve(ctx) {
                access.attributes.insert(name.clone(), value);
            }
        }
        tokens::save_access(services, &access).await?;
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
}

#[async_trait]
impl Policy for SetInfo {
    async fn execute(&self, ctx: &mut MessageContext) -> Result<(), Fault> {
        let services = ctx.services()?;
        let outcome = self.run(ctx, &services).await;
        finish(ctx, &self.name, outcome)
    }
}
