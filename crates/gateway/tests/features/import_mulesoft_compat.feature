# The realistic MuleSoft configurations in compat/mulesoft, imported
# unchanged: a Flex Gateway local-mode configuration and an API Manager
# API exported with its policies, SLA tiers, contracts and applications.
# These pin the three lists of the report and the exit code
# (docs/design/MIGRATION-KITS.md, rule 1); each list has something in it.
@kit-mulesoft
Feature: import mulesoft translates the compat configurations

  # MuleSoft: flex-local-configuration-reference-guide.adoc (ApiInstance, Service, PolicyBinding, Configuration, Extension)
  @assumed
  # Assumed: compat/mulesoft/flex-local was written before the docs were read: its services `ref` is not documented and client-id-enforcement is documented for connected mode only; the expectations are those of the single-policy scenarios
  Scenario: The Flex Gateway local-mode configuration
    When I import the MuleSoft export "compat/mulesoft/flex-local"
    Then the import exit code is 1
    And the import report lists "API instance orders" as "translated"
    And the import report lists "API instance catalog" as "translated"
    And the import report lists "Service catalog-backend" as "translated"
    And the import report lists "Extension tenant-header-v1-0-impl" as "translated"
    And the import report lists "policy cors (API instance orders)" as "translated"
    And the import report lists "policy client-id-enforcement (binding orders-client-id)" as "translated"
    And the import report lists "policy rate-limiting (binding orders-rate-limit)" as "translated"
    And the import report lists "policy ip-allowlist (binding catalog-admin-allowlist)" as "translated"
    And the import report lists "policy header-injection (binding catalog-response-headers, proxy catalog)" as "translated"
    And the import report lists "policy header-injection (binding catalog-response-headers, proxy catalog-upstream)" as "translated"
    And the import report lists "Configuration logging-config" as "approximated"
    And the import report lists "policy spike-control (binding orders-spike-control)" as "approximated"
    And the import report lists "policy tenant-header-v1-0-impl (binding catalog-tenant)" as "not translated"
    And the import report mentions "Summary: 10 translated, 2 approximated, 1 not translated"
    And every imported bundle passes migrate-check
    When I deploy the import to "test"
    And I send GET /catalog/items/1
    Then the response status is 200
    And the gateway called the URL "https://catalog.internal.example.com/api/v2/items/1"
    And the response header "x-served-by" is "flex-gateway"
    When I send POST /catalog/items/1 with body:
      """
      {}
      """
    Then the response status is 404
    When I send GET /catalog/admin/users
    Then the response status is 403
    When I send GET /orders/1
    Then the response status is 401

  # MuleSoft: defining-sla-tiers.adoc
  # MuleSoft: policies-included-rate-limiting-sla.adoc
  @assumed
  # Assumed: compat/mulesoft/api-manager was written without MuleSoft's API Manager JSON, which the docs do not show; the expectations are those of the single-policy scenarios
  Scenario: The API Manager export of one API
    When I import the MuleSoft export "compat/mulesoft/api-manager"
    Then the import exit code is 1
    And the import report lists "API payments-api" as "translated"
    And the import report lists "policy header-removal (API payments-api)" as "translated"
    And the import report lists "SLA tier Gold" as "translated"
    And the import report lists "application Checkout" as "translated"
    And the import report lists "application Mobile Trial" as "translated"
    And the import report lists "policy rate-limiting-sla-based (API payments-api)" as "approximated"
    And the import report lists "policy json-threat-protection (API payments-api)" as "translated"
    And the import report lists "policy message-logging (API payments-api)" as "approximated"
    And the import report lists "SLA tier Free" as "approximated"
    And the import report lists "policy audit-to-kafka (API payments-api)" as "not translated"
    And the import report mentions "Summary: 6 translated, 3 approximated, 1 not translated"
    And the import report mentions "2 credential(s)"
    And the import report does not mention "9cB1e4F7a2D5c8B3e6A9d2C5f8B1e4D7"
    And no imported bundle contains "9cB1e4F7a2D5c8B3e6A9d2C5f8B1e4D7"
    And the imported file "config/org/importKeys.json" contains "9cB1e4F7a2D5c8B3e6A9d2C5f8B1e4D7"
    And every imported bundle passes migrate-check
    When I deploy the import to "test"
    And I send GET /payments/charges/1
    Then the response status is 401
    Given the request header "client_id" is "e3b0c44298fc1c149afbf4c8996fb924"
    When I send GET /payments/charges/1
    Then the response status is 200
    And the gateway called the URL "https://payments.internal.example.com/api/charges/1"
