Feature: Caches through the management API
  Apigee X has `caches.list` and `caches.delete` only: a cache exists when a
  deployed proxy's cache policy names it in `<CacheResource>`.

  Background:
    Given this policy XML:
      """
      <ResponseCache name="RC-Quote">
        <CacheResource>quote</CacheResource>
        <CacheKey><KeyFragment ref="request.uri" type="string"/></CacheKey>
        <ExpirySettings><TimeoutInSeconds>600</TimeoutInSeconds></ExpirySettings>
      </ResponseCache>
      """
    And a proxy "quotes" with base path "/quotes" that runs "RC-Quote" on the request and "RC-Quote" on the response
    And the inline bundle is deployed to "test"

  @assumed
  # Assumed: the page says list returns a ListValue, not what a cache is; the CacheResource names of the deployed proxies here
  # Apigee: reference/apis/apigee/rest/v1/organizations.environments.caches/list
  Scenario: The caches of an environment are the ones its deployed proxies name
    When I call the management API GET /environments/test/caches
    Then the management API status is 200
    And the management API JSON at "" has 1 items
    And the management API JSON at "[0]" is "quote"

  # Apigee: reference/apis/apigee/rest/v1/organizations.environments.caches/delete
  Scenario: Deleting a cache answers an empty object and empties it
    When I send GET /quotes/1
    And I send GET /quotes/1
    Then the backend received 1 request
    When I call the management API DELETE /environments/test/caches/quote
    Then the management API status is 200
    And the management API JSON at "" is "{}"
    When I send GET /quotes/1
    Then the backend received 2 requests

  @assumed
  # Assumed: the page gives no error for a cache that no proxy names; 404
  Scenario: A cache no deployed proxy names is not found
    When I call the management API DELETE /environments/test/caches/nothing
    Then the management API status is 404
