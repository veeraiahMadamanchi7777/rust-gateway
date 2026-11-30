//! Paths below `/v1/organizations/{org}`, and the check that `{org}` is
//! the organization this gateway serves.

use crate::error::{ApiError, ApiResult};
use crate::state::MgmtState;

/// The full route for a path below the organization.
pub fn org(rest: &str) -> String {
    format!("/v1/organizations/{{org}}{rest}")
}

/// The full route for a path below an environment.
pub fn env(rest: &str) -> String {
    org(&format!("/environments/{{env}}{rest}"))
}

pub fn check_org(state: &MgmtState, org: &str) -> ApiResult<()> {
    if org == state.organization {
        Ok(())
    } else {
        Err(ApiError::not_found(format!("organization {org}")))
    }
}
