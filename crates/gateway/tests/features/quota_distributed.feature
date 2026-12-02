@needs-redis
Feature: Quota across gateway instances
  Two gateways share one Redis, as two Apigee nodes share the central
  counter. Q-1 allows two calls an hour.

  Background:
    Given two gateways that share one Redis

  # Apigee: reference/policies/quota-policy#distributed
  Scenario: Without Distributed each node keeps its own count
    Given this policy XML:
      """
      <Quota name="Q-1">
        <Interval>1</Interval>
        <TimeUnit>hour</TimeUnit>
        <Allow count="2"/>
      </Quota>
      """
    And a proxy "local" with base path "/q" that runs "Q-1" on the request
    And the inline bundle is deployed to "test"
    When I send GET /q 3 times
    Then the response statuses were "200, 200, 429"
    When I send GET /q to the second gateway
    Then the response status is 200

  # Apigee: reference/policies/quota-policy#distributed
  # Apigee: reference/policies/quota-policy#synchronous
  Scenario: Distributed and Synchronous keep one count that every request updates
    Given this policy XML:
      """
      <Quota name="Q-1">
        <Interval>1</Interval>
        <TimeUnit>hour</TimeUnit>
        <Allow count="2"/>
        <Distributed>true</Distributed>
        <Synchronous>true</Synchronous>
      </Quota>
      """
    And a proxy "central" with base path "/q" that runs "Q-1" on the request
    And the inline bundle is deployed to "test"
    When I send GET /q
    And I send GET /q to the second gateway
    And I send GET /q to the second gateway
    And I send GET /q
    Then the response statuses were "200, 200, 429, 429"

  # Apigee: reference/policies/quota-policy#synchronous
  # Apigee: reference/policies/quota-policy#asynchronousconfiguration
  Scenario: An asynchronous quota lets calls over the limit through until the nodes synchronize after 10 seconds
    Given this policy XML:
      """
      <Quota name="Q-1">
        <Interval>1</Interval>
        <TimeUnit>hour</TimeUnit>
        <Allow count="2"/>
        <Distributed>true</Distributed>
        <Synchronous>false</Synchronous>
      </Quota>
      """
    And a proxy "lazy" with base path "/q" that runs "Q-1" on the request
    And the inline bundle is deployed to "test"
    And the clock is set to "2021-07-08 07:00:00"
    When I send GET /q 2 times
    And I send GET /q to the second gateway
    Then the response statuses were "200, 200, 200"
    When the clock advances 10 seconds
    And I send GET /q
    And I send GET /q to the second gateway
    Then the response statuses were "200, 200, 200, 429, 429"

  # Apigee: reference/policies/quota-policy#syncintervalinseconds
  Scenario: SyncIntervalInSeconds replaces the 10 second interval
    Given this policy XML:
      """
      <Quota name="Q-1">
        <Interval>1</Interval>
        <TimeUnit>hour</TimeUnit>
        <Allow count="2"/>
        <Distributed>true</Distributed>
        <AsynchronousConfiguration>
          <SyncIntervalInSeconds>20</SyncIntervalInSeconds>
        </AsynchronousConfiguration>
      </Quota>
      """
    And a proxy "slow" with base path "/q" that runs "Q-1" on the request
    And the inline bundle is deployed to "test"
    And the clock is set to "2021-07-08 07:00:00"
    When I send GET /q 2 times
    And I send GET /q to the second gateway
    And the clock advances 10 seconds
    And I send GET /q
    And I send GET /q to the second gateway
    Then the response statuses were "200, 200, 200, 429, 200"
    When the clock advances 10 seconds
    And I send GET /q
    And I send GET /q to the second gateway
    Then the response statuses were "200, 200, 200, 429, 200, 429, 429"

  # Apigee: reference/policies/quota-policy#syncmessagecount
  Scenario: SyncMessageCount synchronizes after that many requests on a node
    Given this policy XML:
      """
      <Quota name="Q-1">
        <Interval>1</Interval>
        <TimeUnit>hour</TimeUnit>
        <Allow count="5"/>
        <Distributed>true</Distributed>
        <AsynchronousConfiguration>
          <SyncMessageCount>2</SyncMessageCount>
        </AsynchronousConfiguration>
      </Quota>
      """
    And a proxy "counted" with base path "/q" that runs "Q-1" on the request
    And the inline bundle is deployed to "test"
    And the clock is set to "2021-07-08 07:00:00"
    When I send GET /q 3 times
    And I send GET /q to the second gateway 3 times
    And I send GET /q 2 times
    Then the response statuses were "200, 200, 200, 200, 200, 200, 200, 429"

  # Apigee: reference/policies/quota-policy#syncintervalinseconds ("The sync interval must be
  # >= 10 seconds")
  @assumed
  # Assumed: the page sets the floor but refuses only negative values; a value under 10 is used as 10.
  Scenario: A SyncIntervalInSeconds under 10 is used as 10
    Given this policy XML:
      """
      <Quota name="Q-1">
        <Interval>1</Interval>
        <TimeUnit>hour</TimeUnit>
        <Allow count="2"/>
        <Distributed>true</Distributed>
        <AsynchronousConfiguration>
          <SyncIntervalInSeconds>5</SyncIntervalInSeconds>
        </AsynchronousConfiguration>
      </Quota>
      """
    And a proxy "floored" with base path "/q" that runs "Q-1" on the request
    And the inline bundle is deployed to "test"
    And the clock is set to "2021-07-08 07:00:00"
    When I send GET /q 2 times
    And I send GET /q to the second gateway
    And the clock advances 5 seconds
    And I send GET /q
    And I send GET /q to the second gateway
    Then the response statuses were "200, 200, 200, 429, 200"
    When the clock advances 5 seconds
    And I send GET /q
    And I send GET /q to the second gateway
    Then the response statuses were "200, 200, 200, 429, 200, 429, 429"
