//! The MuleSoft policies that are named and not translated, with the
//! reason and what to do by hand. A policy with no jump that is not in
//! this list is taken for a custom policy.

use super::jumps;
use super::policies::Raw;

const CUSTOM: &str = "a custom policy (Mule XML or Flex WebAssembly) is not translated; \
                      rewrite what it does by hand, usually as a JavaScript policy";

const LDAP: &str = "LDAP authentication is not translated: the gateway has no LDAP client. \
                    By hand: check the credentials with a ServiceCallout to a service that \
                    asks the directory, or keep the users in an encrypted KVM and use \
                    BasicAuthentication (Decode), KeyValueMapOperations and RaiseFault";

const BASIC: &str = "not translated yet: by hand, BasicAuthentication (Decode), a \
                     KeyValueMapOperations lookup of the user and a RaiseFault on a mismatch \
                     (gap G2 in docs/design/MIGRATION-KITS.md)";

const EXTERNAL_OAUTH: &str = "token enforcement against an external OAuth 2.0 provider is not \
                              translated. By hand: a ServiceCallout to the provider's \
                              introspection endpoint with the token, a RaiseFault (401) when \
                              its answer is not `active`, and LookupCache / PopulateCache to \
                              keep the answer for the token's life";

const SCHEMA: &str = "schema validation waits for the OASValidation policy (gap G1 in \
                      docs/design/MIGRATION-KITS.md); validate the body in the backend or by \
                      hand until then";

const CACHING: &str = "not translated yet: by hand, a ResponseCache with the same key and time \
                       to live (the cache key is composed differently)";

const NOT_TRANSLATED: &[(&str, &str)] = &[
    ("ldap-authentication", LDAP),
    ("ldap-security-manager", LDAP),
    ("http-basic-authentication", BASIC),
    ("external-oauth2-access-token-enforcement", EXTERNAL_OAUTH),
    ("oauth2-token-introspection", EXTERNAL_OAUTH),
    ("openidconnect-access-token-enforcement", EXTERNAL_OAUTH),
    ("openam-access-token-enforcement", EXTERNAL_OAUTH),
    ("pingfederate-access-token-enforcement", EXTERNAL_OAUTH),
    ("schema-validation", SCHEMA),
    ("json-schema-validation", SCHEMA),
    ("xml-schema-validation", SCHEMA),
    ("http-caching", CACHING),
];

/// Why the policy is not translated, if it is not.
pub fn refusal(raw: &Raw) -> Option<String> {
    let known = NOT_TRANSLATED.iter().find(|(name, _)| *name == raw.short());
    if let Some((_, reason)) = known {
        return Some(reason.to_string());
    }
    let jump = jumps::registry().get(raw.short());
    (raw.custom || jump.is_none()).then(|| CUSTOM.to_string())
}
