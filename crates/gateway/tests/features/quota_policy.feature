Feature: Quota policy
  Every scenario runs one Quota policy named Q-1 in front of the backend.
  AM-Show copies the policy's flow variables into response headers, on
  success and in the fault response, so a scenario can read them.

  Background:
    Given this policy XML:
      """
      <AssignMessage name="AM-Show">
        <AssignTo createNew="false" type="response"/>
        <Set>
          <Headers>
            <Header name="X-Allowed">{ratelimit.Q-1.allowed.count}</Header>
            <Header name="X-Used">{ratelimit.Q-1.used.count}</Header>
            <Header name="X-Available">{ratelimit.Q-1.available.count}</Header>
            <Header name="X-Exceed">{ratelimit.Q-1.exceed.count}</Header>
            <Header name="X-Total-Exceed">{ratelimit.Q-1.total.exceed.count}</Header>
            <Header name="X-Expiry">{ratelimit.Q-1.expiry.time}</Header>
            <Header name="X-Identifier">{ratelimit.Q-1.identifier}</Header>
            <Header name="X-Class">{ratelimit.Q-1.class}</Header>
            <Header name="X-Class-Allowed">{ratelimit.Q-1.class.allowed.count}</Header>
            <Header name="X-Class-Used">{ratelimit.Q-1.class.used.count}</Header>
            <Header name="X-Class-Available">{ratelimit.Q-1.class.available.count}</Header>
            <Header name="X-Class-Exceed">{ratelimit.Q-1.class.exceed.count}</Header>
            <Header name="X-Failed">{ratelimit.Q-1.failed}</Header>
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

  Rule: When the count starts and resets

    # Apigee: reference/policies/quota-policy#first-request
    # Apigee: reference/policies/quota-policy#quotapolicytypes
    Scenario: With no type the count resets at the top of the hour
      Given this policy XML:
        """
        <Quota name="Q-1">
          <Interval>1</Interval>
          <TimeUnit>hour</TimeUnit>
          <Allow count="2"/>
        </Quota>
        """
      And the inline bundle is deployed to "test"
      And the clock is set to "2021-07-08 07:35:28"
      When I send GET /q 3 times
      Then the response statuses were "200, 200, 429"
      And the response header "X-Expiry" is "1625731200000"
      When the clock is set to "2021-07-08 07:59:59"
      And I send GET /q
      Then the response status is 429
      When the clock is set to "2021-07-08 08:00:00"
      And I send GET /q
      Then the response status is 200

    # Apigee: reference/policies/quota-policy#start-time
    # Apigee: reference/policies/quota-policy#quotapolicytypes
    Scenario: A calendar quota refreshes every interval counted from StartTime
      Given this policy XML:
        """
        <Quota name="Q-1" type="calendar">
          <StartTime>2021-02-18 10:30:00</StartTime>
          <Interval>5</Interval>
          <TimeUnit>hour</TimeUnit>
          <Allow count="1"/>
        </Quota>
        """
      And the inline bundle is deployed to "test"
      And the clock is set to "2021-02-18 15:29:59"
      When I send GET /q 2 times
      Then the response statuses were "200, 429"
      And the response header "X-Expiry" is "1613662200000"
      When the clock is set to "2021-02-18 15:30:00"
      And I send GET /q
      Then the response status is 200

    # Apigee: reference/policies/quota-policy#quotapolicytypes
    Scenario: A flexi quota starts at the first request and resets one interval later
      Given this policy XML:
        """
        <Quota name="Q-1" type="flexi">
          <Interval>1</Interval>
          <TimeUnit>minute</TimeUnit>
          <Allow count="1"/>
        </Quota>
        """
      And the inline bundle is deployed to "test"
      And the clock is set to "2021-07-08 10:00:30"
      When I send GET /q 2 times
      Then the response statuses were "200, 429"
      When the clock is set to "2021-07-08 10:01:29"
      And I send GET /q
      Then the response status is 429
      When the clock is set to "2021-07-08 10:01:30"
      And I send GET /q
      Then the response status is 200

    # Apigee: reference/policies/quota-policy#quotapolicytypes
    Scenario: A rolling window counts the requests of the preceding interval
      Given this policy XML:
        """
        <Quota name="Q-1" type="rollingwindow">
          <Interval>1</Interval>
          <TimeUnit>hour</TimeUnit>
          <Allow count="2"/>
        </Quota>
        """
      And the inline bundle is deployed to "test"
      And the clock is set to "2021-07-08 16:45:00"
      When I send GET /q
      And the clock is set to "2021-07-08 17:15:00"
      And I send GET /q
      And the clock is set to "2021-07-08 17:44:59"
      And I send GET /q
      Then the response statuses were "200, 200, 429"

    # Apigee: reference/policies/quota-policy#quotapolicytypes
    Scenario: A rolling window lets a request in once an earlier one is an interval old
      Given this policy XML:
        """
        <Quota name="Q-1" type="rollingwindow">
          <Interval>1</Interval>
          <TimeUnit>hour</TimeUnit>
          <Allow count="2"/>
        </Quota>
        """
      And the inline bundle is deployed to "test"
      And the clock is set to "2021-07-08 16:45:00"
      When I send GET /q
      And the clock is set to "2021-07-08 17:15:00"
      And I send GET /q
      And the clock is set to "2021-07-08 17:45:00"
      And I send GET /q 2 times
      Then the response statuses were "200, 200, 200, 429"

    @assumed
    # Assumed: the page says the policy counts the requests received in the
    # preceding window and does not say whether a rejected one is among them.
    # Rejected requests are left out, so a client is let in again one interval
    # after its last accepted request.
    # Apigee: reference/policies/quota-policy#quotapolicytypes
    Scenario: A request the rolling window rejects is not counted against later ones
      Given this policy XML:
        """
        <Quota name="Q-1" type="rollingwindow">
          <Interval>1</Interval>
          <TimeUnit>hour</TimeUnit>
          <Allow count="1"/>
        </Quota>
        """
      And the inline bundle is deployed to "test"
      And the clock is set to "2021-07-08 16:45:00"
      When I send GET /q
      And the clock is set to "2021-07-08 17:30:00"
      And I send GET /q
      And the clock is set to "2021-07-08 17:45:00"
      And I send GET /q
      Then the response statuses were "200, 429, 200"

    # Apigee: reference/policies/quota-policy#starttime
    Scenario: A StartTime with a one-digit month is accepted
      Given this policy XML:
        """
        <Quota name="Q-1" type="calendar">
          <StartTime>2021-7-16 12:00:00</StartTime>
          <Interval>1</Interval>
          <TimeUnit>month</TimeUnit>
          <Allow count="1"/>
        </Quota>
        """
      And the inline bundle is deployed to "test"
      When I send GET /q 2 times
      Then the response statuses were "200, 429"

  Rule: Allow, Interval and TimeUnit

    # Apigee: reference/policies/quota-policy#allow
    Scenario: Allow without a count allows 2000
      Given this policy XML:
        """
        <Quota name="Q-1">
          <Interval>1</Interval>
          <TimeUnit>hour</TimeUnit>
          <Allow/>
        </Quota>
        """
      And the inline bundle is deployed to "test"
      When I send GET /q
      Then the response header "X-Allowed" is "2000"

    # Apigee: reference/policies/quota-policy#allow
    # Apigee: reference/policies/quota-policy#dynamic-quotas-sample
    Scenario: countRef wins over count, and count is used when it does not resolve
      Given this policy XML:
        """
        <Quota name="Q-1">
          <Interval>1</Interval>
          <TimeUnit>hour</TimeUnit>
          <Allow count="200" countRef="request.header.limit"/>
        </Quota>
        """
      And the inline bundle is deployed to "test"
      When I send GET /q
      Then the response header "X-Allowed" is "200"
      When I send GET /q with headers:
        | limit | 5 |
      Then the response header "X-Allowed" is "5"

    # Apigee: reference/policies/quota-policy#interval
    # Apigee: reference/policies/quota-policy#timeunit
    Scenario: Interval and TimeUnit references win over the element text
      Given this policy XML:
        """
        <Quota name="Q-1">
          <Interval ref="request.header.interval">1</Interval>
          <TimeUnit ref="request.header.unit">hour</TimeUnit>
          <Allow count="1"/>
        </Quota>
        """
      And the inline bundle is deployed to "test"
      And the clock is set to "2021-07-08 07:00:30"
      And the request header "interval" is "2"
      And the request header "unit" is "minute"
      When I send GET /q 2 times
      Then the response statuses were "200, 429"
      When the clock is set to "2021-07-08 07:02:00"
      And I send GET /q
      Then the response status is 200

    # Apigee: reference/policies/quota-policy#class-example
    # Apigee: reference/policies/quota-policy#class
    Scenario: The class of the request chooses its limit and its counter
      Given this policy XML:
        """
        <Quota name="Q-1">
          <Interval>1</Interval>
          <TimeUnit>day</TimeUnit>
          <Allow>
            <Class ref="request.header.developer_segment">
              <Allow class="platinum" count="2"/>
              <Allow class="silver" count="1"/>
            </Class>
          </Allow>
        </Quota>
        """
      And the inline bundle is deployed to "test"
      When I send GET /q with headers:
        | developer_segment | silver |
      And I send GET /q with headers:
        | developer_segment | silver |
      And I send GET /q with headers:
        | developer_segment | platinum |
      Then the response statuses were "200, 429, 200"
      And the response header "X-Class" is "platinum"
      And the response header "X-Class-Allowed" is "2"
      And the response header "X-Class-Used" is "1"
      And the response header "X-Class-Available" is "1"
      And the response header "X-Class-Exceed" is "0"

    # Apigee: reference/policies/quota-policy#class-example
    Scenario: A class with no Allow gets the quota violation
      Given this policy XML:
        """
        <Quota name="Q-1">
          <Interval>1</Interval>
          <TimeUnit>day</TimeUnit>
          <Allow>
            <Class ref="request.header.developer_segment">
              <Allow class="platinum" count="2"/>
            </Class>
          </Allow>
        </Quota>
        """
      And the inline bundle is deployed to "test"
      When I send GET /q with headers:
        | developer_segment | bronze |
      Then the response status is 429
      And the fault name is "QuotaViolation"

  Rule: Identifier and MessageWeight

    # Apigee: reference/policies/quota-policy#set-identifier
    # Apigee: reference/policies/quota-policy#identifier
    Scenario: Each identifier value has its own counter
      Given this policy XML:
        """
        <Quota name="Q-1">
          <Identifier ref="request.header.clientId"/>
          <Interval>5</Interval>
          <TimeUnit>hour</TimeUnit>
          <Allow count="1"/>
        </Quota>
        """
      And the inline bundle is deployed to "test"
      When I send GET /q with headers:
        | clientId | app-a |
      And I send GET /q with headers:
        | clientId | app-b |
      And I send GET /q with headers:
        | clientId | app-a |
      Then the response statuses were "200, 200, 429"
      And the response header "X-Identifier" is "app-a"

    # Apigee: reference/policies/quota-policy#messageweight
    Scenario: A message of weight 2 uses the quota twice as fast
      Given this policy XML:
        """
        <Quota name="Q-1">
          <Interval>1</Interval>
          <TimeUnit>minute</TimeUnit>
          <Allow count="10"/>
          <MessageWeight ref="request.header.weight"/>
        </Quota>
        """
      And the inline bundle is deployed to "test"
      And the request header "weight" is "2"
      When I send POST /q 5 times
      Then the response status is 200
      And the response header "X-Used" is "10"
      When I send GET /q
      Then the response status is 429

    # Apigee: reference/policies/quota-policy#messageweight
    Scenario: A message of weight 0 does not affect the counter
      Given this policy XML:
        """
        <Quota name="Q-1">
          <Interval>1</Interval>
          <TimeUnit>minute</TimeUnit>
          <Allow count="1"/>
          <MessageWeight ref="request.header.weight"/>
        </Quota>
        """
      And the inline bundle is deployed to "test"
      When I send GET /q with headers:
        | weight | 0 |
      Then the response header "X-Used" is "0"
      When I send GET /q 2 times
      Then the response statuses were "200, 200, 429"

    # Apigee: reference/policies/quota-policy#how-quotas-are-counted-if-no-api-products-are-in-use
    Scenario: A policy attached in two places keeps a single counter
      Given this policy XML:
        """
        <Quota name="Q-1">
          <Interval>1</Interval>
          <TimeUnit>hour</TimeUnit>
          <Allow count="4"/>
        </Quota>
        """
      And a proxy "twice" with base path "/twice" that runs "Q-1, Q-1" on the request
      And the inline bundle is deployed to "test"
      When I send GET /twice 3 times
      Then the response statuses were "200, 200, 429"

  Rule: Flow variables

    # Apigee: reference/policies/quota-policy#variables
    # Apigee: reference/policies/quota-policy#access-counter
    Scenario: The count variables describe the quota after each request
      Given this policy XML:
        """
        <Quota name="Q-1">
          <Interval>5</Interval>
          <TimeUnit>hour</TimeUnit>
          <Allow count="2"/>
        </Quota>
        """
      And the inline bundle is deployed to "test"
      When I send GET /q
      Then the response header "X-Allowed" is "2"
      And the response header "X-Used" is "1"
      And the response header "X-Available" is "1"
      And the response header "X-Exceed" is "0"
      And the response header "X-Total-Exceed" is "0"
      And the response header "X-Identifier" is "_default"
      When I send GET /q 2 times
      Then the response status is 429
      And the response header "X-Available" is "0"
      And the response header "X-Exceed" is "1"
      And the response header "X-Total-Exceed" is "1"

    # Apigee: reference/policies/quota-policy#fault-variables
    # Apigee: reference/policies/quota-policy#example-fault-rule
    # Apigee: reference/policies/quota-policy#example-error-response
    Scenario: ratelimit.Q-1.failed is true when the policy throws the violation
      Given this policy XML:
        """
        <Quota name="Q-1">
          <Interval>1</Interval>
          <TimeUnit>hour</TimeUnit>
          <Allow count="1"/>
        </Quota>
        """
      And the inline bundle is deployed to "test"
      When I send GET /q 2 times
      Then the response status is 429
      And the fault code is "policies.ratelimit.QuotaViolation"
      And the fault string is "Rate limit quota violation. Quota limit  exceeded. Identifier : _default"
      And the response header "X-Failed" is "true"

  Rule: Runtime errors

    # Apigee: reference/policies/quota-policy#runtime-errors
    Scenario: An interval reference with no value fails with FailedToResolveQuotaIntervalReference
      Given this policy XML:
        """
        <Quota name="Q-1">
          <Interval ref="request.header.interval"/>
          <TimeUnit>hour</TimeUnit>
          <Allow count="1"/>
        </Quota>
        """
      And the inline bundle is deployed to "test"
      When I send GET /q
      Then the response status is 500
      And the fault code is "policies.ratelimit.FailedToResolveQuotaIntervalReference"
      And the response header "X-Failed" is "true"

    # Apigee: reference/policies/quota-policy#runtime-errors
    Scenario: A time unit reference with no value fails with FailedToResolveQuotaIntervalTimeUnitReference
      Given this policy XML:
        """
        <Quota name="Q-1">
          <Interval>1</Interval>
          <TimeUnit ref="request.header.unit"/>
          <Allow count="1"/>
        </Quota>
        """
      And the inline bundle is deployed to "test"
      When I send GET /q
      Then the response status is 500
      And the fault code is "policies.ratelimit.FailedToResolveQuotaIntervalTimeUnitReference"

    # Apigee: reference/policies/quota-policy#runtime-errors
    Scenario: A message weight that is not an integer fails with InvalidMessageWeight
      Given this policy XML:
        """
        <Quota name="Q-1">
          <Interval>1</Interval>
          <TimeUnit>hour</TimeUnit>
          <Allow count="1"/>
          <MessageWeight ref="request.header.weight"/>
        </Quota>
        """
      And the inline bundle is deployed to "test"
      When I send GET /q with headers:
        | weight | heavy |
      Then the response status is 500
      And the fault code is "policies.ratelimit.InvalidMessageWeight"

  Rule: Deployment errors

    # Apigee: reference/policies/quota-policy#deployment-errors
    Scenario: An interval that is not an integer is refused
      Given this policy XML:
        """
        <Quota name="Q-1">
          <Interval>0.1</Interval>
          <TimeUnit>hour</TimeUnit>
          <Allow count="1"/>
        </Quota>
        """
      When I deploy the inline bundle to "test"
      Then the deployment is refused
      And the deployment error mentions "InvalidQuotaInterval"

    # Apigee: reference/policies/quota-policy#deployment-errors
    Scenario: An unsupported time unit is refused
      Given this policy XML:
        """
        <Quota name="Q-1">
          <Interval>1</Interval>
          <TimeUnit>decade</TimeUnit>
          <Allow count="1"/>
        </Quota>
        """
      When I deploy the inline bundle to "test"
      Then the deployment is refused
      And the deployment error mentions "InvalidQuotaTimeUnit"

    # Apigee: reference/policies/quota-policy#deployment-errors
    Scenario: An unknown quota type is refused
      Given this policy XML:
        """
        <Quota name="Q-1" type="sliding">
          <Interval>1</Interval>
          <TimeUnit>hour</TimeUnit>
          <Allow count="1"/>
        </Quota>
        """
      When I deploy the inline bundle to "test"
      Then the deployment is refused
      And the deployment error mentions "InvalidQuotaType"

    # Apigee: reference/policies/quota-policy#deployment-errors
    Scenario: A StartTime in another format is refused
      Given this policy XML:
        """
        <Quota name="Q-1" type="calendar">
          <StartTime>7-16-2017 12:00:00</StartTime>
          <Interval>1</Interval>
          <TimeUnit>hour</TimeUnit>
          <Allow count="1"/>
        </Quota>
        """
      When I deploy the inline bundle to "test"
      Then the deployment is refused
      And the deployment error mentions "InvalidStartTime"

    # Apigee: reference/policies/quota-policy#deployment-errors
    Scenario: A StartTime on a quota that is not of type calendar is refused
      Given this policy XML:
        """
        <Quota name="Q-1" type="flexi">
          <StartTime>2021-02-18 10:30:00</StartTime>
          <Interval>1</Interval>
          <TimeUnit>hour</TimeUnit>
          <Allow count="1"/>
        </Quota>
        """
      When I deploy the inline bundle to "test"
      Then the deployment is refused
      And the deployment error mentions "StartTimeNotSupported"

    # Apigee: reference/policies/quota-policy#start-time
    Scenario: A calendar quota without StartTime is refused
      Given this policy XML:
        """
        <Quota name="Q-1" type="calendar">
          <Interval>1</Interval>
          <TimeUnit>hour</TimeUnit>
          <Allow count="1"/>
        </Quota>
        """
      When I deploy the inline bundle to "test"
      Then the deployment is refused
      And the deployment error mentions "StartTime"

    # Apigee: reference/policies/quota-policy#deployment-errors
    Scenario: A negative sync interval is refused
      Given this policy XML:
        """
        <Quota name="Q-1">
          <Interval>1</Interval>
          <TimeUnit>hour</TimeUnit>
          <Allow count="1"/>
          <Distributed>true</Distributed>
          <AsynchronousConfiguration>
            <SyncIntervalInSeconds>-1</SyncIntervalInSeconds>
          </AsynchronousConfiguration>
        </Quota>
        """
      When I deploy the inline bundle to "test"
      Then the deployment is refused
      And the deployment error mentions "InvalidSynchronizeIntervalForAsyncConfiguration"

    # Apigee: reference/policies/quota-policy#deployment-errors
    Scenario: An asynchronous configuration on a synchronous quota is refused
      Given this policy XML:
        """
        <Quota name="Q-1">
          <Interval>1</Interval>
          <TimeUnit>hour</TimeUnit>
          <Allow count="1"/>
          <Distributed>true</Distributed>
          <Synchronous>true</Synchronous>
          <AsynchronousConfiguration>
            <SyncIntervalInSeconds>20</SyncIntervalInSeconds>
          </AsynchronousConfiguration>
        </Quota>
        """
      When I deploy the inline bundle to "test"
      Then the deployment is refused
      And the deployment error mentions "InvalidAsynchronizeConfigurationForSynchronousQuota"

    # Apigee: reference/policies/quota-policy#class
    Scenario: Class and Identifier in one policy are refused
      Given this policy XML:
        """
        <Quota name="Q-1">
          <Identifier ref="client_id"/>
          <Interval>1</Interval>
          <TimeUnit>day</TimeUnit>
          <Allow>
            <Class ref="request.header.segment">
              <Allow class="gold" count="2"/>
            </Class>
          </Allow>
        </Quota>
        """
      When I deploy the inline bundle to "test"
      Then the deployment is refused
      And the deployment error mentions "Identifier"

    # Apigee: reference/policies/quota-policy#countonly
    Scenario: CountOnly without SharedName is refused
      Given this policy XML:
        """
        <Quota name="Q-1">
          <Interval>1</Interval>
          <TimeUnit>hour</TimeUnit>
          <Allow count="1"/>
          <CountOnly>true</CountOnly>
        </Quota>
        """
      When I deploy the inline bundle to "test"
      Then the deployment is refused
      And the deployment error mentions "SharedName"

    # Apigee: reference/policies/quota-policy#enforceonly
    Scenario: EnforceOnly without SharedName is refused
      Given this policy XML:
        """
        <Quota name="Q-1">
          <Interval>1</Interval>
          <TimeUnit>hour</TimeUnit>
          <Allow count="1"/>
          <EnforceOnly>true</EnforceOnly>
        </Quota>
        """
      When I deploy the inline bundle to "test"
      Then the deployment is refused
      And the deployment error mentions "SharedName"

    # Apigee: reference/policies/quota-policy#countonly
    Scenario: CountOnly together with EnforceOnly is refused
      Given this policy XML:
        """
        <Quota name="Q-1">
          <SharedName>common</SharedName>
          <Interval>1</Interval>
          <TimeUnit>hour</TimeUnit>
          <Allow count="1"/>
          <CountOnly>true</CountOnly>
          <EnforceOnly>true</EnforceOnly>
        </Quota>
        """
      When I deploy the inline bundle to "test"
      Then the deployment is refused
      And the deployment error mentions "EnforceOnly"
