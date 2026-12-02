//! The config plugin's `apigee.config.options`, and the client the
//! writes go through, which knows whether a resource that exists is
//! replaced (`update`) or left as it is (`create`).

use crate::client::MgmtClient;
use std::ops::Deref;
use std::str::FromStr;

/// What `apply` does with the configuration (the plugin's README,
/// "Options"). Without the option this gateway updates, as it always
/// has; the plugin itself does nothing.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, clap::ValueEnum)]
pub enum Options {
    /// No action.
    None,
    /// Create when not found; what exists is not changed.
    Create,
    /// Update when found, create when not found.
    #[default]
    Update,
    /// Delete everything the configuration lists.
    Delete,
    /// Delete and recreate.
    Sync,
}

impl FromStr for Options {
    type Err = String;

    fn from_str(text: &str) -> Result<Self, String> {
        <Options as clap::ValueEnum>::from_str(text, true)
    }
}

/// The management API client, and whether a resource that exists is
/// replaced.
pub(crate) struct Writer<'a> {
    client: &'a MgmtClient,
    pub replace: bool,
}

impl<'a> Writer<'a> {
    pub fn new(client: &'a MgmtClient, replace: bool) -> Self {
        Writer { client, replace }
    }
}

impl Deref for Writer<'_> {
    type Target = MgmtClient;

    fn deref(&self) -> &MgmtClient {
        self.client
    }
}
