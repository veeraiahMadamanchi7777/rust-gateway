# MuleSoft policies the kit names and does not translate, each with the
# reason and what to do by hand (docs/design/MIGRATION-KITS.md, rule 1).
# The import still writes everything else, and exits 1.
@kit-mulesoft
Feature: import mulesoft names the policies it does not translate

  # MuleSoft: docs.mulesoft.com/gateway/latest/policies-custom-flex-getting-started (Extension, custom policy bindings)
  @assumed
  # Assumed: MuleSoft docs not reachable from the build environment; a custom Flex policy is defined by an Extension resource and bound by name
  Scenario: A custom policy is not translated, and the rest of the API is
    Given this MuleSoft export:
      """
      apiVersion: gateway.mulesoft.com/v1alpha1
      kind: Extension
      metadata: {name: add-tenant-v1-0-impl}
      spec:
        extends: [{name: extension-definition}]
      ---
      apiVersion: gateway.mulesoft.com/v1alpha1
      kind: ApiInstance
      metadata: {name: orders}
      spec:
        address: http://0.0.0.0:8081/orders
        services:
          backend: {address: "https://orders.internal.example.com"}
        policies:
        - policyRef: {name: add-tenant-v1-0-impl}
          config: {tenant: acme}
        - policyRef: {name: my-wasm-policy}
          config: {}
      """
    When I import it
    Then the import exit code is 1
    And the import report lists "policy add-tenant-v1-0-impl (API instance orders)" as "not translated"
    And the import report lists "policy my-wasm-policy (API instance orders)" as "not translated"
    And the import report mentions "custom policy (Mule XML or Flex WebAssembly)"
    And the import report lists "Extension add-tenant-v1-0-impl" as "translated"
    And every imported bundle passes migrate-check
    When I deploy the import to "test"
    And I send GET /orders/1
    Then the response status is 200

  # MuleSoft: docs.mulesoft.com/mule-gateway/policies-included-ldap-security-manager
  # MuleSoft: docs.mulesoft.com/mule-gateway/policies-included-openid-connect-access-token-enforcement
  # MuleSoft: docs.mulesoft.com/gateway/latest/policies-included-oauth-token-introspection
  # MuleSoft: docs.mulesoft.com/mule-gateway/policies-included-json-schema-validation
  @assumed
  # Assumed: MuleSoft docs not reachable from the build environment; these policies check credentials against an LDAP server or an external OAuth 2.0 provider, or validate bodies against a schema
  Scenario: LDAP authentication, external OAuth 2.0 token enforcement and schema validation are named with what to do
    Given this MuleSoft export:
      """
      apiVersion: gateway.mulesoft.com/v1alpha1
      kind: ApiInstance
      metadata: {name: orders}
      spec:
        address: http://0.0.0.0:8081/orders
        services:
          backend: {address: "https://orders.internal.example.com"}
        policies:
        - policyRef: {name: ldap-authentication-flex}
          config: {ldapServerURL: "ldap://ldap.example.com:389"}
        - policyRef: {name: oauth2-token-introspection-flex}
          config: {introspectionURL: "https://idp.example.com/introspect"}
        - policyRef: {name: schema-validation-flex}
          config: {}
      """
    When I import it
    Then the import exit code is 1
    And the import report lists "policy ldap-authentication (API instance orders)" as "not translated"
    And the import report lists "policy oauth2-token-introspection (API instance orders)" as "not translated"
    And the import report mentions "ServiceCallout to the provider's introspection endpoint"
    And the import report lists "policy schema-validation (API instance orders)" as "not translated"
    And the import report mentions "OASValidation"
    And every imported bundle passes migrate-check
