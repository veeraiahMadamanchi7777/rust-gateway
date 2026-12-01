@needs-redis
Feature: A key change on one gateway reaches the other gateway's key cache
  Two gateways share one Redis. Each keeps its own short-lived cache of
  keys, apps, developers and products; a change made through the first
  gateway's management API is in force on the second once the change
  feed has delivered it, without waiting for the cache to expire.

  Background:
    Given two gateways that share one Redis
    And this policy XML:
      """
      <VerifyAPIKey name="Verify-API-Key-1">
        <APIKey ref="request.header.x-apikey"/>
      </VerifyAPIKey>
      """
    And a proxy "keyed" with base path "/keyed" that runs "Verify-API-Key-1" on the request
    And the inline bundle is deployed to "test"
    And an API product "keyed-product" for the proxy "keyed"
    And a developer "ada@example.com"
    And an app "keyed-app" of developer "ada@example.com" with the API product "keyed-product"
    And the request header "x-apikey" is "${key}"

  # Apigee: reference/policies/verify-api-key-policy#runtime-errors
  Scenario: A key revoked on the first gateway is refused by the second
    When I send GET /keyed to the second gateway
    Then the response status is 200
    Given the key of app "keyed-app" of developer "ada@example.com" is revoked
    When I send GET /keyed to the second gateway
    Then the response status is 401
    And the fault name is "ApiKeyNotApproved"

  # Apigee: reference/policies/verify-api-key-policy#runtime-errors
  Scenario: A developer made inactive on the first gateway is refused by the second
    When I send GET /keyed to the second gateway
    Then the response status is 200
    When I call the management API POST /developers/ada@example.com?action=inactive
    And I send GET /keyed to the second gateway
    Then the response status is 401
    And the fault code is "keymanagement.service.DeveloperStatusNotActive"

  # Apigee: reference/policies/verify-api-key-policy#runtime-errors
  Scenario: A product removed on the first gateway is no longer honoured by the second
    When I send GET /keyed to the second gateway
    Then the response status is 200
    When I call the management API DELETE /developers/ada@example.com/apps/keyed-app/keys/${key}/apiproducts/keyed-product
    And I send GET /keyed to the second gateway
    Then the response status is 400
