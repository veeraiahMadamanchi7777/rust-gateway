//! Fault catalog of the rate limiting policies (SpikeArrest, Quota,
//! ResetQuota), from their Apigee reference pages.

gw_kit::fault_catalog! { "policies.ratelimit" =>
    SPIKE_ARREST_VIOLATION: SpikeArrestViolation, 429, "Spike arrest violation. Allowed rate : {0}";
    FAILED_TO_RESOLVE_RATE: FailedToResolveSpikeArrestRate, 500, "Failed to resolve Spike Arrest Rate reference {0} in SpikeArrest policy {1}";
    INVALID_MESSAGE_WEIGHT: InvalidMessageWeight, 500, "Invalid message weight value {0}";
    QUOTA_VIOLATION: QuotaViolation, 429, "Rate limit quota violation. Quota limit  exceeded. Identifier : {0}";
    FAILED_TO_RESOLVE_INTERVAL: FailedToResolveQuotaIntervalReference, 500, "Failed to resolve quota interval reference {0} in quota policy {1}";
    FAILED_TO_RESOLVE_TIME_UNIT: FailedToResolveQuotaIntervalTimeUnitReference, 500, "Failed to resolve quota time unit reference {0} in quota policy {1}";
}

gw_kit::fault_catalog! { "policies.resetquota" =>
    INVALID_RL_POLICY: InvalidRLPolicy, 500, "Invalid rate limit policy {0}";
    FAILED_TO_RESOLVE_ALLOW_COUNT: FailedToResolveAllowCountRef, 500, "Failed to resolve allow count reference {0}";
    FAILED_TO_RESOLVE_RL_POLICY: FailedToResolveRLPolicy, 500, "Failed to resolve rate limit policy {0}";
}

/// The variable family of these policies: `ratelimit.<policy>.<field>`.
pub const FAMILY: &str = "ratelimit";
