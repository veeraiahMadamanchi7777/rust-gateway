Feature: PopulateCache, LookupCache and InvalidateCache
  /c/put runs PC-1 (it stores the query parameter "value"), /c/get runs
  LC-1 (it reads into cached.value) and /c/del runs IC-1; all three use the
  query parameter "key" as the cache key unless the scenario says
  otherwise. AM-Show copies the flow variables into response headers.

  Background:
    Given this policy XML:
      """
      <PopulateCache name="PC-1">
        <CacheKey>
          <KeyFragment ref="request.queryparam.key"/>
        </CacheKey>
        <ExpirySettings>
          <TimeoutInSeconds>300</TimeoutInSeconds>
        </ExpirySettings>
        <Source>request.queryparam.value</Source>
      </PopulateCache>
      """
    And this policy XML:
      """
      <LookupCache name="LC-1">
        <CacheKey>
          <KeyFragment ref="request.queryparam.key"/>
        </CacheKey>
        <AssignTo>cached.value</AssignTo>
      </LookupCache>
      """
    And this policy XML:
      """
      <InvalidateCache name="IC-1">
        <CacheKey>
          <KeyFragment ref="request.queryparam.key"/>
        </CacheKey>
      </InvalidateCache>
      """
    And this policy XML:
      """
      <AssignMessage name="AM-Show">
        <AssignTo createNew="false" type="response"/>
        <Set>
          <Headers>
            <Header name="X-Value">{cached.value}</Header>
            <Header name="X-Hit">{lookupcache.LC-1.cachehit}</Header>
            <Header name="X-AssignTo">{lookupcache.LC-1.assignto}</Header>
            <Header name="X-Cache-Name">{lookupcache.LC-1.cachename}</Header>
            <Header name="X-Key">{lookupcache.LC-1.cachekey}</Header>
            <Header name="X-Populate-Failed">{populatecache.PC-1.failed}</Header>
          </Headers>
        </Set>
        <IgnoreUnresolvedVariables>true</IgnoreUnresolvedVariables>
      </AssignMessage>
      """
    And this proxy endpoint XML:
      """
      <ProxyEndpoint name="default">
        <DefaultFaultRule name="show">
          <AlwaysEnforce>true</AlwaysEnforce>
          <Step><Name>AM-Show</Name></Step>
        </DefaultFaultRule>
        <PreFlow name="PreFlow">
          <Response><Step><Name>AM-Show</Name></Step></Response>
        </PreFlow>
        <Flows>
          <Flow name="put">
            <Request><Step><Name>PC-1</Name></Step></Request>
            <Condition>proxy.pathsuffix MatchesPath "/put"</Condition>
          </Flow>
          <Flow name="get">
            <Request><Step><Name>LC-1</Name></Step></Request>
            <Condition>proxy.pathsuffix MatchesPath "/get"</Condition>
          </Flow>
          <Flow name="del">
            <Request><Step><Name>IC-1</Name></Step></Request>
            <Condition>proxy.pathsuffix MatchesPath "/del"</Condition>
          </Flow>
        </Flows>
        <HTTPProxyConnection><BasePath>/c</BasePath></HTTPProxyConnection>
        <RouteRule name="noroute"/>
      </ProxyEndpoint>
      """

  # Apigee: reference/policies/populate-cache-policy#usage_notes
  # Apigee: reference/policies/lookup-cache-policy#LookupCache_AssignTo
  # Apigee: reference/policies/lookup-cache-policy#flowvariables
  Scenario: A populated value is read back into the AssignTo variable
    Given the inline bundle is deployed to "test"
    When I send GET /c/put?key=a&value=one
    And I send GET /c/get?key=a
    Then the response header "X-Value" is "one"
    And the response header "X-Hit" is "true"
    And the response header "X-AssignTo" is "cached.value"

  # Apigee: reference/policies/lookup-cache-policy#LookupCache_AssignTo
  # Apigee: reference/policies/lookup-cache-policy#flowvariables
  Scenario: A lookup that finds nothing leaves the variable unset
    Given the inline bundle is deployed to "test"
    When I send GET /c/get?key=nothing
    Then the response status is 200
    And the response header "X-Value" is ""
    And the response header "X-Hit" is "false"

  # Apigee: reference/policies/populate-cache-policy#ExpirySettingsElement-child
  Scenario: An entry expires TimeoutInSeconds after it was written
    Given the inline bundle is deployed to "test"
    When I send GET /c/put?key=a&value=one
    And the clock advances 299 seconds
    And I send GET /c/get?key=a
    Then the response header "X-Hit" is "true"
    When the clock advances 1 second
    And I send GET /c/get?key=a
    Then the response header "X-Hit" is "false"

  # Apigee: reference/policies/lookup-cache-policy#ScopeElement
  # Apigee: reference/policies/lookup-cache-policy#scopeelement-acceptablevalues
  Scenario: With the default Exclusive scope the key starts with organization, environment, proxy and endpoint
    Given the inline bundle is deployed to "test"
    When I send GET /c/get?key=apiAccessToken
    Then the response header "X-Key" is "acme__test__inline__default__apiAccessToken"

  # Apigee: reference/policies/lookup-cache-policy#scopeelement-acceptablevalues
  Scenario: With the Global scope the key starts with organization and environment only
    Given this policy XML:
      """
      <PopulateCache name="PC-1">
        <CacheKey>
          <KeyFragment ref="request.queryparam.key"/>
        </CacheKey>
        <Scope>Global</Scope>
        <ExpirySettings>
          <TimeoutInSeconds>300</TimeoutInSeconds>
        </ExpirySettings>
        <Source>request.queryparam.value</Source>
      </PopulateCache>
      """
    And this policy XML:
      """
      <LookupCache name="LC-1">
        <CacheKey>
          <KeyFragment ref="request.queryparam.key"/>
        </CacheKey>
        <Scope>Global</Scope>
        <AssignTo>cached.value</AssignTo>
      </LookupCache>
      """
    And the inline bundle is deployed to "test"
    When I send GET /c/put?key=apiAccessToken&value=one
    And I send GET /c/get?key=apiAccessToken
    Then the response header "X-Key" is "acme__test__apiAccessToken"
    And the response header "X-Value" is "one"

  # Apigee: reference/policies/lookup-cache-policy#scopeelement-acceptablevalues
  Scenario: With the Application scope the key starts with organization, environment and proxy
    Given this policy XML:
      """
      <LookupCache name="LC-1">
        <CacheKey>
          <KeyFragment ref="request.queryparam.key"/>
        </CacheKey>
        <Scope>Application</Scope>
        <AssignTo>cached.value</AssignTo>
      </LookupCache>
      """
    And the inline bundle is deployed to "test"
    When I send GET /c/get?key=k
    Then the response header "X-Key" is "acme__test__inline__k"

  # Apigee: reference/policies/lookup-cache-policy#CacheKeyElement
  # Apigee: reference/policies/lookup-cache-policy#PrefixElement
  Scenario: A Prefix replaces the scope in front of the key fragments
    Given this policy XML:
      """
      <PopulateCache name="PC-1">
        <CacheKey>
          <Prefix>UserToken</Prefix>
          <KeyFragment>apiAccessToken</KeyFragment>
          <KeyFragment ref="request.queryparam.client_id"/>
        </CacheKey>
        <Scope>Global</Scope>
        <ExpirySettings>
          <TimeoutInSeconds>300</TimeoutInSeconds>
        </ExpirySettings>
        <Source>request.queryparam.value</Source>
      </PopulateCache>
      """
    And this policy XML:
      """
      <LookupCache name="LC-1">
        <CacheKey>
          <Prefix>UserToken</Prefix>
          <KeyFragment>apiAccessToken</KeyFragment>
          <KeyFragment ref="request.queryparam.client_id"/>
        </CacheKey>
        <Scope>Global</Scope>
        <AssignTo>cached.value</AssignTo>
      </LookupCache>
      """
    And the inline bundle is deployed to "test"
    When I send GET /c/put?client_id=abc&value=one
    And I send GET /c/get?client_id=abc
    Then the response header "X-Key" is "UserToken__apiAccessToken__abc"
    And the response header "X-Value" is "one"

  # Apigee: reference/policies/lookup-cache-policy#usage_notes
  Scenario: A lookup with another scope does not find the entry
    Given this policy XML:
      """
      <LookupCache name="LC-1">
        <CacheKey>
          <KeyFragment ref="request.queryparam.key"/>
        </CacheKey>
        <Scope>Global</Scope>
        <AssignTo>cached.value</AssignTo>
      </LookupCache>
      """
    And the inline bundle is deployed to "test"
    When I send GET /c/put?key=a&value=one
    And I send GET /c/get?key=a
    Then the response header "X-Hit" is "false"

  # Apigee: reference/policies/populate-cache-policy#cacheresourceelement
  # Apigee: reference/policies/lookup-cache-policy#cacheresourceelement
  # Apigee: reference/policies/lookup-cache-policy#flowvariables
  Scenario: A named cache resource keeps its entries apart from the shared cache
    Given this policy XML:
      """
      <PopulateCache name="PC-1">
        <CacheKey>
          <KeyFragment ref="request.queryparam.key"/>
        </CacheKey>
        <CacheResource>tokens</CacheResource>
        <ExpirySettings>
          <TimeoutInSeconds>300</TimeoutInSeconds>
        </ExpirySettings>
        <Source>request.queryparam.value</Source>
      </PopulateCache>
      """
    And the inline bundle is deployed to "test"
    When I send GET /c/put?key=a&value=one
    And I send GET /c/get?key=a
    Then the response header "X-Hit" is "false"

  # Apigee: reference/policies/populate-cache-policy#cacheresourceelement
  # Apigee: reference/policies/lookup-cache-policy#flowvariables
  Scenario: Policies that name the same cache resource share its entries
    Given this policy XML:
      """
      <PopulateCache name="PC-1">
        <CacheKey>
          <KeyFragment ref="request.queryparam.key"/>
        </CacheKey>
        <CacheResource>tokens</CacheResource>
        <ExpirySettings>
          <TimeoutInSeconds>300</TimeoutInSeconds>
        </ExpirySettings>
        <Source>request.queryparam.value</Source>
      </PopulateCache>
      """
    And this policy XML:
      """
      <LookupCache name="LC-1">
        <CacheKey>
          <KeyFragment ref="request.queryparam.key"/>
        </CacheKey>
        <CacheResource>tokens</CacheResource>
        <AssignTo>cached.value</AssignTo>
      </LookupCache>
      """
    And the inline bundle is deployed to "test"
    When I send GET /c/put?key=a&value=one
    And I send GET /c/get?key=a
    Then the response header "X-Value" is "one"
    And the response header "X-Cache-Name" is "tokens"

  # Apigee: reference/policies/invalidate-cache-policy#element_reference
  # Apigee: reference/policies/invalidate-cache-policy#CacheKeyElement
  Scenario: InvalidateCache removes the entry
    Given the inline bundle is deployed to "test"
    When I send GET /c/put?key=a&value=one
    And I send GET /c/put?key=b&value=two
    And I send GET /c/del?key=a
    And I send GET /c/get?key=a
    Then the response header "X-Hit" is "false"
    When I send GET /c/get?key=b
    Then the response header "X-Value" is "two"

  # Apigee: reference/policies/invalidate-cache-policy#PurgeChildEntriesElement
  Scenario: PurgeChildEntries removes every entry that shares the Prefix
    Given this policy XML:
      """
      <PopulateCache name="PC-1">
        <CacheKey>
          <Prefix>session</Prefix>
          <KeyFragment ref="request.queryparam.key"/>
        </CacheKey>
        <ExpirySettings>
          <TimeoutInSeconds>300</TimeoutInSeconds>
        </ExpirySettings>
        <Source>request.queryparam.value</Source>
      </PopulateCache>
      """
    And this policy XML:
      """
      <LookupCache name="LC-1">
        <CacheKey>
          <Prefix>session</Prefix>
          <KeyFragment ref="request.queryparam.key"/>
        </CacheKey>
        <AssignTo>cached.value</AssignTo>
      </LookupCache>
      """
    And this policy XML:
      """
      <InvalidateCache name="IC-1">
        <CacheKey>
          <Prefix>session</Prefix>
          <KeyFragment ref="request.queryparam.key"/>
        </CacheKey>
        <PurgeChildEntries>true</PurgeChildEntries>
      </InvalidateCache>
      """
    And the inline bundle is deployed to "test"
    When I send GET /c/put?key=a&value=one
    And I send GET /c/put?key=b&value=two
    And I send GET /c/del?key=a
    And I send GET /c/get?key=b
    Then the response header "X-Hit" is "false"

  # Apigee: reference/policies/populate-cache-policy#ExpirySettingsElement-child
  Scenario: An ExpiryDate in the past keeps the entry for the maximum of 30 days
    Given this policy XML:
      """
      <PopulateCache name="PC-1">
        <CacheKey>
          <KeyFragment ref="request.queryparam.key"/>
        </CacheKey>
        <ExpirySettings>
          <ExpiryDate>01-01-2020</ExpiryDate>
        </ExpirySettings>
        <Source>request.queryparam.value</Source>
      </PopulateCache>
      """
    And the inline bundle is deployed to "test"
    When I send GET /c/put?key=a&value=one
    And the clock advances 29 days
    And I send GET /c/get?key=a
    Then the response header "X-Hit" is "true"
    When the clock advances 1 day
    And I send GET /c/get?key=a
    Then the response header "X-Hit" is "false"

  # Apigee: reference/policies/populate-cache-policy#ExpirySettingsElement-child
  Scenario: An ExpiryDate is a date in the form mm-dd-yyyy
    Given this policy XML:
      """
      <PopulateCache name="PC-1">
        <CacheKey>
          <KeyFragment ref="request.queryparam.key"/>
        </CacheKey>
        <ExpirySettings>
          <ExpiryDate>07-10-2021</ExpiryDate>
        </ExpirySettings>
        <Source>request.queryparam.value</Source>
      </PopulateCache>
      """
    And the inline bundle is deployed to "test"
    And the clock is set to "2021-07-08 10:00:00"
    When I send GET /c/put?key=a&value=one
    And the clock is set to "2021-07-09 23:59:59"
    And I send GET /c/get?key=a
    Then the response header "X-Hit" is "true"
    When the clock is set to "2021-07-10 00:00:00"
    And I send GET /c/get?key=a
    Then the response header "X-Hit" is "false"

  # Apigee: reference/policies/populate-cache-policy#ExpirySettingsElement-child
  Scenario: A TimeOfDay is a time in UTC at which the entry expires
    Given this policy XML:
      """
      <PopulateCache name="PC-1">
        <CacheKey>
          <KeyFragment ref="request.queryparam.key"/>
        </CacheKey>
        <ExpirySettings>
          <TimeOfDay>14:30:00</TimeOfDay>
        </ExpirySettings>
        <Source>request.queryparam.value</Source>
      </PopulateCache>
      """
    And the inline bundle is deployed to "test"
    And the clock is set to "2021-07-08 10:00:00"
    When I send GET /c/put?key=a&value=one
    And the clock is set to "2021-07-08 14:29:59"
    And I send GET /c/get?key=a
    Then the response header "X-Hit" is "true"
    When the clock is set to "2021-07-08 14:30:00"
    And I send GET /c/get?key=a
    Then the response header "X-Hit" is "false"

  # Apigee: reference/policies/populate-cache-policy#ExpirySettingsElement-child
  Scenario: TimeoutInSeconds takes precedence over ExpiryDate and TimeOfDay
    Given this policy XML:
      """
      <PopulateCache name="PC-1">
        <CacheKey>
          <KeyFragment ref="request.queryparam.key"/>
        </CacheKey>
        <ExpirySettings>
          <TimeOfDay>14:30:00</TimeOfDay>
          <ExpiryDate>01-01-2099</ExpiryDate>
          <TimeoutInSeconds>60</TimeoutInSeconds>
        </ExpirySettings>
        <Source>request.queryparam.value</Source>
      </PopulateCache>
      """
    And the inline bundle is deployed to "test"
    And the clock is set to "2021-07-08 10:00:00"
    When I send GET /c/put?key=a&value=one
    And the clock advances 60 seconds
    And I send GET /c/get?key=a
    Then the response header "X-Hit" is "false"

  # Apigee: reference/policies/populate-cache-policy#ExpirySettingsElement-child
  Scenario: An expiry reference is used when set, the element text otherwise
    Given this policy XML:
      """
      <PopulateCache name="PC-1">
        <CacheKey>
          <KeyFragment ref="request.queryparam.key"/>
        </CacheKey>
        <ExpirySettings>
          <TimeoutInSeconds ref="request.queryparam.ttl">60</TimeoutInSeconds>
        </ExpirySettings>
        <Source>request.queryparam.value</Source>
      </PopulateCache>
      """
    And the inline bundle is deployed to "test"
    When I send GET /c/put?key=a&value=one
    And I send GET /c/put?key=b&value=two&ttl=600
    And the clock advances 60 seconds
    And I send GET /c/get?key=a
    Then the response header "X-Hit" is "false"
    When I send GET /c/get?key=b
    Then the response header "X-Hit" is "true"

  @assumed
  # Assumed: the page gives the fault, its code and status and says it is raised
  # for an entry that cannot be serialized. A flow variable here is always text,
  # so the only entry that cannot be stored is a Source variable that is not set.
  # Apigee: reference/policies/populate-cache-policy#runtime-errors
  # Apigee: reference/policies/populate-cache-policy#fault-variables
  Scenario: A Source variable with no value fails with EntryCannotBeCached
    Given the inline bundle is deployed to "test"
    When I send GET /c/put?key=a
    Then the response status is 500
    And the fault name is "EntryCannotBeCached"
    And the fault code is "policies.populatecache.EntryCannotBeCached"
    And the response header "X-Populate-Failed" is "true"

  # Apigee: reference/policies/lookup-cache-policy#deployment-errors
  Scenario: A negative CacheLookupTimeoutInSeconds is refused at deployment
    Given this policy XML:
      """
      <LookupCache name="LC-1">
        <CacheKey>
          <KeyFragment ref="request.queryparam.key"/>
        </CacheKey>
        <CacheLookupTimeoutInSeconds>-1</CacheLookupTimeoutInSeconds>
        <AssignTo>cached.value</AssignTo>
      </LookupCache>
      """
    When I deploy the inline bundle to "test"
    Then the deployment is refused
    And the deployment error mentions "InvalidTimeout"
