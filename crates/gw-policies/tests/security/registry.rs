use gw_core::PolicyRegistry;

#[test]
fn every_traffic_and_security_policy_is_registered() {
    let mut registry = PolicyRegistry::default();
    gw_policies::traffic::register(&mut registry);
    gw_policies::security::register(&mut registry);
    let expected = [
        "AccessControl",
        "BasicAuthentication",
        "CORS",
        "DecodeJWT",
        "DeleteOAuthV2Info",
        "GenerateJWT",
        "GetOAuthV2Info",
        "HMAC",
        "InvalidateCache",
        "JSONThreatProtection",
        "LookupCache",
        "OAuthV2",
        "PopulateCache",
        "Quota",
        "RegularExpressionProtection",
        "ResetQuota",
        "ResponseCache",
        "RevokeOAuthV2",
        "SetOAuthV2Info",
        "SpikeArrest",
        "VerifyAPIKey",
        "VerifyJWT",
        "XMLThreatProtection",
    ];
    let registered: Vec<&str> = registry.kinds().collect();
    assert_eq!(registered, expected);
}
