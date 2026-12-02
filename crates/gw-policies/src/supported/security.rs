//! What the security policies read from their configuration. Update the
//! entry in the same change that makes a policy read something new.

use super::PolicySupport;

pub const POLICIES: &[PolicySupport] = &[
    PolicySupport {
        kind: "AccessControl",
        reads: &[
            "IPRules",
            "IPRules@noRuleMatchAction",
            "IPRules/MatchRule",
            "IPRules/MatchRule@action",
            "IPRules/MatchRule/SourceAddress",
            "IPRules/MatchRule/SourceAddress@mask",
            "ValidateBasedOn",
            "ClientIPVariable",
            "IgnoreTrueClientIPHeader",
        ],
    },
    PolicySupport {
        kind: "BasicAuthentication",
        reads: &[
            "Operation",
            "User",
            "User@ref",
            "Password",
            "Password@ref",
            "AssignTo",
            "AssignTo@createNew",
            "Source",
            "IgnoreUnresolvedVariables",
        ],
    },
    PolicySupport {
        kind: "CORS",
        reads: &[
            "AllowOrigins",
            "AllowMethods",
            "AllowHeaders",
            "ExposeHeaders",
            "MaxAge",
            "AllowCredentials",
            "GeneratePreflightResponse",
            "IgnoreUnresolvedVariables",
        ],
    },
    PolicySupport {
        kind: "HMAC",
        reads: &[
            "Algorithm",
            "SecretKey",
            "SecretKey@ref",
            "SecretKey@encoding",
            "Message",
            "Message@ref",
            "IgnoreUnresolvedVariables",
            "Output",
            "Output@encoding",
            "VerificationValue",
            "VerificationValue@ref",
            "VerificationValue@encoding",
        ],
    },
    PolicySupport {
        kind: "JSONThreatProtection",
        reads: &[
            "Source",
            "ArrayElementCount",
            "ContainerDepth",
            "ObjectEntryCount",
            "ObjectEntryNameLength",
            "StringValueLength",
        ],
    },
    PolicySupport {
        kind: "VerifyAPIKey",
        reads: &[
            "APIKey",
            "APIKey@ref",
            "CacheExpiryInSeconds",
            "CacheExpiryInSeconds@ref",
        ],
    },
];
