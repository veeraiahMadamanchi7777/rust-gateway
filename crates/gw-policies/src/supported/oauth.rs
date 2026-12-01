//! What the OAuth policies read from their configuration (OAuthV2 and
//! the token information policies). Update the entry in the same change
//! that makes a policy read something new.
//!
//! Not read, so reported: OAuthV2 `GenerateErrorResponse`,
//! `CacheExpiryInSeconds` (tokens are read from the store on every
//! call; there is no token cache) and `GenerateResponse/Format`.

use super::PolicySupport;

pub const POLICIES: &[PolicySupport] = &[
    PolicySupport {
        kind: "GetOAuthV2Info",
        reads: &[
            "AccessToken",
            "AccessToken@ref",
            "RefreshToken",
            "RefreshToken@ref",
            "AuthorizationCode",
            "AuthorizationCode@ref",
            "ClientId",
            "ClientId@ref",
            "IgnoreAccessTokenStatus",
        ],
    },
    PolicySupport {
        kind: "SetOAuthV2Info",
        reads: &[
            "AccessToken",
            "AccessToken@ref",
            "Attributes",
            "Attribute",
            "Attribute@name",
            "Attribute@ref",
        ],
    },
    PolicySupport {
        kind: "DeleteOAuthV2Info",
        // `<Attributes/>` is in Apigee's own sample and configures nothing.
        reads: &[
            "AccessToken",
            "AccessToken@ref",
            "AuthorizationCode",
            "AuthorizationCode@ref",
            "Attributes",
        ],
    },
    PolicySupport {
        kind: "RevokeOAuthV2",
        reads: &[
            "AppId",
            "AppId@ref",
            "EndUserId",
            "EndUserId@ref",
            "RevokeBeforeTimestamp",
            "RevokeBeforeTimestamp@ref",
            "Cascade",
        ],
    },
    PolicySupport {
        kind: "OAuthV2",
        reads: &[
            "Operation",
            "ExpiresIn",
            "ExpiresIn@ref",
            "RefreshTokenExpiresIn",
            "RefreshTokenExpiresIn@ref",
            "SupportedGrantTypes",
            "GrantType",
            "GenerateResponse",
            "GenerateResponse@enabled",
            "Attributes",
            "Attribute",
            "Attribute@name",
            "Attribute@ref",
            "Attribute@display",
            "Scope",
            "AccessTokenPrefix",
            "CacheExpiryInSeconds",
            "CacheExpiryInSeconds@ref",
            "ClientId",
            "UserName",
            "PassWord",
            "RefreshToken",
            "AccessToken",
            "AppEndUser",
            "Code",
            "RedirectUri",
            "ResponseType",
            "State",
            "ReuseRefreshToken",
            "RFCCompliantRequestResponse",
            "ExternalAuthorization",
            "StoreToken",
            "ExternalAccessToken",
            "ExternalRefreshToken",
            "ExternalAuthorizationCode",
            "Tokens",
            "Token",
            "Token@type",
            "Token@cascade",
            "Algorithm",
            "SecretKey",
            "PrivateKey",
            "PublicKey",
            "Value",
            "Value@ref",
        ],
    },
];
