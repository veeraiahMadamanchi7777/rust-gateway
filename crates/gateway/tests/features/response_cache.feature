Feature: ResponseCache policy
  The proxy "weather" runs the policy named ResponseCache on the request
  and on the response, with the query parameter "w" as the cache key.
  AM-Show, after it on the response, copies its flow variables into headers.

  Background:
    Given this policy XML:
      """
      <AssignMessage name="AM-Show">
        <AssignTo createNew="false" type="response"/>
        <Set>
          <Headers>
            <Header name="X-Hit">{responsecache.ResponseCache.cachehit}</Header>
            <Header name="X-Cache-Name">{responsecache.ResponseCache.cachename}</Header>
            <Header name="X-Key">{responsecache.ResponseCache.cachekey}</Header>
          </Headers>
        </Set>
        <IgnoreUnresolvedVariables>true</IgnoreUnresolvedVariables>
      </AssignMessage>
      """
    And a proxy "weather" with base path "/weather" that runs "ResponseCache" on the request and "ResponseCache, AM-Show" on the response
    And the backend responds with the body:
      """
      sunny
      """

  # Apigee: reference/policies/response-cache-policy#10-minute-cache
  # Apigee: reference/policies/response-cache-policy#flow_variables
  Scenario: A response is served from the cache for ten minutes
    Given this policy XML:
      """
      <ResponseCache name="ResponseCache">
        <CacheKey>
          <KeyFragment ref="request.queryparam.w"/>
        </CacheKey>
        <ExpirySettings>
          <TimeoutInSeconds>600</TimeoutInSeconds>
        </ExpirySettings>
      </ResponseCache>
      """
    And the inline bundle is deployed to "test"
    When I send GET /weather/forecastrss?w=23424778
    Then the response header "X-Hit" is "false"
    When I send GET /weather/forecastrss?w=23424778
    Then the response status is 200
    And the response body is "sunny"
    And the response header "X-Hit" is "true"
    And the backend received 1 request
    When the clock advances 10 minutes
    And I send GET /weather/forecastrss?w=23424778
    Then the response header "X-Hit" is "false"
    And the backend received 2 requests

  # Apigee: reference/policies/response-cache-policy#KeyFragmentElement
  Scenario: Each value of the key fragment has its own entry
    Given this policy XML:
      """
      <ResponseCache name="ResponseCache">
        <CacheKey>
          <KeyFragment ref="request.queryparam.w"/>
        </CacheKey>
        <ExpirySettings>
          <TimeoutInSeconds>600</TimeoutInSeconds>
        </ExpirySettings>
      </ResponseCache>
      """
    And the inline bundle is deployed to "test"
    When I send GET /weather/forecastrss?w=1
    And I send GET /weather/forecastrss?w=2
    And I send GET /weather/forecastrss?w=1
    Then the backend received 2 requests

  # Apigee: reference/policies/response-cache-policy#skip-cache-lookup
  # Apigee: reference/policies/response-cache-policy#SkipCacheLookupElement
  Scenario: SkipCacheLookup skips the lookup and refreshes the entry
    Given this policy XML:
      """
      <ResponseCache name="ResponseCache">
        <CacheKey>
          <KeyFragment ref="request.queryparam.w"/>
        </CacheKey>
        <ExpirySettings>
          <TimeoutInSeconds>600</TimeoutInSeconds>
        </ExpirySettings>
        <SkipCacheLookup>request.header.bypass-cache = "true"</SkipCacheLookup>
      </ResponseCache>
      """
    And the inline bundle is deployed to "test"
    When I send GET /weather/forecastrss?w=1
    Given the backend responds with the body:
    """
    rain
    """
    When I send GET /weather/forecastrss?w=1
    Then the response body is "sunny"
    When I send GET /weather/forecastrss?w=1 with headers:
      | bypass-cache | true |
    Then the response body is "rain"
    When I send GET /weather/forecastrss?w=1
    Then the response body is "rain"
    And the backend received 2 requests

  # Apigee: reference/policies/response-cache-policy#SkipCachePopulationElement
  Scenario: SkipCachePopulation keeps a response out of the cache
    Given this policy XML:
      """
      <ResponseCache name="ResponseCache">
        <CacheKey>
          <KeyFragment ref="request.queryparam.w"/>
        </CacheKey>
        <ExpirySettings>
          <TimeoutInSeconds>600</TimeoutInSeconds>
        </ExpirySettings>
        <SkipCachePopulation>response.header.x-private = "true"</SkipCachePopulation>
      </ResponseCache>
      """
    And the inline bundle is deployed to "test"
    And the backend responds with the header "x-private" set to "true"
    When I send GET /weather/forecastrss?w=1 2 times
    Then the backend received 2 requests

  # Apigee: reference/policies/response-cache-policy#ExcludeErrorResponseElement
  Scenario: An error response is not cached
    Given this policy XML:
      """
      <ResponseCache name="ResponseCache">
        <CacheKey>
          <KeyFragment ref="request.queryparam.w"/>
        </CacheKey>
        <ExpirySettings>
          <TimeoutInSeconds>600</TimeoutInSeconds>
        </ExpirySettings>
      </ResponseCache>
      """
    And the inline bundle is deployed to "test"
    And the backend responds with status 500
    When I send GET /weather/forecastrss?w=1 2 times
    Then the response status is 500
    And the backend received 2 requests

  # Apigee: reference/policies/response-cache-policy#UseAcceptHeader
  # Apigee: reference/policies/response-cache-policy#configuring_cache_key
  Scenario: UseAcceptHeader keeps an entry for each set of Accept headers
    Given this policy XML:
      """
      <ResponseCache name="ResponseCache">
        <CacheKey>
          <KeyFragment ref="request.queryparam.w"/>
        </CacheKey>
        <ExpirySettings>
          <TimeoutInSeconds>600</TimeoutInSeconds>
        </ExpirySettings>
        <UseAcceptHeader>true</UseAcceptHeader>
      </ResponseCache>
      """
    And the inline bundle is deployed to "test"
    When I send GET /weather/forecastrss?w=1 with headers:
      | Accept-Encoding | gzip |
    And I send GET /weather/forecastrss?w=1 with headers:
      | Accept-Encoding | identity |
    And I send GET /weather/forecastrss?w=1 with headers:
      | Accept-Encoding | gzip |
    Then the backend received 2 requests

  # Apigee: reference/policies/response-cache-policy#UseAcceptHeader
  Scenario: Without UseAcceptHeader the Accept headers are not part of the key
    Given this policy XML:
      """
      <ResponseCache name="ResponseCache">
        <CacheKey>
          <KeyFragment ref="request.queryparam.w"/>
        </CacheKey>
        <ExpirySettings>
          <TimeoutInSeconds>600</TimeoutInSeconds>
        </ExpirySettings>
      </ResponseCache>
      """
    And the inline bundle is deployed to "test"
    When I send GET /weather/forecastrss?w=1 with headers:
      | Accept-Encoding | gzip |
    And I send GET /weather/forecastrss?w=1 with headers:
      | Accept-Encoding | identity |
    Then the backend received 1 request

  # Apigee: reference/policies/response-cache-policy#setting_cache_entry_expiration
  # Apigee: reference/policies/response-cache-policy#UseResponseCacheHeaders
  Scenario: With UseResponseCacheHeaders a lower max-age than ExpirySettings sets the lifetime
    Given this policy XML:
      """
      <ResponseCache name="ResponseCache">
        <CacheKey>
          <KeyFragment ref="request.queryparam.w"/>
        </CacheKey>
        <ExpirySettings>
          <TimeoutInSeconds>600</TimeoutInSeconds>
        </ExpirySettings>
        <UseResponseCacheHeaders>true</UseResponseCacheHeaders>
      </ResponseCache>
      """
    And the inline bundle is deployed to "test"
    And the clock is set to "2021-07-08 10:00:00"
    And the backend responds with the headers:
      | Cache-Control | max-age=300 |
      | Expires | Sun, 11 Jul 2021 10:00:00 GMT |
    When I send GET /weather/forecastrss?w=1
    And the clock advances 299 seconds
    And I send GET /weather/forecastrss?w=1
    Then the response header "X-Hit" is "true"
    When the clock advances 1 second
    And I send GET /weather/forecastrss?w=1
    Then the response header "X-Hit" is "false"

  # Apigee: reference/policies/response-cache-policy#setting_cache_entry_expiration
  # Apigee: reference/policies/response-cache-policy#UseResponseCacheHeaders
  Scenario: s-maxage takes precedence over max-age
    Given this policy XML:
      """
      <ResponseCache name="ResponseCache">
        <CacheKey>
          <KeyFragment ref="request.queryparam.w"/>
        </CacheKey>
        <ExpirySettings>
          <TimeoutInSeconds>600</TimeoutInSeconds>
        </ExpirySettings>
        <UseResponseCacheHeaders>true</UseResponseCacheHeaders>
      </ResponseCache>
      """
    And the inline bundle is deployed to "test"
    And the clock is set to "2021-07-08 10:00:00"
    And the backend responds with the headers:
      | Cache-Control | max-age=300, s-maxage=120 |
    When I send GET /weather/forecastrss?w=1
    And the clock advances 119 seconds
    And I send GET /weather/forecastrss?w=1
    Then the response header "X-Hit" is "true"
    When the clock advances 1 second
    And I send GET /weather/forecastrss?w=1
    Then the response header "X-Hit" is "false"

  # Apigee: reference/policies/response-cache-policy#UseResponseCacheHeaders
  # Apigee: reference/policies/response-cache-policy#setting_cache_entry_expiration
  Scenario: An Expires header sets the lifetime when Cache-Control gives none
    Given this policy XML:
      """
      <ResponseCache name="ResponseCache">
        <CacheKey>
          <KeyFragment ref="request.queryparam.w"/>
        </CacheKey>
        <ExpirySettings>
          <TimeoutInSeconds>600</TimeoutInSeconds>
        </ExpirySettings>
        <UseResponseCacheHeaders>true</UseResponseCacheHeaders>
      </ResponseCache>
      """
    And the inline bundle is deployed to "test"
    And the clock is set to "2021-07-08 10:00:00"
    And the backend responds with the headers:
      | Expires | Thu, 08 Jul 2021 10:01:40 GMT |
    When I send GET /weather/forecastrss?w=1
    And the clock advances 99 seconds
    And I send GET /weather/forecastrss?w=1
    Then the response header "X-Hit" is "true"
    When the clock advances 1 second
    And I send GET /weather/forecastrss?w=1
    Then the response header "X-Hit" is "false"

  # Apigee: reference/policies/response-cache-policy#setting_cache_entry_expiration
  Scenario: ExpirySettings sets the lifetime when it is lower than the headers
    Given this policy XML:
      """
      <ResponseCache name="ResponseCache">
        <CacheKey>
          <KeyFragment ref="request.queryparam.w"/>
        </CacheKey>
        <ExpirySettings>
          <TimeoutInSeconds>60</TimeoutInSeconds>
        </ExpirySettings>
        <UseResponseCacheHeaders>true</UseResponseCacheHeaders>
      </ResponseCache>
      """
    And the inline bundle is deployed to "test"
    And the clock is set to "2021-07-08 10:00:00"
    And the backend responds with the headers:
      | Cache-Control | max-age=300 |
    When I send GET /weather/forecastrss?w=1
    And the clock advances 59 seconds
    And I send GET /weather/forecastrss?w=1
    Then the response header "X-Hit" is "true"
    When the clock advances 1 second
    And I send GET /weather/forecastrss?w=1
    Then the response header "X-Hit" is "false"

  # Apigee: reference/policies/response-cache-policy#UseResponseCacheHeaders
  Scenario: Without UseResponseCacheHeaders the response headers do not shorten the lifetime
    Given this policy XML:
      """
      <ResponseCache name="ResponseCache">
        <CacheKey>
          <KeyFragment ref="request.queryparam.w"/>
        </CacheKey>
        <ExpirySettings>
          <TimeoutInSeconds>600</TimeoutInSeconds>
        </ExpirySettings>
      </ResponseCache>
      """
    And the inline bundle is deployed to "test"
    And the clock is set to "2021-07-08 10:00:00"
    And the backend responds with the headers:
      | Cache-Control | max-age=300 |
    When I send GET /weather/forecastrss?w=1
    And the clock advances 599 seconds
    And I send GET /weather/forecastrss?w=1
    Then the response header "X-Hit" is "true"
    When the clock advances 1 second
    And I send GET /weather/forecastrss?w=1
    Then the response header "X-Hit" is "false"

  # Apigee: reference/policies/response-cache-policy#flow_variables
  # Apigee: reference/policies/response-cache-policy#CacheResourceElement
  # Apigee: reference/policies/response-cache-policy#ScopeElement
  Scenario: cachename and cachekey name the cache resource and the key
    Given this policy XML:
      """
      <ResponseCache name="ResponseCache">
        <CacheKey>
          <KeyFragment ref="request.queryparam.w"/>
        </CacheKey>
        <ExpirySettings>
          <TimeoutInSeconds>600</TimeoutInSeconds>
        </ExpirySettings>
        <CacheResource>forecasts</CacheResource>
      </ResponseCache>
      """
    And the inline bundle is deployed to "test"
    When I send GET /weather/forecastrss?w=23424778
    Then the response header "X-Cache-Name" is "forecasts"
    And the response header "X-Key" is "acme__test__weather__default__23424778"

  # Apigee: reference/policies/response-cache-policy#deployment-errors
  Scenario: A negative CacheLookupTimeoutInSeconds is refused at deployment
    Given this policy XML:
      """
      <ResponseCache name="ResponseCache">
        <CacheKey>
          <KeyFragment ref="request.queryparam.w"/>
        </CacheKey>
        <ExpirySettings>
          <TimeoutInSeconds>600</TimeoutInSeconds>
        </ExpirySettings>
        <CacheLookupTimeoutInSeconds>-5</CacheLookupTimeoutInSeconds>
      </ResponseCache>
      """
    When I deploy the inline bundle to "test"
    Then the deployment is refused
    And the deployment error mentions "InvalidTimeout"

  # Apigee: reference/policies/response-cache-policy#deployment-errors
  Scenario: An invalid SkipCacheLookup condition is refused at deployment
    Given this policy XML:
      """
      <ResponseCache name="ResponseCache">
        <CacheKey>
          <KeyFragment ref="request.queryparam.w"/>
        </CacheKey>
        <ExpirySettings>
          <TimeoutInSeconds>600</TimeoutInSeconds>
        </ExpirySettings>
        <SkipCacheLookup>request.header.bypass-cache = </SkipCacheLookup>
      </ResponseCache>
      """
    When I deploy the inline bundle to "test"
    Then the deployment is refused
    And the deployment error mentions "InvalidMessagePatternForErrorCode"

  # Apigee: reference/policies/response-cache-policy#Usage_Notes ("The maximum size for each
  # cached object is 256 KB"); api-platform/reference/limits (cache value size 256 KB)
  @assumed
  # Assumed: the pages give the limit but not what happens above it; the larger response is sent and not cached.
  Scenario: A response over 256 KB is sent but not cached
    Given this policy XML:
      """
      <ResponseCache name="ResponseCache">
        <CacheKey>
          <KeyFragment ref="request.queryparam.w"/>
        </CacheKey>
        <ExpirySettings>
          <TimeoutInSeconds>600</TimeoutInSeconds>
        </ExpirySettings>
      </ResponseCache>
      """
    And the backend responds with a body of 1 MB
    And the inline bundle is deployed to "test"
    When I send GET /weather/forecastrss?w=big
    Then the response status is 200
    When I send GET /weather/forecastrss?w=big
    Then the response header "X-Hit" is "false"
    And the backend received 2 requests

  # Apigee: reference/policies/response-cache-policy#CacheKeyElement ("Cache keys are limited
  # to a size of 2 KB"); api-platform/reference/limits (cache key size 2 KB)
  @assumed
  # Assumed: the pages give the limit but not what happens above it; such a key is neither looked up nor stored.
  Scenario: A cache key over 2 KB is neither looked up nor stored
    Given this policy XML:
      """
      <ResponseCache name="ResponseCache">
        <CacheKey>
          <KeyFragment ref="request.queryparam.w"/>
        </CacheKey>
        <ExpirySettings>
          <TimeoutInSeconds>600</TimeoutInSeconds>
        </ExpirySettings>
      </ResponseCache>
      """
    And the inline bundle is deployed to "test"
    When I send GET /weather/forecastrss?w=kkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkk
    And I send GET /weather/forecastrss?w=kkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkk
    Then the response status is 200
    And the response header "X-Hit" is "false"
    And the backend received 2 requests
