# How the gateway keeps its snapshot current is its own design
# (docs/design/DESIGN.md, "Scaling"); Apigee has no counterpart to test against.
@gateway-only
Feature: A change reloads only what depends on it
  Each bundle is unzipped and parsed once per revision, however many
  other changes follow, so deploys stay fast with many proxies deployed.

  Scenario: Deploying more bundles does not parse the deployed ones again
    Given the Apigee bundle "compat/js-headers" is deployed to "test"
    And the Apigee bundle "compat/sf-security" is deployed to "test"
    And the Apigee bundle "compat/catalog-v1" is deployed to "test"
    Then the gateway has parsed 3 bundle archives
    When I send GET /js/status
    Then the response status is 200

  Scenario: A change to a target server or a flow hook parses no bundle
    Given the Apigee bundle "compat/js-headers" is deployed to "test"
    And the Apigee bundle "compat/sf-security" is deployed to "test"
    When I call the management API POST /environments/test/targetservers with body:
      """
      {"name": "orders", "host": "orders.internal.example.com", "port": 443}
      """
    And I call the management API PUT /environments/test/flowhooks/PreProxyFlowHook with body:
      """
      {"sharedFlow": "sf-security"}
      """
    Then the gateway has parsed 2 bundle archives

  Scenario: Undeploying one proxy leaves the others in service
    Given the Apigee bundle "compat/js-headers" is deployed to "test"
    And the Apigee bundle "compat/oauth-token" is deployed to "test"
    When I call the management API DELETE /environments/test/apis/oauth-token/revisions/1/deployments
    And I send GET /js/status
    Then the response status is 200
    And the gateway has parsed 2 bundle archives
