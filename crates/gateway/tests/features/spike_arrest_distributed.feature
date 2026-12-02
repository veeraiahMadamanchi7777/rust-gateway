@needs-redis
Feature: SpikeArrest across gateway instances
  Two gateways share one Redis, as two Apigee message processors share a
  region. UseEffectiveCount chooses whether they share the count.

  Background:
    Given two gateways that share one Redis

  # Apigee: reference/policies/spike-arrest-policy#useeffectivecount ("If set to true,
  # SpikeArrest is distributed in a region. That means request counts are synchronized
  # across message processors")
  Scenario: With UseEffectiveCount true the gateways share one count
    Given this policy XML:
      """
      <SpikeArrest name="SA-1">
        <Rate>1pm</Rate>
        <UseEffectiveCount>true</UseEffectiveCount>
      </SpikeArrest>
      """
    And a proxy "shared" with base path "/sa" that runs "SA-1" on the request
    And the inline bundle is deployed to "test"
    When I send GET /sa
    And I send GET /sa to the second gateway
    Then the response statuses were "200, 429"

  # Apigee: reference/policies/spike-arrest-policy#useeffectivecount (only true is
  # "distributed in a region"; false smooths the rate with a token bucket)
  Scenario: With UseEffectiveCount false each gateway smooths its own traffic
    Given this policy XML:
      """
      <SpikeArrest name="SA-1">
        <Rate>1pm</Rate>
        <UseEffectiveCount>false</UseEffectiveCount>
      </SpikeArrest>
      """
    And a proxy "local" with base path "/sa" that runs "SA-1" on the request
    And the inline bundle is deployed to "test"
    When I send GET /sa
    And I send GET /sa to the second gateway
    And I send GET /sa
    Then the response statuses were "200, 200, 429"
