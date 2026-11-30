//! Environment groups and the environments attached to them.

use super::StoreLoader;
use crate::records::{Attachment, EnvGroup};
use gw_core::ports::{EntityKind, Scope};
use gw_runtime::LoadError;

impl StoreLoader {
    /// Attachments to environments that do not exist are left out, so a
    /// stale attachment cannot fail the whole deployment.
    pub(crate) async fn env_groups(
        &self,
        environments: &[String],
    ) -> Result<Vec<gw_runtime::EnvGroup>, LoadError> {
        let org = Scope::Organization;
        let groups = self.list::<EnvGroup>(&org, EntityKind::EnvGroup).await?;
        let attachments = self.list::<Attachment>(&org, EntityKind::EnvGroupAttachment);
        let attachments = attachments.await?;
        let groups = groups.into_iter().map(|(name, group)| {
            let attached = attachments.iter().map(|(_, a)| a);
            let attached = attached.filter(|a| a.envgroup == name);
            let known = attached.filter(|a| environments.contains(&a.environment));
            gw_runtime::EnvGroup {
                environments: known.map(|a| a.environment.clone()).collect(),
                hostnames: group.hostnames,
                name,
            }
        });
        Ok(groups.collect())
    }
}
