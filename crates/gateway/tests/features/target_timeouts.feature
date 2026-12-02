Feature: Per-target timeouts from the endpoint properties
  The TargetEndpoint transport properties `connect.timeout.millis` and
  `io.timeout.millis`, and the ProxyEndpoint property `api.timeout`.

  Background:
    Given a proxy "timeouts" with base path "/timeouts" that runs "" on the request

  # Apigee: reference/endpoint-properties-reference (TargetEndpoint Transport Property Specification, io.timeout.millis)
  Scenario: A backend slower than io.timeout.millis gets 504 Gateway Timeout
    Given this target endpoint XML:
      """
      <TargetEndpoint name="default">
        <HTTPTargetConnection>
          <URL>http://backend.example.com</URL>
          <Properties>
            <Property name="io.timeout.millis">100</Property>
          </Properties>
        </HTTPTargetConnection>
      </TargetEndpoint>
      """
    And the inline bundle is deployed to "test"
    And the backend takes 600 ms to respond
    When I send GET /timeouts/slow
    Then the response status is 504

  @assumed
  # Assumed: the fault code and fault string of an I/O timeout are not on the properties page; these are the ones Apigee's runtime sends
  Scenario: The I/O timeout fault is messaging.adaptors.http.flow.GatewayTimeout
    Given this target endpoint XML:
      """
      <TargetEndpoint name="default">
        <HTTPTargetConnection>
          <URL>http://backend.example.com</URL>
          <Properties>
            <Property name="io.timeout.millis">100</Property>
          </Properties>
        </HTTPTargetConnection>
      </TargetEndpoint>
      """
    And the inline bundle is deployed to "test"
    And the backend takes 600 ms to respond
    When I send GET /timeouts/slow
    Then the fault code is "messaging.adaptors.http.flow.GatewayTimeout"
    And the fault string is "Gateway Timeout"

  # Apigee: reference/endpoint-properties-reference (TargetEndpoint Transport Property Specification, io.timeout.millis)
  Scenario: A backend faster than io.timeout.millis is answered normally
    Given this target endpoint XML:
      """
      <TargetEndpoint name="default">
        <HTTPTargetConnection>
          <URL>http://backend.example.com</URL>
          <Properties>
            <Property name="io.timeout.millis">2000</Property>
          </Properties>
        </HTTPTargetConnection>
      </TargetEndpoint>
      """
    And the inline bundle is deployed to "test"
    And the backend takes 100 ms to respond
    When I send GET /timeouts/ok
    Then the response status is 200

  # Apigee: reference/endpoint-properties-reference (TargetEndpoint Transport Property Specification, connect.timeout.millis)
  Scenario: A connection not made within connect.timeout.millis gets 503
    Given a backend that never accepts connections
    And this target endpoint XML:
      """
      <TargetEndpoint name="default">
        <HTTPTargetConnection>
          <URL>http://${stalled.backend}</URL>
          <Properties>
            <Property name="connect.timeout.millis">200</Property>
            <Property name="io.timeout.millis">1500</Property>
          </Properties>
        </HTTPTargetConnection>
      </TargetEndpoint>
      """
    And the inline bundle is deployed to "test"
    When I send GET /timeouts/unreachable
    Then the response status is 503

  @assumed
  # Assumed: the connect timeout's fault code is not on the properties page; Apigee's runtime sends ServiceUnavailable
  Scenario: The connect timeout fault is messaging.adaptors.http.flow.ServiceUnavailable
    Given a backend that never accepts connections
    And this target endpoint XML:
      """
      <TargetEndpoint name="default">
        <HTTPTargetConnection>
          <URL>http://${stalled.backend}</URL>
          <Properties>
            <Property name="connect.timeout.millis">200</Property>
            <Property name="io.timeout.millis">1500</Property>
          </Properties>
        </HTTPTargetConnection>
      </TargetEndpoint>
      """
    And the inline bundle is deployed to "test"
    When I send GET /timeouts/unreachable
    Then the fault code is "messaging.adaptors.http.flow.ServiceUnavailable"

  # Apigee: reference/endpoint-properties-reference (TargetEndpoint Transport Property Specification, connect.timeout.millis)
  Scenario: Two targets of one proxy keep their own connect timeouts
    Given a backend that never accepts connections
    And this proxy endpoint XML:
      """
      <ProxyEndpoint name="default">
        <HTTPProxyConnection><BasePath>/timeouts</BasePath></HTTPProxyConnection>
        <RouteRule name="stalled">
          <Condition>proxy.pathsuffix MatchesPath "/stalled"</Condition>
          <TargetEndpoint>stalled</TargetEndpoint>
        </RouteRule>
        <RouteRule name="default"><TargetEndpoint>default</TargetEndpoint></RouteRule>
      </ProxyEndpoint>
      """
    And this target endpoint XML:
      """
      <TargetEndpoint name="stalled">
        <HTTPTargetConnection>
          <URL>http://${stalled.backend}</URL>
          <Properties>
            <Property name="connect.timeout.millis">150</Property>
            <Property name="io.timeout.millis">1500</Property>
          </Properties>
        </HTTPTargetConnection>
      </TargetEndpoint>
      """
    And the inline bundle is deployed to "test"
    When I send GET /timeouts/stalled
    And I send GET /timeouts/fine
    Then the response statuses were "503, 200"

  # Apigee: reference/endpoint-properties-reference#cloud-timeouts
  Scenario: A proxy that takes longer than api.timeout gets 504 Gateway Timeout
    Given this proxy endpoint XML:
      """
      <ProxyEndpoint name="default">
        <HTTPProxyConnection>
          <BasePath>/timeouts</BasePath>
          <Properties>
            <Property name="api.timeout">100</Property>
          </Properties>
        </HTTPProxyConnection>
        <RouteRule name="default"><TargetEndpoint>default</TargetEndpoint></RouteRule>
      </ProxyEndpoint>
      """
    And the inline bundle is deployed to "test"
    And the backend takes 600 ms to respond
    When I send GET /timeouts/slow
    Then the response status is 504

  # Apigee: reference/endpoint-properties-reference#cloud-timeouts
  Scenario: A proxy that finishes within api.timeout is answered normally
    Given this proxy endpoint XML:
      """
      <ProxyEndpoint name="default">
        <HTTPProxyConnection>
          <BasePath>/timeouts</BasePath>
          <Properties>
            <Property name="api.timeout">5000</Property>
          </Properties>
        </HTTPProxyConnection>
        <RouteRule name="default"><TargetEndpoint>default</TargetEndpoint></RouteRule>
      </ProxyEndpoint>
      """
    And the inline bundle is deployed to "test"
    When I send GET /timeouts/ok
    Then the response status is 200

  @gateway-only
  Scenario: A timeout that is not a number is refused at deployment
    Given this target endpoint XML:
      """
      <TargetEndpoint name="default">
        <HTTPTargetConnection>
          <URL>http://backend.example.com</URL>
          <Properties>
            <Property name="connect.timeout.millis">soon</Property>
          </Properties>
        </HTTPTargetConnection>
      </TargetEndpoint>
      """
    When I deploy the inline bundle to "test"
    Then the deployment is refused
    And the deployment error mentions "connect.timeout.millis"
