Feature: ResetQuota policy
  Each scenario has a Quota policy that allows two calls, used by every
  path but /rq/reset, and a ResetQuota policy named resetQuota that runs on
  /rq/reset.

  # Apigee: reference/policies/reset-quota-policy#reset-default-counter
  # Apigee: reference/policies/reset-quota-policy#quotaidentifierallowelement
  Scenario: Allow gives that many calls back on the default counter
    Given this policy XML:
      """
      <Quota name="MyQuotaPolicy">
        <Interval>5</Interval>
        <TimeUnit>hour</TimeUnit>
        <Allow count="2"/>
      </Quota>
      """
    And this policy XML:
      """
      <ResetQuota name="resetQuota">
        <Quota name="MyQuotaPolicy">
          <Identifier name="_default">
            <Allow>1</Allow>
          </Identifier>
        </Quota>
      </ResetQuota>
      """
    And this proxy endpoint XML:
      """
      <ProxyEndpoint name="default">
        <PreFlow name="PreFlow"><Request></Request></PreFlow>
        <Flows>
          <Flow name="reset">
            <Request><Step><Name>resetQuota</Name></Step></Request>
            <Condition>proxy.pathsuffix MatchesPath "/reset"</Condition>
          </Flow>
          <Flow name="use">
            <Request><Step><Name>MyQuotaPolicy</Name></Step></Request>
          </Flow>
        </Flows>
        <HTTPProxyConnection><BasePath>/rq</BasePath></HTTPProxyConnection>
        <RouteRule name="noroute"/>
      </ProxyEndpoint>
      """
    And the inline bundle is deployed to "test"
    When I send GET /rq/use 3 times
    Then the response status is 429
    When I send GET /rq/reset
    Then the response status is 200
    When I send GET /rq/use 2 times
    Then the response statuses were "200, 200, 429, 200, 200, 429"

  # Apigee: reference/policies/reset-quota-policy#use-a-reference
  # Apigee: reference/policies/reset-quota-policy#quotaelement-attributes
  # Apigee: reference/policies/reset-quota-policy#quotaallowelement-attributes
  Scenario: The quota policy and the amount come from referenced variables
    Given this policy XML:
      """
      <Quota name="MyQuotaPolicy">
        <Interval>5</Interval>
        <TimeUnit>hour</TimeUnit>
        <Allow count="2"/>
      </Quota>
      """
    And this policy XML:
      """
      <ResetQuota name="resetQuota">
        <Quota ref="request.header.quotapolicy">
          <Identifier name="_default">
            <Allow ref="request.header.allowquota"/>
          </Identifier>
        </Quota>
      </ResetQuota>
      """
    And this proxy endpoint XML:
      """
      <ProxyEndpoint name="default">
        <PreFlow name="PreFlow"><Request></Request></PreFlow>
        <Flows>
          <Flow name="reset">
            <Request><Step><Name>resetQuota</Name></Step></Request>
            <Condition>proxy.pathsuffix MatchesPath "/reset"</Condition>
          </Flow>
          <Flow name="use">
            <Request><Step><Name>MyQuotaPolicy</Name></Step></Request>
          </Flow>
        </Flows>
        <HTTPProxyConnection><BasePath>/rq</BasePath></HTTPProxyConnection>
        <RouteRule name="noroute"/>
      </ProxyEndpoint>
      """
    And the inline bundle is deployed to "test"
    When I send GET /rq/use 3 times
    Then the response status is 429
    When I send GET /rq/reset with headers:
      | quotapolicy | MyQuotaPolicy |
      | allowquota  | 2             |
    And I send GET /rq/use 3 times
    Then the response statuses were "200, 200, 429, 200, 200, 200, 429"

  # Apigee: reference/policies/reset-quota-policy#quotaelement-attributes
  Scenario: The name is used when the reference does not resolve
    Given this policy XML:
      """
      <Quota name="MyQuotaPolicy">
        <Interval>5</Interval>
        <TimeUnit>hour</TimeUnit>
        <Allow count="2"/>
      </Quota>
      """
    And this policy XML:
      """
      <ResetQuota name="resetQuota">
        <Quota name="MyQuotaPolicy" ref="request.header.quotapolicy">
          <Identifier name="_default" ref="request.header.identifier">
            <Allow ref="request.header.allowquota">2</Allow>
          </Identifier>
        </Quota>
      </ResetQuota>
      """
    And this proxy endpoint XML:
      """
      <ProxyEndpoint name="default">
        <PreFlow name="PreFlow"><Request></Request></PreFlow>
        <Flows>
          <Flow name="reset">
            <Request><Step><Name>resetQuota</Name></Step></Request>
            <Condition>proxy.pathsuffix MatchesPath "/reset"</Condition>
          </Flow>
          <Flow name="use">
            <Request><Step><Name>MyQuotaPolicy</Name></Step></Request>
          </Flow>
        </Flows>
        <HTTPProxyConnection><BasePath>/rq</BasePath></HTTPProxyConnection>
        <RouteRule name="noroute"/>
      </ProxyEndpoint>
      """
    And the inline bundle is deployed to "test"
    When I send GET /rq/use 2 times
    And I send GET /rq/reset
    And I send GET /rq/use 3 times
    Then the response statuses were "200, 200, 200, 200, 200, 429"

  # Apigee: reference/policies/reset-quota-policy#specify-the-identifier
  # Apigee: reference/policies/reset-quota-policy#quotaidentifierelement
  Scenario: Only the named identifier's counter is changed
    Given this policy XML:
      """
      <Quota name="QuotaPolicy">
        <Identifier ref="request.header.clientId"/>
        <Interval>5</Interval>
        <TimeUnit>hour</TimeUnit>
        <Allow count="2"/>
      </Quota>
      """
    And this policy XML:
      """
      <ResetQuota name="resetQuota">
        <Quota name="QuotaPolicy">
          <Identifier ref="request.header.clientId">
            <Allow>100</Allow>
          </Identifier>
        </Quota>
      </ResetQuota>
      """
    And this proxy endpoint XML:
      """
      <ProxyEndpoint name="default">
        <PreFlow name="PreFlow"><Request></Request></PreFlow>
        <Flows>
          <Flow name="reset">
            <Request><Step><Name>resetQuota</Name></Step></Request>
            <Condition>proxy.pathsuffix MatchesPath "/reset"</Condition>
          </Flow>
          <Flow name="use">
            <Request><Step><Name>QuotaPolicy</Name></Step></Request>
          </Flow>
        </Flows>
        <HTTPProxyConnection><BasePath>/rq</BasePath></HTTPProxyConnection>
        <RouteRule name="noroute"/>
      </ProxyEndpoint>
      """
    And the inline bundle is deployed to "test"
    Given the request header "clientId" is "app-a"
    When I send GET /rq/use 3 times
    Then the response status is 429
    Given the request header "clientId" is "app-b"
    When I send GET /rq/use 2 times
    And I send GET /rq/reset
    And I send GET /rq/use
    Then the response status is 200
    Given the request header "clientId" is "app-a"
    When I send GET /rq/use
    Then the response status is 429

  # Apigee: reference/policies/reset-quota-policy#quotaidentifierclasselement
  Scenario: Class names the class whose counter is changed
    Given this policy XML:
      """
      <Quota name="ClassQuota">
        <Interval>1</Interval>
        <TimeUnit>day</TimeUnit>
        <Allow>
          <Class ref="request.header.classIdentifier">
            <Allow class="peak_time" count="2"/>
            <Allow class="off_peak_time" count="2"/>
          </Class>
        </Allow>
      </Quota>
      """
    And this policy XML:
      """
      <ResetQuota name="resetQuota">
        <Quota name="ClassQuota">
          <Identifier name="_default">
            <Class ref="request.header.classIdentifier">
              <Allow>2</Allow>
            </Class>
          </Identifier>
        </Quota>
      </ResetQuota>
      """
    And this proxy endpoint XML:
      """
      <ProxyEndpoint name="default">
        <PreFlow name="PreFlow"><Request></Request></PreFlow>
        <Flows>
          <Flow name="reset">
            <Request><Step><Name>resetQuota</Name></Step></Request>
            <Condition>proxy.pathsuffix MatchesPath "/reset"</Condition>
          </Flow>
          <Flow name="use">
            <Request><Step><Name>ClassQuota</Name></Step></Request>
          </Flow>
        </Flows>
        <HTTPProxyConnection><BasePath>/rq</BasePath></HTTPProxyConnection>
        <RouteRule name="noroute"/>
      </ProxyEndpoint>
      """
    And the inline bundle is deployed to "test"
    Given the request header "classIdentifier" is "peak_time"
    When I send GET /rq/use 3 times
    Then the response status is 429
    Given the request header "classIdentifier" is "off_peak_time"
    When I send GET /rq/use 3 times
    And I send GET /rq/reset
    And I send GET /rq/use
    Then the response status is 200
    Given the request header "classIdentifier" is "peak_time"
    When I send GET /rq/use
    Then the response status is 429

  # Apigee: reference/policies/reset-quota-policy#quotaelement
  # Apigee: reference/policies/reset-quota-policy#quotaidentifierelement
  Scenario: The counter of a quota that takes its settings from the API product is changed
    Given this policy XML:
      """
      <Quota name="Q-Product">
        <Identifier ref="verifyapikey.verify-api-key.client_id"/>
        <UseQuotaConfigInAPIProduct stepName="verify-api-key">
          <DefaultConfig>
            <Allow>1000</Allow>
            <Interval>1</Interval>
            <TimeUnit>week</TimeUnit>
          </DefaultConfig>
        </UseQuotaConfigInAPIProduct>
        <Distributed>true</Distributed>
        <Synchronous>true</Synchronous>
      </Quota>
      """
    And this policy XML:
      """
      <ResetQuota name="resetQuota">
        <Quota name="Q-Product">
          <Identifier ref="verifyapikey.verify-api-key.client_id">
            <Allow>1</Allow>
          </Identifier>
        </Quota>
      </ResetQuota>
      """
    And this policy XML:
      """
      <VerifyAPIKey name="verify-api-key">
        <APIKey ref="request.queryparam.apikey"/>
      </VerifyAPIKey>
      """
    And this proxy endpoint XML:
      """
      <ProxyEndpoint name="default">
        <PreFlow name="PreFlow"><Request><Step><Name>verify-api-key</Name></Step></Request></PreFlow>
        <Flows>
          <Flow name="reset">
            <Request><Step><Name>resetQuota</Name></Step></Request>
            <Condition>proxy.pathsuffix MatchesPath "/reset"</Condition>
          </Flow>
          <Flow name="use">
            <Request><Step><Name>Q-Product</Name></Step></Request>
          </Flow>
        </Flows>
        <HTTPProxyConnection><BasePath>/rq</BasePath></HTTPProxyConnection>
        <RouteRule name="noroute"/>
      </ProxyEndpoint>
      """
    And the inline bundle is deployed to "test"
    And an API product "plan" for the proxy "inline" with a quota of 2 per 1 hour
    And a developer "ada@example.com"
    And an app "plan-app" of developer "ada@example.com" with the API product "plan"
    When I send GET /rq/use?apikey=${key} 3 times
    Then the response status is 429
    When I send GET /rq/reset?apikey=${key}
    And I send GET /rq/use?apikey=${key} 2 times
    Then the response statuses were "200, 200, 429, 200, 200, 429"

  # Apigee: reference/policies/reset-quota-policy#runtime-errors
  Scenario: A quota policy that names no Quota in the proxy fails with InvalidRLPolicy
    Given this policy XML:
      """
      <Quota name="MyQuotaPolicy">
        <Interval>5</Interval>
        <TimeUnit>hour</TimeUnit>
        <Allow count="2"/>
      </Quota>
      """
    And this policy XML:
      """
      <ResetQuota name="resetQuota">
        <Quota name="NoSuchQuotaPolicy">
          <Identifier name="_default">
            <Allow>1</Allow>
          </Identifier>
        </Quota>
      </ResetQuota>
      """
    And this proxy endpoint XML:
      """
      <ProxyEndpoint name="default">
        <PreFlow name="PreFlow"><Request></Request></PreFlow>
        <Flows>
          <Flow name="reset">
            <Request><Step><Name>resetQuota</Name></Step></Request>
            <Condition>proxy.pathsuffix MatchesPath "/reset"</Condition>
          </Flow>
          <Flow name="use">
            <Request><Step><Name>MyQuotaPolicy</Name></Step></Request>
          </Flow>
        </Flows>
        <HTTPProxyConnection><BasePath>/rq</BasePath></HTTPProxyConnection>
        <RouteRule name="noroute"/>
      </ProxyEndpoint>
      """
    And the inline bundle is deployed to "test"
    When I send GET /rq/reset
    Then the response status is 500
    And the fault code is "policies.resetquota.InvalidRLPolicy"

  # Apigee: reference/policies/reset-quota-policy#runtime-errors
  Scenario: A quota reference with no value and no name fails with FailedToResolveRLPolicy
    Given this policy XML:
      """
      <Quota name="MyQuotaPolicy">
        <Interval>5</Interval>
        <TimeUnit>hour</TimeUnit>
        <Allow count="2"/>
      </Quota>
      """
    And this policy XML:
      """
      <ResetQuota name="resetQuota">
        <Quota ref="request.header.quotapolicy">
          <Identifier name="_default">
            <Allow>1</Allow>
          </Identifier>
        </Quota>
      </ResetQuota>
      """
    And this proxy endpoint XML:
      """
      <ProxyEndpoint name="default">
        <PreFlow name="PreFlow"><Request></Request></PreFlow>
        <Flows>
          <Flow name="reset">
            <Request><Step><Name>resetQuota</Name></Step></Request>
            <Condition>proxy.pathsuffix MatchesPath "/reset"</Condition>
          </Flow>
          <Flow name="use">
            <Request><Step><Name>MyQuotaPolicy</Name></Step></Request>
          </Flow>
        </Flows>
        <HTTPProxyConnection><BasePath>/rq</BasePath></HTTPProxyConnection>
        <RouteRule name="noroute"/>
      </ProxyEndpoint>
      """
    And the inline bundle is deployed to "test"
    When I send GET /rq/reset
    Then the response status is 500
    And the fault code is "policies.resetquota.FailedToResolveRLPolicy"

  # Apigee: reference/policies/reset-quota-policy#runtime-errors
  Scenario: An allow reference with no value and no text fails with FailedToResolveAllowCountRef
    Given this policy XML:
      """
      <Quota name="MyQuotaPolicy">
        <Interval>5</Interval>
        <TimeUnit>hour</TimeUnit>
        <Allow count="2"/>
      </Quota>
      """
    And this policy XML:
      """
      <ResetQuota name="resetQuota">
        <Quota name="MyQuotaPolicy">
          <Identifier name="_default">
            <Allow ref="request.header.allowquota"/>
          </Identifier>
        </Quota>
      </ResetQuota>
      """
    And this proxy endpoint XML:
      """
      <ProxyEndpoint name="default">
        <PreFlow name="PreFlow"><Request></Request></PreFlow>
        <Flows>
          <Flow name="reset">
            <Request><Step><Name>resetQuota</Name></Step></Request>
            <Condition>proxy.pathsuffix MatchesPath "/reset"</Condition>
          </Flow>
          <Flow name="use">
            <Request><Step><Name>MyQuotaPolicy</Name></Step></Request>
          </Flow>
        </Flows>
        <HTTPProxyConnection><BasePath>/rq</BasePath></HTTPProxyConnection>
        <RouteRule name="noroute"/>
      </ProxyEndpoint>
      """
    And the inline bundle is deployed to "test"
    When I send GET /rq/reset
    Then the fault code is "policies.resetquota.FailedToResolveAllowCountRef"

  # Apigee: reference/policies/reset-quota-policy#deployment-errors
  Scenario: An Allow that is not an integer is refused at deployment
    Given this policy XML:
      """
      <Quota name="MyQuotaPolicy">
        <Interval>5</Interval>
        <TimeUnit>hour</TimeUnit>
        <Allow count="2"/>
      </Quota>
      """
    And this policy XML:
      """
      <ResetQuota name="resetQuota">
        <Quota name="MyQuotaPolicy">
          <Identifier name="_default">
            <Allow>many</Allow>
          </Identifier>
        </Quota>
      </ResetQuota>
      """
    When I deploy the inline bundle to "test"
    Then the deployment is refused
    And the deployment error mentions "InvalidCount"

  # Apigee: reference/policies/reset-quota-policy#runtime-errors
  # ("not defined in the API proxy": a Quota of another proxy does not count)
  Scenario: A Quota policy of another proxy fails with InvalidRLPolicy
    Given this policy XML:
      """
      <APIProxy name="counted"/>
      """
    And this policy XML:
      """
      <Quota name="OtherQuota">
        <Interval>5</Interval>
        <TimeUnit>hour</TimeUnit>
        <Allow count="2"/>
      </Quota>
      """
    And this proxy endpoint XML:
      """
      <ProxyEndpoint name="default">
        <PreFlow name="PreFlow"><Request><Step><Name>OtherQuota</Name></Step></Request></PreFlow>
        <HTTPProxyConnection><BasePath>/counted</BasePath></HTTPProxyConnection>
        <RouteRule name="noroute"/>
      </ProxyEndpoint>
      """
    And the inline bundle is deployed to "test"
    And this policy XML:
      """
      <ResetQuota name="resetQuota">
        <Quota name="OtherQuota">
          <Identifier name="_default">
            <Allow>1</Allow>
          </Identifier>
        </Quota>
      </ResetQuota>
      """
    And this proxy endpoint XML:
      """
      <ProxyEndpoint name="default">
        <PreFlow name="PreFlow"><Request><Step><Name>resetQuota</Name></Step></Request></PreFlow>
        <HTTPProxyConnection><BasePath>/rq</BasePath></HTTPProxyConnection>
        <RouteRule name="noroute"/>
      </ProxyEndpoint>
      """
    And the inline bundle is deployed to "test"
    When I send GET /counted
    Then the response status is 200
    When I send GET /rq/reset
    Then the response status is 500
    And the fault code is "policies.resetquota.InvalidRLPolicy"
