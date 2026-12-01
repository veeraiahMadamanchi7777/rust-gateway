Feature: VerifyAPIKey caches keys, apps, developers and products for a short time
  VerifyAPIKey (and OAuthV2 VerifyAccessToken) read the key, its app, the
  app's developer and the key's products through a short-lived read cache.
  A change made through the management API of the instance that serves
  the call is in force at once; a change made on another instance is in
  force once the change feed has delivered it. `<CacheExpiryInSeconds>`
  bounds how long a cached record is used.

  Background:
    Given this policy XML:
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
  Scenario: A revoked key is refused on the next call, after it was cached
    When I send GET /keyed
    Then the response status is 200
    Given the key of app "keyed-app" of developer "ada@example.com" is revoked
    When I send GET /keyed
    Then the response status is 401
    And the fault name is "ApiKeyNotApproved"

  # Apigee: reference/policies/verify-api-key-policy#runtime-errors
  Scenario: A revoked app is refused on the next call, after it was cached
    When I send GET /keyed
    Then the response status is 200
    When I call the management API POST /developers/ada@example.com/apps/keyed-app?action=revoke
    Then the management API status is 204
    When I send GET /keyed
    Then the response status is 401
    And the fault code is "keymanagement.service.invalid_client-app_not_approved"

  # Apigee: reference/policies/verify-api-key-policy#runtime-errors
  Scenario: An inactive developer is refused on the next call, after it was cached
    When I send GET /keyed
    Then the response status is 200
    When I call the management API POST /developers/ada@example.com?action=inactive
    Then the management API status is 204
    When I send GET /keyed
    Then the response status is 401
    And the fault code is "keymanagement.service.DeveloperStatusNotActive"

  # Apigee: reference/policies/verify-api-key-policy#runtime-errors
  Scenario: A product removed from the key is no longer honoured on the next call
    When I send GET /keyed
    Then the response status is 200
    When I call the management API DELETE /developers/ada@example.com/apps/keyed-app/keys/${key}/apiproducts/keyed-product
    Then the management API status is 200
    When I send GET /keyed
    Then the response status is 400
    And the fault code is "keymanagement.service.consumer_key_missing_api_product_association"

  # Apigee: reference/policies/verify-api-key-policy#runtime-errors
  Scenario: A deleted product is no longer honoured on the next call
    When I send GET /keyed
    Then the response status is 200
    When I call the management API DELETE /apiproducts/keyed-product
    Then the management API status is 200
    When I send GET /keyed
    Then the response status is 401
    And the fault name is "InvalidApiKeyForGivenResource"

  # Apigee: reference/policies/verify-api-key-policy#runtime-errors
  Scenario: A deleted app's key is unknown on the next call
    When I send GET /keyed
    Then the response status is 200
    When I call the management API DELETE /developers/ada@example.com/apps/keyed-app
    Then the management API status is 200
    When I send GET /keyed
    Then the response status is 401
    And the fault name is "InvalidApiKey"

  # Apigee: reference/policies/verify-api-key-policy#cache_expiry
  Scenario: CacheExpiryInSeconds is read, as a value and from a variable
    Given this policy XML:
      """
      <VerifyAPIKey name="Verify-API-Key-1">
        <APIKey ref="request.header.x-apikey"/>
        <CacheExpiryInSeconds ref="request.header.cache-expiry">30</CacheExpiryInSeconds>
      </VerifyAPIKey>
      """
    When I run migrate-check on the inline bundle
    Then the migration report lists "Verify-API-Key-1" as "supported"
    Given the inline bundle is deployed to "test"
    When I send GET /keyed with headers:
      | cache-expiry | 5 |
    Then the response status is 200

  # Apigee: reference/policies/verify-api-key-policy#cache_expiry
  @assumed
  # Assumed: the page gives 1 to 180 as the valid values but no error for
  # others; a literal outside that range refuses the deployment.
  Scenario: CacheExpiryInSeconds outside 1 to 180 refuses the deployment
    Given this policy XML:
      """
      <VerifyAPIKey name="Verify-API-Key-1">
        <APIKey ref="request.header.x-apikey"/>
        <CacheExpiryInSeconds>181</CacheExpiryInSeconds>
      </VerifyAPIKey>
      """
    When I deploy the inline bundle to "test"
    Then the deployment is refused
    And the deployment error mentions "CacheExpiryInSeconds"
