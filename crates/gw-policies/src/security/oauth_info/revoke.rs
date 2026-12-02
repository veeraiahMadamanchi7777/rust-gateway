//! RevokeOAuthV2: revokes the access tokens issued to a developer app,
//! to an app end user, or to both; with `<Cascade>` their refresh
//! tokens too. JWT access tokens are not stored and cannot be revoked;
//! the refresh tokens issued with them can.

use super::faults;
use super::subject::Subject;
use super::{finish, Outcome};
use crate::security::oauth_v2::{denied, now_millis, Refusal};
use async_trait::async_trait;
use gw_core::{ConfigError, Fault, MessageContext, Policy, PolicyDef, Services};
use gw_domain::entities::tokens;
use gw_kit::ElementReader;
use std::sync::Arc;

/// January 1, 2014 UTC, in epoch milliseconds.
const EARLIEST: i64 = 1_388_534_400_000;

struct Revoke {
    name: String,
    app_id: Option<Subject>,
    end_user_id: Option<Subject>,
    before: Option<Subject>,
    cascade: bool,
}

pub fn factory(def: &PolicyDef) -> Result<Arc<dyn Policy>, ConfigError> {
    let reader = ElementReader::new(&def.name, &def.config);
    Ok(Arc::new(Revoke {
        name: def.name.clone(),
        app_id: Subject::read(&reader, "AppId", "request.formparam.app_id"),
        end_user_id: Subject::read(&reader, "EndUserId", "request.formparam.enduser_id"),
        before: Subject::read(&reader, "RevokeBeforeTimestamp", ""),
        cascade: reader.bool("Cascade", false)?,
    }))
}

/// Whose tokens are revoked, and how far back.
struct Target {
    app_id: String,
    end_user: String,
    before: i64,
}

impl Target {
    fn covers(&self, app_id: &str, end_user: &str, issued_at: i64) -> bool {
        let app = self.app_id.is_empty() || self.app_id == app_id;
        let user = self.end_user.is_empty() || self.end_user == end_user;
        app && user && issued_at <= self.before
    }

    fn reason(&self) -> &'static str {
        match (self.app_id.is_empty(), self.end_user.is_empty()) {
            (false, false) => "REVOKED_BY_APP_ENDUSER",
            (false, true) => "REVOKED_BY_APP",
            _ => "REVOKED_BY_ENDUSER",
        }
    }
}

impl Revoke {
    /// The time before which tokens are revoked: now by default.
    fn before(&self, ctx: &MessageContext, now: i64) -> Result<i64, Refusal> {
        let given = self.before.as_ref().and_then(|b| b.resolve(ctx));
        let Some(text) = given else {
            return Ok(now);
        };
        match text.parse::<i64>() {
            Err(_) => Err(denied(faults::INVALID_TIMESTAMP)),
            Ok(time) if time > now => Err(denied(faults::INVALID_FUTURE_TIMESTAMP)),
            Ok(time) if time < EARLIEST => Err(denied(faults::INVALID_EARLY_TIMESTAMP)),
            Ok(time) => Ok(time),
        }
    }

    fn target(&self, ctx: &MessageContext, now: i64) -> Result<Target, Refusal> {
        let value = |subject: &Option<Subject>| {
            let found = subject.as_ref().and_then(|s| s.resolve(ctx));
            found.unwrap_or_default()
        };
        let target = Target {
            app_id: value(&self.app_id),
            end_user: value(&self.end_user_id),
            before: self.before(ctx, now)?,
        };
        match target.app_id.is_empty() && target.end_user.is_empty() {
            true => Err(denied(faults::EMPTY_APP_AND_END_USER_ID)),
            false => Ok(target),
        }
    }

    async fn run(&self, ctx: &mut MessageContext, services: &Services) -> Outcome<()> {
        let target = attempt!(self.target(ctx, now_millis(services)));
        let (app, user) = (&target.app_id, &target.end_user);
        for mut access in tokens::access_of(services, app, user).await? {
            if target.covers(&access.app_id, &access.end_user, access.issued_at) {
                access.status = "revoked".into();
                access.revoke_reason = target.reason().into();
                tokens::save_access(services, &access).await?;
            }
        }
        if !self.cascade {
            return Ok(Ok(()));
        }
        for mut refresh in tokens::refresh_of(services, app, user).await? {
            if target.covers(&refresh.app_id, &refresh.end_user, refresh.issued_at) {
                refresh.status = "revoked".into();
                refresh.revoke_reason = target.reason().into();
                tokens::save_refresh(services, &refresh).await?;
            }
        }
        Ok(Ok(()))
    }
}

#[async_trait]
impl Policy for Revoke {
    async fn execute(&self, ctx: &mut MessageContext) -> Result<(), Fault> {
        let services = ctx.services()?;
        let outcome = self.run(ctx, &services).await;
        finish(ctx, &self.name, outcome)
    }
}
