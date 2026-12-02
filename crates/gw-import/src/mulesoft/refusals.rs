//! The MuleSoft policies that are named and not translated, with the
//! reason, the documentation page and what to do by hand. A policy with
//! no jump that is not in this list is a custom policy, or one MuleSoft
//! documents for connected mode only (the AI, MCP and A2A policies, the
//! health check), whose API Manager names the kit does not know.

use super::jumps;
use super::policies::Raw;

const CUSTOM: &str = "not a policy the kit translates or names: a custom policy (Mule XML or \
                      Flex WebAssembly), or one of MuleSoft's connected-mode policies (AI, MCP, \
                      A2A, health check; policies-included-directory.adoc); rewrite what it \
                      does by hand, usually as a JavaScript policy";

const LDAP: &str = "LDAP authentication is not translated: the gateway has no LDAP client \
                    (policies-included-basic-auth-ldap.adoc). By hand: check the credentials \
                    with a ServiceCallout to a service that asks the directory, or keep the \
                    users in an encrypted KVM and use BasicAuthentication (Decode), \
                    KeyValueMapOperations and RaiseFault";

const EXTERNAL_OAUTH: &str = "token enforcement against an external OAuth 2.0 provider is not \
                              translated (policies-included-oauth-token-introspection.adoc, \
                              policies-included-openid-token-enforcement.adoc). By hand: a \
                              ServiceCallout to the provider's introspection endpoint with the \
                              token, a RaiseFault (401) when its answer is not `active`, and \
                              LookupCache / PopulateCache to keep the answer for the token's life";

const SCHEMA: &str = "schema validation is not translated yet: the kit writes no resource files \
                      (policies-included-schema-validation.adoc). By hand: save the inline \
                      `spec` as apiproxy/resources/oas/<name>.json and add an OASValidation \
                      policy (OASResource oas://<name>.json) on the request; `blockOperation` \
                      false only logs";

const SOAP: &str = "SOAP schema validation is not translated \
                    (policies-included-soap-schema-validation.adoc); by hand: a \
                    MessageValidation policy with the WSDL or XSD as a resource";

const INJECTION: &str = "injection protection is not translated: MuleSoft does not publish the \
                         patterns of its built-in sql and xss protections \
                         (policies-included-injection-protection.adoc). By hand: a \
                         RegularExpressionProtection with patterns of your own and those of \
                         customProtections";

const DATAWEAVE: &str = "DataWeave logic is not translated (policies-included-dataweave-*.adoc): \
                         rewrite it by hand with AssignMessage, a condition and RaiseFault, or \
                         JavaScript";

const EXTERNAL: &str = "a call to an external authorization or processing service is not \
                        translated (policies-included-external-authorization.adoc, \
                        policies-included-external-processing.adoc); by hand: a ServiceCallout";

const LISTENER: &str = "listener and tracing settings are the gateway's own configuration, not a \
                        proxy policy (policies-included-tls.adoc, policies-included-tracing.adoc, \
                        policies-included-stream-idle-timeout.adoc): set them on the gateway";

const NOT_TRANSLATED: &[(&str, &str)] = &[
    ("ldap-authentication", LDAP),
    ("ldap-security-manager", LDAP),
    ("external-oauth2-access-token-enforcement", EXTERNAL_OAUTH),
    ("oauth2-token-introspection", EXTERNAL_OAUTH),
    ("openidconnect-access-token-enforcement", EXTERNAL_OAUTH),
    ("openam-access-token-enforcement", EXTERNAL_OAUTH),
    ("pingfederate-access-token-enforcement", EXTERNAL_OAUTH),
    ("spec-validation", SCHEMA),
    ("schema-validation", SCHEMA),
    ("json-schema-validation", SCHEMA),
    ("xml-schema-validation", SCHEMA),
    ("soap-validation", SOAP),
    ("injection-protection", INJECTION),
    ("dataweave-body-transformation", DATAWEAVE),
    ("dataweave-headers-transformation", DATAWEAVE),
    ("dataweave-request-filter", DATAWEAVE),
    ("native-ext-authz", EXTERNAL),
    ("native-ext-proc", EXTERNAL),
    ("tls", LISTENER),
    ("tracing", LISTENER),
    ("stream-idle-timeout", LISTENER),
];

/// Why the policy is not translated, if it is not.
pub fn refusal(raw: &Raw) -> Option<String> {
    if raw.short() == super::timeout::POLICY {
        return None;
    }
    let known = NOT_TRANSLATED.iter().find(|(name, _)| *name == raw.short());
    if let Some((_, reason)) = known {
        return Some(reason.to_string());
    }
    let jump = jumps::registry().get(raw.short());
    (raw.custom || jump.is_none()).then(|| CUSTOM.to_string())
}
