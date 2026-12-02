@gateway-only
Feature: Graceful shutdown
  Told to stop (SIGTERM or SIGINT for `rust-gateway run`), the gateway
  stops accepting connections, lets the requests in flight finish for a
  grace period (`shutdown_grace_seconds` in the configuration file, 30 by
  default), then closes what is left. Apigee has no counterpart: this is
  the gateway's own process behaviour.

  Background:
    Given a proxy "slow" with base path "/slow" that runs "" on the request
    And the inline bundle is deployed to "test"

  Scenario: A request in flight finishes within the grace period
    Given the backend takes 400 ms to respond
    When I send GET /slow/report and the gateway shuts down with a grace period of 5000 ms while it is in flight
    Then the response status is 200
    And the backend received 1 request

  Scenario: No new connection is accepted once shutdown has begun
    Given the backend takes 400 ms to respond
    When I send GET /slow/report and the gateway shuts down with a grace period of 5000 ms while it is in flight
    Then the gateway accepts no new connections

  Scenario: Shutdown does not wait for the whole grace period when nothing is in flight
    When the gateway shuts down with a grace period of 30000 ms
    Then the shutdown took less than 2000 ms
    And the gateway accepts no new connections

  Scenario: An idle keep-alive connection does not hold up the shutdown
    When I send GET /slow/report
    And the gateway shuts down with a grace period of 30000 ms
    Then the shutdown took less than 2000 ms

  Scenario: A request still in flight when the grace period ends is cut off
    Given the backend takes 3000 ms to respond
    When I send GET /slow/report and the gateway shuts down with a grace period of 200 ms while it is in flight
    Then the request in flight was cut off
    And the shutdown took less than 2000 ms

  Scenario: Shutdown waits within the grace period for the PostClientFlow of a finished request
    Given this policy XML:
      """
      <ServiceCallout name="SC-Audit">
        <Request><Set><Verb>POST</Verb></Set></Request>
        <Response>audit.response</Response>
        <HTTPTargetConnection><URL>https://audit.example.com/log</URL></HTTPTargetConnection>
      </ServiceCallout>
      """
    And this proxy endpoint XML:
      """
      <ProxyEndpoint name="default">
        <PostClientFlow name="PostClientFlow"><Response><Step><Name>SC-Audit</Name></Step></Response></PostClientFlow>
        <HTTPProxyConnection><BasePath>/audited</BasePath></HTTPProxyConnection>
        <RouteRule name="default"><TargetEndpoint>default</TargetEndpoint></RouteRule>
      </ProxyEndpoint>
      """
    And this target endpoint XML:
      """
      <TargetEndpoint name="default">
        <HTTPTargetConnection><URL>https://orders.example.com</URL></HTTPTargetConnection>
      </TargetEndpoint>
      """
    And the inline bundle is deployed to "test"
    And the backend takes 400 ms to respond
    When I send GET /audited/report and the gateway shuts down with a grace period of 5000 ms while it is in flight
    Then the response status is 200
    And the backend received 2 requests

