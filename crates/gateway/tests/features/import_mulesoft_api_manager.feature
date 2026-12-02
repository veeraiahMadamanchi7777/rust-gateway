# `rust-gateway import mulesoft` also reads API Manager's JSON for one API
# instance, as the Anypoint Platform API returns it (docs/design/
# MIGRATION-KITS.md lists the calls): the API, its policies, its SLA
# tiers, its contracts and the client applications. Applications become
# developers and apps whose key is the client id; each SLA tier becomes an
# API product with its quota. The files are given here as one YAML stream
# of JSON documents; a directory of the separate files reads the same.
# The API Manager documentation source (mulesoft__docs-api-manager) describes
# the UI and names a few endpoints (limits.adoc), but shows none of these
# JSON shapes, so the scenarios stay @assumed; what the docs do state
# (SLA tiers with several limits and an approval type, 401 and 429 of the
# SLA-based policy) is cited.
@kit-mulesoft
Feature: import mulesoft translates an API Manager API with its contracts and SLA tiers

  # MuleSoft: policies-included-rate-limiting-sla.adoc (one algorithm per contract; a client without a contract is refused; 401 - invalid client credentials; 429 - Quota exceeded)
  # MuleSoft: defining-sla-tiers.adoc (a tier has one or more limits and an automatic or manual approval)
  @assumed @jump-mulesoft-rate-limiting-sla-based
  # Assumed: the JSON of /tiers, /contracts, /policies and the applications (field names such as limits, timePeriodInMilliseconds, approvalType, applicationId, clientId) is not in the docs available
  Scenario: SLA tiers become API products and each application its tier's quota
    Given this MuleSoft export:
      """
      {"id": 18012345, "assetId": "orders-api", "assetVersion": "1.0.0", "productVersion": "v1",
       "instanceLabel": "orders", "technology": "mule4", "status": "active",
       "endpoint": {"type": "rest-api", "uri": "https://orders.internal.example.com/v1",
                    "proxyUri": "http://0.0.0.0:8081/orders", "isCloudHub": false,
                    "deploymentType": "HY", "muleVersion4OrAbove": true}}
      ---
      {"policies": [
        {"id": 4001, "policyTemplateId": "296434", "order": 1, "disabled": false, "pointcutData": null,
         "template": {"groupId": "68ef9520-24e9-4cf2-b2f5-620025690913", "assetId": "rate-limiting-sla-based", "assetVersion": "1.3.0"},
         "configurationData": {"credentialsOriginHasHttpBasicAuthenticationHeader": "customExpression",
                               "clientIdExpression": "#[attributes.headers['client_id']]",
                               "clientSecretExpression": "#[attributes.headers['client_secret']]",
                               "exposeHeaders": false, "clusterizable": true}}]}
      ---
      {"tiers": [
        {"id": 501, "name": "Gold", "description": "For partners", "status": "ACTIVE", "autoApprove": true,
         "limits": [{"maximumRequests": 3, "timePeriodInMilliseconds": 60000, "visible": true}]},
        {"id": 502, "name": "Bronze", "status": "ACTIVE", "autoApprove": false,
         "limits": [{"maximumRequests": 1, "timePeriodInMilliseconds": 60000, "visible": true}]}],
       "total": 2}
      ---
      {"contracts": [
        {"id": 9001, "status": "APPROVED", "applicationId": 7001, "tierId": 501,
         "application": {"id": 7001, "name": "Shop", "clientId": "3f1c2a7e9b8d4c6fa1e2d3c4b5a69788"}},
        {"id": 9002, "status": "APPROVED", "applicationId": 7002, "tierId": 502,
         "application": {"id": 7002, "name": "Kiosk", "clientId": "7a8b9c0d1e2f3a4b5c6d7e8f9a0b1c2d"}}],
       "total": 2}
      ---
      {"applications": [
        {"id": 7001, "name": "Shop", "clientId": "3f1c2a7e9b8d4c6fa1e2d3c4b5a69788",
         "clientSecret": "Sh0pSecretValue1234567890abcdef0", "owner": "Ada Lovelace", "email": "ada@example.com"},
        {"id": 7002, "name": "Kiosk", "clientId": "7a8b9c0d1e2f3a4b5c6d7e8f9a0b1c2d",
         "clientSecret": "K1oskSecretValue0987654321fedcba", "owner": "Grace Hopper", "email": "grace@example.com"}]}
      """
    When I import it
    Then the import exit code is 0
    And the import report lists "API orders-api" as "translated"
    And the import report lists "SLA tier Gold" as "translated"
    And the import report lists "application Shop" as "translated"
    And the import report lists "policy rate-limiting-sla-based (API orders-api)" as "approximated"
    And the import report does not mention "Sh0pSecretValue1234567890abcdef0"
    And every imported bundle passes migrate-check
    And no imported bundle contains "Sh0pSecretValue1234567890abcdef0"
    And the imported file "config/org/importKeys.json" contains "Sh0pSecretValue1234567890abcdef0"
    And the imported file "config/org/apiProducts.json" contains "orders-api-gold"
    When I deploy the import to "test"
    Given the request header "client_id" is "3f1c2a7e9b8d4c6fa1e2d3c4b5a69788"
    When I send GET /orders/1 4 times
    Then the response statuses were "200, 200, 200, 429"
    And the gateway called the URL "https://orders.internal.example.com/v1/1"
    Given the request header "client_id" is "7a8b9c0d1e2f3a4b5c6d7e8f9a0b1c2d"
    When I send GET /orders/1 2 times
    Then the response statuses were "200, 200, 200, 429, 200, 429"
    Given the request header "client_id" is "00000000000000000000000000000000"
    When I send GET /orders/1
    Then the response status is 401

  # MuleSoft: policies-resource-level-overview.adoc (a resource-level policy applies only to the requests that match its criteria)
  # MuleSoft: policies-included-client-id-enforcement.adoc (401 for unknown credentials)
  @assumed @jump-mulesoft-client-id-enforcement
  # Assumed: the API Manager JSON (configurationData keys, pointcutData with methodRegex and uriTemplateRegex, a contract without tier) is not in the docs available
  Scenario: API Manager policies with a resource-level pointcut, and a contract without a tier
    Given this MuleSoft export:
      """
      {"id": 18012346, "assetId": "stock-api", "assetVersion": "2.1.0", "instanceLabel": "stock",
       "endpoint": {"type": "rest-api", "uri": "https://stock.internal.example.com",
                    "proxyUri": "http://0.0.0.0:8081/stock", "responseTimeout": 15000}}
      ---
      [{"id": 4101, "order": 1, "disabled": false,
        "template": {"groupId": "68ef9520-24e9-4cf2-b2f5-620025690913", "assetId": "client-id-enforcement", "assetVersion": "1.3.2"},
        "pointcutData": [{"methodRegex": "POST|PUT", "uriTemplateRegex": ".*"}],
        "configurationData": {"credentialsOriginHasHttpBasicAuthenticationHeader": "customExpression",
                              "clientIdExpression": "#[attributes.headers['client_id']]"}},
       {"id": 4102, "order": 2, "disabled": true,
        "template": {"groupId": "68ef9520-24e9-4cf2-b2f5-620025690913", "assetId": "ip-blocklist", "assetVersion": "1.1.0"},
        "configurationData": {"ips": ["127.0.0.1"]}}]
      ---
      {"contracts": [
        {"id": 9101, "status": "APPROVED", "applicationId": 7101,
         "application": {"id": 7101, "name": "Warehouse", "clientId": "aa11bb22cc33dd44ee55ff6677889900",
                         "clientSecret": "WarehouseSecret0000000000000000a", "owners": [{"email": "ops@example.com", "firstName": "Ops", "lastName": "Team"}]}},
        {"id": 9102, "status": "REVOKED", "applicationId": 7102,
         "application": {"id": 7102, "name": "Old", "clientId": "0000aaaa1111bbbb2222cccc3333dddd"}}]}
      """
    When I import it
    Then the import exit code is 0
    And the import report lists "policy client-id-enforcement (API stock-api)" as "translated"
    And the import report lists "policy ip-blocklist (API stock-api)" as "translated"
    And the import report mentions "disabled in API Manager"
    And the import report lists "application Old" as "translated"
    And the import report mentions "REVOKED"
    And every imported bundle passes migrate-check
    And the imported file "stock-api/apiproxy/targets/default.xml" contains "io.timeout.millis"
    When I deploy the import to "test"
    And I send GET /stock/items
    Then the response status is 200
    When I send POST /stock/items with body:
      """
      {}
      """
    Then the response status is 401
    Given the request header "client_id" is "aa11bb22cc33dd44ee55ff6677889900"
    When I send POST /stock/items with body:
      """
      {}
      """
    Then the response status is 200
    And the gateway called the URL "https://stock.internal.example.com/items"

  @assumed
  # Assumed: a policy from another group than MuleSoft's is a custom policy and is named with the reason (docs/design/MIGRATION-KITS.md, rule 1)
  Scenario: A custom API Manager policy is not translated
    Given this MuleSoft export:
      """
      {"id": 18012347, "assetId": "pay-api",
       "endpoint": {"type": "rest-api", "uri": "https://pay.internal.example.com", "proxyUri": "http://0.0.0.0:8081/pay"}}
      ---
      {"policies": [
        {"id": 4201, "order": 1, "template": {"groupId": "0b1a2c3d-our-org", "assetId": "cors", "assetVersion": "1.0.0"},
         "configurationData": {}}]}
      """
    When I import it
    Then the import exit code is 1
    And the import report lists "policy cors (API pay-api)" as "not translated"
    And the import report mentions "custom policy"
