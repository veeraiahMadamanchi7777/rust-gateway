Feature: Headers the gateway adds, keeps or removes on the way to the target
  `X-Forwarded-For` on the proxy endpoint, `X-Apigee-*` request headers,
  `use.proxy.host.header.with.target.uri` on the target endpoint, and
  the size limits on the request line and headers.

  Background:
    Given a proxy "hdr" with base path "/hdr" that runs "" on the request

  # Apigee: reference/endpoint-properties-reference (ProxyEndpoint Transport Property Specification, X-Forwarded-For)
  Scenario: By default no X-Forwarded-For header is added
    Given the inline bundle is deployed to "test"
    When I send GET /hdr/x
    Then the backend received a request without the header "X-Forwarded-For"

  @assumed
  # Assumed: the page says the virtual host's IP is added; the gateway adds the client's IP, as X-Forwarded-For carries the client address
  Scenario: With X-Forwarded-For true the client's address is added
    Given this proxy endpoint XML:
      """
      <ProxyEndpoint name="default">
        <HTTPProxyConnection>
          <BasePath>/hdr</BasePath>
          <Properties>
            <Property name="X-Forwarded-For">true</Property>
          </Properties>
        </HTTPProxyConnection>
        <RouteRule name="default"><TargetEndpoint>default</TargetEndpoint></RouteRule>
      </ProxyEndpoint>
      """
    And the inline bundle is deployed to "test"
    When I send GET /hdr/x
    Then the backend received a request with header "X-Forwarded-For" equal to "127.0.0.1"

  @assumed
  # Assumed: an address already sent by the client is kept, and the client's is appended
  Scenario: With X-Forwarded-For true the client's address is appended to one already sent
    Given this proxy endpoint XML:
      """
      <ProxyEndpoint name="default">
        <HTTPProxyConnection>
          <BasePath>/hdr</BasePath>
          <Properties>
            <Property name="X-Forwarded-For">true</Property>
          </Properties>
        </HTTPProxyConnection>
        <RouteRule name="default"><TargetEndpoint>default</TargetEndpoint></RouteRule>
      </ProxyEndpoint>
      """
    And the inline bundle is deployed to "test"
    And the request header "X-Forwarded-For" is "203.0.113.7"
    When I send GET /hdr/x
    Then the backend received a request with header "X-Forwarded-For" equal to "203.0.113.7, 127.0.0.1"

  # Apigee: reference/endpoint-properties-reference (Request headers)
  Scenario: X-Apigee-* headers sent by a client are removed
    Given the inline bundle is deployed to "test"
    And the request header "X-Apigee-Debug" is "1"
    And the request header "X-Other" is "kept"
    When I send GET /hdr/x
    Then the backend received a request without the header "X-Apigee-Debug"
    And the backend received a request with header "X-Other" equal to "kept"

  # Apigee: reference/endpoint-properties-reference (TargetEndpoint Transport Property Specification, use.proxy.host.header.with.target.uri)
  Scenario: By default the Host header names the target host and port
    Given the backend responds with status 200
    And this target endpoint XML:
      """
      <TargetEndpoint name="default">
        <HTTPTargetConnection><URL>http://127.0.0.1:${backend.port}/v1</URL></HTTPTargetConnection>
      </TargetEndpoint>
      """
    And the inline bundle is deployed to "test"
    When I send GET /hdr/x
    Then the backend received a request with header "Host" equal to "127.0.0.1:${backend.port}"

  # Apigee: reference/endpoint-properties-reference (TargetEndpoint Transport Property Specification, use.proxy.host.header.with.target.uri)
  Scenario: With use.proxy.host.header.with.target.uri false the client's Host header is sent
    Given the backend responds with status 200
    And this target endpoint XML:
      """
      <TargetEndpoint name="default">
        <HTTPTargetConnection>
          <URL>http://127.0.0.1:${backend.port}/v1</URL>
          <Properties>
            <Property name="use.proxy.host.header.with.target.uri">false</Property>
          </Properties>
        </HTTPTargetConnection>
      </TargetEndpoint>
      """
    And the inline bundle is deployed to "test"
    And the request header "Host" is "localhost"
    When I send GET /hdr/x
    Then the backend received a request with header "Host" equal to "localhost"

  # Apigee: reference/limits (System: API proxy request URL size, 10 KB)
  Scenario: A request URL over 10 KB is refused
    Given the inline bundle is deployed to "test"
    When I send GET /hdr/x with a query string of 11 KB
    Then the response status is 414
    And the backend received 0 requests

  @assumed
  # Assumed: the limits page gives the size but not the fault; Apigee's runtime names it protocol.http.TooBigLine
  Scenario: The URL size fault is protocol.http.TooBigLine
    Given the inline bundle is deployed to "test"
    When I send GET /hdr/x with a query string of 11 KB
    Then the fault code is "protocol.http.TooBigLine"

  # Apigee: reference/limits (System: API proxy request URL size, 10 KB)
  Scenario: A request URL under 10 KB is accepted
    Given the inline bundle is deployed to "test"
    When I send GET /hdr/x with a query string of 9 KB
    Then the response status is 200

  # Apigee: reference/limits (System: Request header size, 60 KB)
  Scenario: Request headers over 60 KB are refused
    Given the inline bundle is deployed to "test"
    When I send GET /hdr/x with headers of 61 KB
    Then the response status is 431
    And the fault code is "protocol.http.TooBigHeaders"
    And the backend received 0 requests

  # Apigee: reference/limits (System: Request header size, 60 KB)
  Scenario: Request headers under 60 KB are accepted
    Given the inline bundle is deployed to "test"
    When I send GET /hdr/x with headers of 50 KB
    Then the response status is 200

  # Apigee: reference/limits (System: Response header size, 60 KB)
  Scenario: Response headers over 60 KB from the target are refused
    Given the inline bundle is deployed to "test"
    And the backend responds with headers of 61 KB
    When I send GET /hdr/x
    Then the response status is 502
    And the fault code is "protocol.http.TooBigHeaders"
