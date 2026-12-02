//! Fault catalog of API key and OAuth verification, from the VerifyAPIKey
//! and OAuthV2 reference pages.

use gw_kit::FaultSpec;

gw_kit::fault_catalog! { "oauth.v2", failed = "oauthV2" =>
    FAILED_TO_RESOLVE_API_KEY: FailedToResolveAPIKey, 401, "Failed to resolve API Key variable {0}";
    INVALID_API_KEY: InvalidApiKey, 401, "Invalid ApiKey";
    INVALID_API_KEY_FOR_RESOURCE: InvalidApiKeyForGivenResource, 401, "Invalid ApiKey for given resource";
    API_KEY_NOT_APPROVED: ApiKeyNotApproved, 401, "API Key is not approved";
}

const KEY_MANAGEMENT: &str = "keymanagement.service";

pub const MISSING_PRODUCT_ASSOCIATION: FaultSpec = FaultSpec::new(
    KEY_MANAGEMENT,
    "consumer_key_missing_api_product_association",
    400,
    "The application credential is missing an API product association",
)
.failed_as(FAMILY);
pub const APP_NOT_APPROVED: FaultSpec = FaultSpec::new(
    KEY_MANAGEMENT,
    "invalid_client-app_not_approved",
    401,
    "Invalid ApiKey for given resource: the app is not approved",
)
.failed_as(FAMILY);
pub const DEVELOPER_NOT_ACTIVE: FaultSpec = FaultSpec::new(
    KEY_MANAGEMENT,
    "DeveloperStatusNotActive",
    401,
    "Developer Status is not Active",
)
.failed_as(FAMILY);

/// The variable family both verification policies report failure under:
/// `oauthV2.<policy>.failed`.
pub const FAMILY: &str = "oauthV2";
