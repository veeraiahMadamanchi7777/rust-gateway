//! Fault catalog of the rate limiting policies (SpikeArrest, Quota,
//! ResetQuota), from their Apigee reference pages.

gw_kit::fault_catalog! { "policies.ratelimit" =>
    SPIKE_ARREST_VIOLATION: SpikeArrestViolation, 429, "Spike arrest violation. Allowed rate : {0}";
    FAILED_TO_RESOLVE_RATE: FailedToResolveSpikeArrestRate, 500, "Failed to resolve Spike Arrest Rate reference {0} in SpikeArrest policy {1}";
    INVALID_MESSAGE_WEIGHT: InvalidMessageWeight, 500, "Invalid message weight value {0}";
}

/// The variable family of these policies: `ratelimit.<policy>.<field>`.
pub const FAMILY: &str = "ratelimit";
