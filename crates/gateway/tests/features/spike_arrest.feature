Feature: SpikeArrest
  Every scenario runs one SpikeArrest policy named SA-1 in front of the
  backend. AM-Show copies the policy's flow variables into response headers,
  on success and in the fault response, so a scenario can read them.

  Background:
    Given this policy XML:
      """
      <AssignMessage name="AM-Show">
        <AssignTo createNew="false" type="response"/>
        <Set>
          <Headers>
            <Header name="X-Available">{ratelimit.SA-1.available.count}</Header>
            <Header name="X-Exceed">{ratelimit.SA-1.exceed.count}</Header>
            <Header name="X-Failed">{ratelimit.SA-1.failed}</Header>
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
          <Request><Step><Name>SA-1</Name></Step></Request>
          <Response><Step><Name>AM-Show</Name></Step></Response>
        </PreFlow>
        <HTTPProxyConnection><BasePath>/sa</BasePath></HTTPProxyConnection>
        <RouteRule name="default"><TargetEndpoint>default</TargetEndpoint></RouteRule>
      </ProxyEndpoint>
      """
    And this target endpoint XML:
      """
      <TargetEndpoint name="default">
        <HTTPTargetConnection><URL>https://orders.internal.example.com</URL></HTTPTargetConnection>
      </TargetEndpoint>
      """

  Rule: Smoothing (UseEffectiveCount false, the default)

    # Apigee: reference/policies/spike-arrest-policy#example-1
    Scenario: 5ps allows one request in every 200 millisecond interval
      Given this policy XML:
        """
        <SpikeArrest name="SA-1">
          <Rate>5ps</Rate>
          <UseEffectiveCount>false</UseEffectiveCount>
        </SpikeArrest>
        """
      And the inline bundle is deployed to "test"
      When I send GET /sa
      And I send GET /sa
      And the clock advances 199 milliseconds
      And I send GET /sa
      And the clock advances 1 millisecond
      And I send GET /sa
      Then the response statuses were "200, 429, 429, 200"

    # Apigee: reference/policies/spike-arrest-policy#false-default
    Scenario: 30pm allows one request every 2 seconds
      Given this policy XML:
        """
        <SpikeArrest name="SA-1">
          <Rate>30pm</Rate>
          <UseEffectiveCount>false</UseEffectiveCount>
        </SpikeArrest>
        """
      And the inline bundle is deployed to "test"
      When I send GET /sa
      And the clock advances 1 second
      And I send GET /sa
      And the clock advances 1 second
      And I send GET /sa
      Then the response statuses were "200, 429, 200"

    # Apigee: reference/policies/spike-arrest-policy#false-default
    Scenario: 10ps allows one request every 100 milliseconds
      Given this policy XML:
        """
        <SpikeArrest name="SA-1">
          <Rate>10ps</Rate>
          <UseEffectiveCount>false</UseEffectiveCount>
        </SpikeArrest>
        """
      And the inline bundle is deployed to "test"
      When I send GET /sa
      And the clock advances 99 milliseconds
      And I send GET /sa
      And the clock advances 1 millisecond
      And I send GET /sa
      Then the response statuses were "200, 429, 200"

    # Apigee: reference/policies/spike-arrest-policy#useeffectivecount
    Scenario: Without UseEffectiveCount the rate is smoothed
      Given this policy XML:
        """
        <SpikeArrest name="SA-1">
          <Rate>12pm</Rate>
        </SpikeArrest>
        """
      And the inline bundle is deployed to "test"
      When I send GET /sa 2 times
      Then the response statuses were "200, 429"

    @assumed
    # Assumed: the page says per-second rates are "smoothed into intervals of
    # milliseconds" and that smoothing counts whole requests, and gives no
    # example above 1000ps. Taken to mean the interval is never shorter than
    # one millisecond: 2000ps is two requests in each millisecond.
    Scenario: A rate above 1000ps is smoothed into one-millisecond intervals
      Given this policy XML:
        """
        <SpikeArrest name="SA-1">
          <Rate>2000ps</Rate>
        </SpikeArrest>
        """
      And the inline bundle is deployed to "test"
      When I send GET /sa 3 times
      And the clock advances 1 millisecond
      And I send GET /sa
      Then the response statuses were "200, 200, 429, 200"

    @assumed
    # Assumed: as above. The benchmark's 1000000ps is 1000 requests in each
    # millisecond, so requests that arrive together are not rejected.
    Scenario: 1000000ps lets requests that arrive in the same instant through
      Given this policy XML:
        """
        <SpikeArrest name="SA-1">
          <Rate>1000000ps</Rate>
        </SpikeArrest>
        """
      And the inline bundle is deployed to "test"
      When I send GET /sa 50 times
      Then the response status is 200
      And the backend received 50 requests

  Rule: Sliding window (UseEffectiveCount true)

    # Apigee: reference/policies/spike-arrest-policy#example-2
    # Apigee: reference/policies/spike-arrest-policy#true
    # Apigee: reference/policies/spike-arrest-policy#example-error-response
    Scenario: 12pm allows a burst of 12 and rejects the 13th
      Given this policy XML:
        """
        <SpikeArrest name="SA-1">
          <Rate>12pm</Rate>
          <UseEffectiveCount>true</UseEffectiveCount>
        </SpikeArrest>
        """
      And the inline bundle is deployed to "test"
      When I send GET /sa 13 times
      Then the response status is 429
      And the fault name is "SpikeArrestViolation"
      And the fault code is "policies.ratelimit.SpikeArrestViolation"
      And the fault string is "Spike arrest violation. Allowed rate : 12pm"
      And the backend received 12 requests

    # Apigee: reference/policies/spike-arrest-policy#true
    Scenario: The window slides: a request is allowed once the burst is a minute old
      Given this policy XML:
        """
        <SpikeArrest name="SA-1">
          <Rate>12pm</Rate>
          <UseEffectiveCount>true</UseEffectiveCount>
        </SpikeArrest>
        """
      And the inline bundle is deployed to "test"
      When I send GET /sa 12 times
      And the clock advances 59 seconds
      And I send GET /sa
      Then the response status is 429
      When the clock advances 1 second
      And I send GET /sa
      Then the response status is 200

  Rule: Identifier, MessageWeight and Rate references

    # Apigee: reference/policies/spike-arrest-policy#identifier
    Scenario: Each identifier value has its own rate
      Given this policy XML:
        """
        <SpikeArrest name="SA-1">
          <Identifier ref="request.header.client-id"/>
          <Rate>1pm</Rate>
          <UseEffectiveCount>true</UseEffectiveCount>
        </SpikeArrest>
        """
      And the inline bundle is deployed to "test"
      When I send GET /sa with headers:
        | client-id | app-a |
      And I send GET /sa with headers:
        | client-id | app-b |
      And I send GET /sa with headers:
        | client-id | app-a |
      Then the response statuses were "200, 200, 429"

    # Apigee: reference/policies/spike-arrest-policy#messageweight
    Scenario: With 10pm and a weight of 2 only five messages a minute pass
      Given this policy XML:
        """
        <SpikeArrest name="SA-1">
          <Rate>10pm</Rate>
          <MessageWeight ref="request.header.weight"/>
          <UseEffectiveCount>true</UseEffectiveCount>
        </SpikeArrest>
        """
      And the inline bundle is deployed to "test"
      And the request header "weight" is "2"
      When I send GET /sa 6 times
      Then the response statuses were "200, 200, 200, 200, 200, 429"

    # Apigee: reference/policies/spike-arrest-policy#example-4
    # Apigee: reference/policies/spike-arrest-policy#rate
    Scenario: The rate is read from the referenced variable, else from the element text
      Given this policy XML:
        """
        <SpikeArrest name="SA-1">
          <Rate ref="request.header.custom_rate">1pm</Rate>
          <UseEffectiveCount>true</UseEffectiveCount>
        </SpikeArrest>
        """
      And the inline bundle is deployed to "test"
      When I send GET /sa 2 times
      Then the response statuses were "200, 429"
      When I send GET /sa with headers:
        | custom_rate | 10ps |
      Then the response status is 200

    # Apigee: reference/policies/spike-arrest-policy#runtime-errors
    # Apigee: reference/policies/spike-arrest-policy#fault-variables
    Scenario: A rate reference with no value and no text fails with FailedToResolveSpikeArrestRate
      Given this policy XML:
        """
        <SpikeArrest name="SA-1">
          <Rate ref="request.header.runtime_rate"/>
          <UseEffectiveCount>true</UseEffectiveCount>
        </SpikeArrest>
        """
      And the inline bundle is deployed to "test"
      When I send GET /sa
      Then the response status is 500
      And the fault code is "policies.ratelimit.FailedToResolveSpikeArrestRate"
      And the response header "X-Failed" is "true"

    # Apigee: reference/policies/spike-arrest-policy#runtime-errors
    Scenario: A message weight that is not an integer fails with InvalidMessageWeight
      Given this policy XML:
        """
        <SpikeArrest name="SA-1">
          <Rate>10pm</Rate>
          <MessageWeight ref="request.header.weight"/>
          <UseEffectiveCount>true</UseEffectiveCount>
        </SpikeArrest>
        """
      And the inline bundle is deployed to "test"
      When I send GET /sa with headers:
        | weight | 1.5 |
      Then the response status is 500
      And the fault code is "policies.ratelimit.InvalidMessageWeight"

    # Apigee: reference/policies/spike-arrest-policy#deployment-errors
    Scenario: A rate without ps or pm is refused at deployment
      Given this policy XML:
        """
        <SpikeArrest name="SA-1">
          <Rate>5</Rate>
        </SpikeArrest>
        """
      When I deploy the inline bundle to "test"
      Then the deployment is refused
      And the deployment error mentions "InvalidAllowedRate"

    # Apigee: reference/policies/spike-arrest-policy#deployment-errors
    Scenario: A rate that is not an integer is refused at deployment
      Given this policy XML:
        """
        <SpikeArrest name="SA-1">
          <Rate>1.5ps</Rate>
        </SpikeArrest>
        """
      When I deploy the inline bundle to "test"
      Then the deployment is refused
      And the deployment error mentions "InvalidAllowedRate"

  Rule: Flow variables

    # Apigee: reference/policies/spike-arrest-policy#variables
    Scenario: available.count and exceed.count describe the current window
      Given this policy XML:
        """
        <SpikeArrest name="SA-1">
          <Rate>3pm</Rate>
          <UseEffectiveCount>true</UseEffectiveCount>
        </SpikeArrest>
        """
      And the inline bundle is deployed to "test"
      When I send GET /sa
      Then the response header "X-Available" is "2"
      And the response header "X-Exceed" is "0"
      When I send GET /sa 3 times
      Then the response status is 429
      And the response header "X-Available" is "0"
      And the response header "X-Exceed" is "1"

    # Apigee: reference/policies/spike-arrest-policy#fault-variables
    Scenario: ratelimit.SA-1.failed is true once the policy has thrown the fault
      Given this policy XML:
        """
        <SpikeArrest name="SA-1">
          <Rate>1pm</Rate>
          <UseEffectiveCount>true</UseEffectiveCount>
        </SpikeArrest>
        """
      And the inline bundle is deployed to "test"
      When I send GET /sa 2 times
      Then the response status is 429
      And the response header "X-Failed" is "true"
