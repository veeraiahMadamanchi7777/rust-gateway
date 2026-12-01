@gateway-only
Feature: Prometheus metrics on the management listener
  GET /metrics on the management port answers in the Prometheus text
  format, without the admin token. Apigee has no counterpart.

  Background:
    Given this policy XML:
      """
      <SpikeArrest name="SA-1">
        <Rate>2pm</Rate>
        <UseEffectiveCount>true</UseEffectiveCount>
      </SpikeArrest>
      """
    And a proxy "orders" with base path "/orders" that runs "SA-1" on the request
    And the inline bundle is deployed to "test"

  Scenario: The metrics page is Prometheus text and needs no token
    When I read the metrics
    Then the metrics content type is "text/plain; version=0.0.4"
    And the metrics mention "# TYPE gateway_requests_total counter"
    And the metrics mention "# TYPE gateway_request_duration_seconds histogram"

  Scenario: Requests are counted by proxy and status, with a latency histogram
    When I send GET /orders 3 times
    Then the metric 'gateway_requests_total{environment="test",proxy="orders",status="200"}' is 2
    And the metric 'gateway_requests_total{environment="test",proxy="orders",status="429"}' is 1
    And the metric 'gateway_request_duration_seconds_count{environment="test",proxy="orders"}' is 3
    And the metric 'gateway_request_duration_seconds_bucket{environment="test",proxy="orders",le="+Inf"}' is 3

  Scenario: Policy steps are counted and timed by proxy and policy
    When I send GET /orders 3 times
    Then the metric 'gateway_policy_executions_total{environment="test",proxy="orders",policy="SA-1",result="ok"}' is 2
    And the metric 'gateway_policy_executions_total{environment="test",proxy="orders",policy="SA-1",result="fault"}' is 1
    And the metric 'gateway_policy_duration_seconds_count{environment="test",proxy="orders",policy="SA-1"}' is 3

  Scenario: Target calls are counted and timed by proxy and target endpoint
    When I send GET /orders 3 times
    Then the metric 'gateway_target_duration_seconds_count{environment="test",proxy="orders",target="default"}' is 2

  Scenario: Faults are counted by fault name
    When I send GET /orders 3 times
    Then the metric 'gateway_faults_total{environment="test",proxy="orders",fault="SpikeArrestViolation"}' is 1

  Scenario: No request is in flight once the responses are sent
    When I send GET /orders 2 times
    Then the metric 'gateway_requests_in_flight' is 0

  Scenario: A request waiting for the backend is in flight
    Given the backend takes 600 ms to respond
    When I send GET /orders without waiting for the response
    Then the metric 'gateway_requests_in_flight' is 1

  Scenario: Snapshot reloads are counted
    When I read the metrics
    Then the metric 'gateway_snapshot_reloads_total{result="ok"}' is at least 1
