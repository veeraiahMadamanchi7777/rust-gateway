//! The step library, one file per group. Cucumber collects the steps by
//! itself: a new step is a function with a `#[given]`, `#[when]` or
//! `#[then]` attribute, here or in the crate that needs it. The catalogue
//! is in `docs/design/BDD.md`; keep it in step with these files.

pub mod apply;
pub mod backend;
pub mod backend_received;
pub mod bundles;
pub mod cli;
pub mod consumers;
pub mod convert;
pub mod files;
pub mod header_values;
pub mod inline;
pub mod inline_short;
pub mod management;
pub mod management_keep;
pub mod management_lists;
pub mod mgmt_tokens;
pub mod migration;
pub mod oauth_consumers;
pub mod redirects;
pub mod reload;
pub mod requests;
pub mod responses;
pub mod second_process;
pub mod time;
pub mod token_shape;
