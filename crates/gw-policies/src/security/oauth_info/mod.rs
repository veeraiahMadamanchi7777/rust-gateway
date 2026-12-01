//! The token information policies that go with OAuthV2:
//! GetOAuthV2Info, SetOAuthV2Info, DeleteOAuthV2Info and RevokeOAuthV2.

pub mod delete;
mod faults;
pub mod get;
mod profile;
pub mod revoke;
pub mod set;
mod subject;

use crate::security::oauth_v2::Refusal;
use gw_core::ports::StoreResult;
use gw_core::{Fault, MessageContext};
use gw_kit::store_fault;

/// The result of a policy: done, refused, or the store failed.
type Outcome<T> = StoreResult<Result<T, Refusal>>;

/// Turn an outcome into the policy's result, setting the
/// `oauthV2.<policy>.*` fault variables on a refusal.
fn finish(ctx: &mut MessageContext, policy: &str, outcome: Outcome<()>) -> Result<(), Fault> {
    match outcome.map_err(|e| store_fault(policy, e))? {
        Ok(()) => Ok(()),
        Err(refusal) => Err(refusal.plain_fault(ctx, policy)),
    }
}
