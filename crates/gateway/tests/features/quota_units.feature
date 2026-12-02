Feature: Quota time units, sync interval floor and the class exceed total
  Q-1 runs in front of the backend; AM-Show copies its class variables
  into response headers, on success and in the fault response.

  Background:
    Given this policy XML:
      """
      <AssignMessage name="AM-Show">
        <AssignTo createNew="false" type="response"/>
        <Set>
          <Headers>
            <Header name="X-Class-Exceed">{ratelimit.Q-1.class.exceed.count}</Header>
            <Header name="X-Class-Total-Exceed">{ratelimit.Q-1.class.total.exceed.count}</Header>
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
          <Request><Step><Name>Q-1</Name></Step></Request>
          <Response><Step><Name>AM-Show</Name></Step></Response>
        </PreFlow>
        <HTTPProxyConnection><BasePath>/q</BasePath></HTTPProxyConnection>
        <RouteRule name="default"><TargetEndpoint>default</TargetEndpoint></RouteRule>
      </ProxyEndpoint>
      """
    And this target endpoint XML:
      """
      <TargetEndpoint name="default">
        <HTTPTargetConnection><URL>https://orders.internal.example.com</URL></HTTPTargetConnection>
      </TargetEndpoint>
      """

  # Apigee: reference/policies/quota-policy#timeunit ("The Quota policy also supports second
  # as the time unit ... only supported for non-distributed counters")
  Scenario: A quota counted per second resets every second
    Given this policy XML:
      """
      <Quota name="Q-1">
        <Interval>1</Interval>
        <TimeUnit>second</TimeUnit>
        <Allow count="1"/>
      </Quota>
      """
    And the inline bundle is deployed to "test"
    And the clock is set to "2021-07-08 07:00:00"
    When I send GET /q 2 times
    Then the response statuses were "200, 429"
    When the clock advances 1 seconds
    And I send GET /q
    Then the response status is 200

  # Apigee: reference/policies/quota-policy#timeunit
  @assumed
  # Assumed: second is "only supported for non-distributed counters"; the page names no error, InvalidQuotaTimeUnit (its unsupported time unit error) is assumed.
  Scenario: A distributed quota counted per second is refused
    Given this policy XML:
      """
      <Quota name="Q-1">
        <Interval>1</Interval>
        <TimeUnit>second</TimeUnit>
        <Allow count="1"/>
        <Distributed>true</Distributed>
      </Quota>
      """
    When I deploy the inline bundle to "test"
    Then the deployment is refused
    And the deployment error mentions "InvalidQuotaTimeUnit"

  # Apigee: reference/policies/quota-policy#variables (class.total.exceed.count:
  # "the sum of class.exceed.count for all quota intervals")
  Scenario: The class exceed total adds up the rejected requests of every interval
    Given this policy XML:
      """
      <Quota name="Q-1">
        <Interval>1</Interval>
        <TimeUnit>minute</TimeUnit>
        <Allow>
          <Class ref="request.header.developer_segment">
            <Allow class="silver" count="1"/>
          </Class>
        </Allow>
      </Quota>
      """
    And the inline bundle is deployed to "test"
    And the clock is set to "2021-07-08 07:00:00"
    And the request header "developer_segment" is "silver"
    When I send GET /q 3 times
    Then the response statuses were "200, 429, 429"
    And the response header "X-Class-Total-Exceed" is "2"
    When the clock advances 1 minutes
    And I send GET /q 2 times
    Then the response statuses were "200, 429, 429, 200, 429"
    And the response header "X-Class-Total-Exceed" is "3"
