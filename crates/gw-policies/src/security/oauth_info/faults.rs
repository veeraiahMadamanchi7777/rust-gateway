//! Fault catalogs of the token information policies, from their
//! reference pages. GetOAuthV2Info and SetOAuthV2Info answer 500 where
//! DeleteOAuthV2Info answers 401.

use gw_kit::FaultSpec;

pub mod info {
    gw_kit::fault_catalog! { "steps.oauth.v2", failed = "oauthV2" =>
        ACCESS_TOKEN_EXPIRED: access_token_expired, 500, "Access Token expired";
        AUTHORIZATION_CODE_EXPIRED: authorization_code_expired, 500, "Authorization Code expired";
        INVALID_ACCESS_TOKEN: invalid_access_token, 500, "Invalid Access Token";
        INVALID_REFRESH_TOKEN: invalid_refresh_token, 500, "Invalid Refresh Token";
        REFRESH_TOKEN_EXPIRED: refresh_token_expired, 500, "Refresh Token expired";
    }
}

pub mod delete {
    gw_kit::fault_catalog! { "steps.oauth.v2", failed = "oauthV2" =>
        INVALID_ACCESS_TOKEN: invalid_access_token, 401, "Invalid Access Token";
    }
}

gw_kit::fault_catalog! { "steps.oauth.v2", failed = "oauthV2" =>
    NO_PRODUCT_MATCH: InvalidAPICallAsNoApiProductMatchFound, 401, "Invalid API call as no apiproduct match found";
    INVALID_FUTURE_TIMESTAMP: InvalidFutureTimestamp, 500, "Timestamp is in the future.";
    INVALID_EARLY_TIMESTAMP: InvalidEarlyTimestamp, 500, "Timestamp is earlier than January 1, 2014.";
    INVALID_TIMESTAMP: InvalidTimestamp, 500, "Timestamp is invalid.";
    EMPTY_APP_AND_END_USER_ID: EmptyAppAndEndUserId, 500, "Both AppId and EndUserId cannot be empty.";
}

// These names hold a hyphen, which the catalog macro cannot write.
const PREFIX: &str = "steps.oauth.v2";
pub const INVALID_CLIENT_ID: FaultSpec = FaultSpec::new(
    PREFIX,
    "invalid_client-invalid_client_id",
    500,
    "ClientId is Invalid",
)
.failed_as(crate::security::faults::FAMILY);
pub const INVALID_CODE: FaultSpec = FaultSpec::new(
    PREFIX,
    "invalid_request-authorization_code_invalid",
    500,
    "Invalid Authorization Code",
)
.failed_as(crate::security::faults::FAMILY);
pub const INVALID_CODE_ON_DELETE: FaultSpec = FaultSpec::new(
    PREFIX,
    "invalid_request-authorization_code_invalid",
    401,
    "Invalid Authorization Code",
)
.failed_as(crate::security::faults::FAMILY);
