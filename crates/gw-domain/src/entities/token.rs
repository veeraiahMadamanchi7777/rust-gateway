use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Record name prefix of a [`RefreshToken`].
pub const REFRESH_PREFIX: &str = "refresh:";
/// Record name prefix of an [`AuthorizationCode`].
pub const CODE_PREFIX: &str = "code:";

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
    /// The app end user id (`<AppEndUser>`), reported as `app_enduser`.
    pub end_user: String,
    pub refresh_token: String,
    pub refresh_count: u32,
    /// Custom attributes set with `<Attributes>`.
    pub attributes: BTreeMap<String, String>,
    /// The id of the app the token was issued to (`application_name`).
    pub app_id: String,
    /// Why a revoked token was revoked: `TOKEN_REVOKED`, `REVOKED_BY_APP`,
    /// `REVOKED_BY_ENDUSER` or `REVOKED_BY_APP_ENDUSER`; empty otherwise.
    pub revoke_reason: String,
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
    pub app_id: String,
    pub revoke_reason: String,
    /// The grant the token pair was first issued for.
    pub grant_type: String,
    /// True when the access token issued with it is a JWT, which is not
    /// stored; `access_token` is then empty.
    pub jwt_access_token: bool,
}

/// An authorization code issued by GenerateAuthorizationCode, waiting to
/// be exchanged for an access token. Times are epoch milliseconds.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct AuthorizationCode {
    pub code: String,
    pub client_id: String,
    pub app_id: String,
    /// Where the code was sent: the request's `redirect_uri`, or the
    /// app's callback URL.
    pub redirect_uri: String,
    /// True when the authorization request carried a `redirect_uri`, so
    /// the token request has to repeat it.
    pub redirect_uri_sent: bool,
    pub scope: String,
    pub end_user: String,
    pub issued_at: i64,
    pub expires_at: i64,
    /// Custom attributes; the access token issued for the code inherits them.
    pub attributes: BTreeMap<String, String>,
}
