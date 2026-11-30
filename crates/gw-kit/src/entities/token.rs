use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Record name prefix of a [`RefreshToken`].
pub const REFRESH_PREFIX: &str = "refresh:";

/// An OAuth 2.0 access token issued by the OAuthV2 policy. Times are
/// epoch milliseconds.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct AccessToken {
    pub access_token: String,
    /// Always `BearerToken`.
    pub token_type: String,
    /// `approved` or `revoked`.
    pub status: String,
    /// The consumer key of the app the token was issued to.
    pub client_id: String,
    pub issued_at: i64,
    pub expires_at: i64,
    /// Space-separated scopes.
    pub scope: String,
    /// `client_credentials`, `password` or `refresh_token`... as granted.
    pub grant_type: String,
    /// The resource owner, for the password grant.
    pub end_user: String,
    pub refresh_token: String,
    pub refresh_count: u32,
    /// Custom attributes set with `<Attributes>`.
    pub attributes: BTreeMap<String, String>,
}

/// A refresh token; it names the access token it was issued with.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct RefreshToken {
    pub refresh_token: String,
    /// `approved` or `revoked`.
    pub status: String,
    pub client_id: String,
    pub access_token: String,
    pub issued_at: i64,
    /// Zero or negative means the token never expires.
    pub expires_at: i64,
    pub scope: String,
    pub end_user: String,
    pub refresh_count: u32,
    pub attributes: BTreeMap<String, String>,
}
