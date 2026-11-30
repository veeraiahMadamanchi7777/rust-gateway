//! Puts the periodic version check behind the change feed, as the
//! configuration asks (`version_check_seconds`).

use crate::config::GatewayConfig;
use gw_control::VersionCheck;
use gw_core::ports::{ChangeStream, EntityStore};
use std::sync::Arc;
use std::time::Duration;

impl GatewayConfig {
    /// `changes`, plus the changes the feed lost when the check is on.
    pub fn version_check(
        &self,
        changes: Box<dyn ChangeStream>,
        entities: Arc<dyn EntityStore>,
    ) -> Box<dyn ChangeStream> {
        if self.version_check_seconds == 0 {
            return changes;
        }
        let every = Duration::from_secs(self.version_check_seconds);
        Box::new(VersionCheck::new(
            changes,
            entities,
            &self.organization,
            every,
        ))
    }
}
