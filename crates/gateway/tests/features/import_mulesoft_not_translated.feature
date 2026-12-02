# MuleSoft policies the kit names and does not translate, each with the
# reason and what to do by hand (docs/design/MIGRATION-KITS.md, rule 1).
# The import still writes everything else, and exits 1.
@kit-mulesoft
Feature: import mulesoft names the policies it does not translate

  # MuleSoft: flex-local-deploy-custom-policy.adoc (an Extension resource defines a custom policy; a PolicyBinding names it)
  # MuleSoft: policies-custom-overview.adoc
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

  # MuleSoft: policies-included-basic-auth-ldap.adoc (ldap-authentication-flex)
  # MuleSoft: policies-included-oauth-token-introspection.adoc (oauth2-token-introspection-flex)
  @assumed
  # Assumed: `schema-validation-flex` is not a name the docs use (they document spec-validation-flex); the kit names it with the policies it does not translate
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

  # MuleSoft: policies-included-schema-validation.adoc (spec-validation-flex: source inline, spec, apiBasePath, blockOperation)
  # MuleSoft: policies-included-injection-protection.adoc (injection-protection-flex: builtInProtections sql and xss, whose patterns are not published)
  # MuleSoft: policies-included-dataweave-request-filter.adoc (dataweave-request-filter-flex)
  # MuleSoft: policies-included-external-authorization.adoc (native-ext-authz-flex)
  # MuleSoft: policies-included-openid-token-enforcement.adoc (openidconnect-access-token-enforcement-flex)
  Scenario: Documented policies the kit does not translate are named with their page and what to do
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
        - policyRef: {name: spec-validation-flex}
          config: {source: inline, apiBasePath: /, blockOperation: true, spec: "{}"}
        - policyRef: {name: injection-protection-flex}
          config: {builtInProtections: [sql, xss], protectPathAndQuery: true, protectHeaders: false, protectBody: true, rejectRequests: true}
        - policyRef: {name: dataweave-request-filter-flex}
          config: {}
        - policyRef: {name: native-ext-authz-flex}
          config: {}
        - policyRef: {name: openidconnect-access-token-enforcement-flex}
          config: {}
      """
    When I import it
    Then the import exit code is 1
    And the import report lists "policy spec-validation (API instance orders)" as "not translated"
    And the import report mentions "OASValidation policy (OASResource oas://<name>.json)"
    And the import report lists "policy injection-protection (API instance orders)" as "not translated"
    And the import report mentions "does not publish the patterns"
    And the import report lists "policy dataweave-request-filter (API instance orders)" as "not translated"
    And the import report lists "policy native-ext-authz (API instance orders)" as "not translated"
    And the import report lists "policy openidconnect-access-token-enforcement (API instance orders)" as "not translated"
    And the import report mentions "policies-included-openid-token-enforcement.adoc"
    And every imported bundle passes migrate-check
