@gateway-only @needs-redis
Feature: Store errors in the metrics
  A store that fails is counted on the metrics page; the policies fail
  open, so the request is still served.

  Scenario: Store errors are counted by store
    Given two gateways that share one Redis
    And this policy XML:
      """
      <SpikeArrest name="SA-1">
        <Rate>2pm</Rate>
        <UseEffectiveCount>true</UseEffectiveCount>
      </SpikeArrest>
      """
    And a proxy "orders" with base path "/orders" that runs "SA-1" on the request
    And the inline bundle is deployed to "test"
    And the shared Redis stops
    When I send GET /orders
    Then the response status is 200
    And the metric 'gateway_store_errors_total{store="counters"}' is at least 1
