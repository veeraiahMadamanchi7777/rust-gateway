Feature: Request and response payloads: forwarding, size limits and streaming
  Bodies are buffered up to `request.payload.parse.limit` (proxy endpoint)
  and `response.payload.parse.limit` (target endpoint), 10M by default,
  and passed through unbuffered where `request.streaming.enabled` or
  `response.streaming.enabled` is true.

  Background:
    Given a proxy "weather" with base path "/v1/weather" that runs "" on the request

  # Apigee: develop/enabling-streaming
  Scenario: A posted body is buffered, readable by policies and forwarded to the backend
    Given this policy XML:
      """
      <ExtractVariables name="EV-City">
        <Source>request</Source>
        <JSONPayload><Variable name="city"><JSONPath>$.city</JSONPath></Variable></JSONPayload>
      </ExtractVariables>
      """
    And this policy XML:
      """
      <AssignMessage name="AM-City">
        <Set><Headers><Header name="X-City">{city}</Header></Headers></Set>
        <AssignTo createNew="false" type="request"/>
      </AssignMessage>
      """
    And a proxy "weather" with base path "/v1/weather" that runs "EV-City, AM-City" on the request
    And the inline bundle is deployed to "test"
    And the request header "Content-Type" is "application/json"
    When I send POST /v1/weather/reports with body:
      """
      {"city": "Lisbon", "temperature": 21}
      """
    Then the response status is 200
    And the backend received a POST request
    And the backend received a request with header "X-City" equal to "Lisbon"
    And the backend received a request with header "Content-Type" equal to "application/json"
    And the backend received a request with the body:
      """
      {"city": "Lisbon", "temperature": 21}
      """

  # Apigee: develop/enabling-streaming
  Scenario: A PUT body is forwarded to the backend
    Given the inline bundle is deployed to "test"
    When I send PUT /v1/weather/reports/7 with a body of 1 MB
    Then the response status is 200
    And the backend received a PUT request
    And the backend received a request with a body of 1 MB

  # Apigee: develop/enabling-streaming
  Scenario: A PATCH body is forwarded to the backend
    Given the inline bundle is deployed to "test"
    When I send PATCH /v1/weather/reports/7 with a body of 1 MB
    Then the response status is 200
    And the backend received a PATCH request
    And the backend received a request with a body of 1 MB

  # Apigee: develop/enabling-streaming
  Scenario: A DELETE body is forwarded to the backend
    Given the inline bundle is deployed to "test"
    When I send DELETE /v1/weather/reports/7 with a body of 1 MB
    Then the response status is 200
    And the backend received a DELETE request
    And the backend received a request with a body of 1 MB

  # Apigee: develop/enabling-streaming
  Scenario: The backend's response body is returned to the client
    Given the inline bundle is deployed to "test"
    And the backend responds with a body of 2 MB
    When I send GET /v1/weather/reports
    Then the response status is 200
    And the response body has 2 MB

  # Apigee: reference/endpoint-properties-reference (ProxyEndpoint Transport Property Specification, request.payload.parse.limit)
  Scenario: A request body within the default limit of 10M is accepted
    Given the inline bundle is deployed to "test"
    When I send POST /v1/weather/reports with a body of 9 MB
    Then the response status is 200
    And the backend received a request with a body of 9 MB

  # Apigee: reference/endpoint-properties-reference (ProxyEndpoint Transport Property Specification, request.payload.parse.limit)
  # Apigee: develop/enabling-streaming
  Scenario: A request body over the default limit of 10M gets protocol.http.TooBigBody
    Given the inline bundle is deployed to "test"
    When I send POST /v1/weather/reports with a body of 11 MB
    Then the fault code is "protocol.http.TooBigBody"
    And the fault string is "Body buffer overflow"
    And the backend received 0 requests

  @assumed
  # Assumed: the pages give the fault code and string of TooBigBody but not its status; Apigee's runtime answers 413 for a request
  Scenario: A request body over the limit is answered with 413
    Given the inline bundle is deployed to "test"
    When I send POST /v1/weather/reports with a body of 11 MB
    Then the response status is 413

  # Apigee: reference/endpoint-properties-reference (ProxyEndpoint Transport Property Specification, request.payload.parse.limit)
  Scenario: request.payload.parse.limit raises the request limit
    Given this proxy endpoint XML:
      """
      <ProxyEndpoint name="default">
        <HTTPProxyConnection>
          <BasePath>/v1/weather</BasePath>
          <Properties>
            <Property name="request.payload.parse.limit">15M</Property>
          </Properties>
        </HTTPProxyConnection>
        <RouteRule name="default"><TargetEndpoint>default</TargetEndpoint></RouteRule>
      </ProxyEndpoint>
      """
    And the inline bundle is deployed to "test"
    When I send POST /v1/weather/reports with a body of 11 MB
    Then the response status is 200
    And the backend received a request with a body of 11 MB

  # Apigee: reference/endpoint-properties-reference (ProxyEndpoint Transport Property Specification, request.payload.parse.limit)
  Scenario: A request body over a raised request.payload.parse.limit gets TooBigBody
    Given this proxy endpoint XML:
      """
      <ProxyEndpoint name="default">
        <HTTPProxyConnection>
          <BasePath>/v1/weather</BasePath>
          <Properties>
            <Property name="request.payload.parse.limit">15M</Property>
          </Properties>
        </HTTPProxyConnection>
        <RouteRule name="default"><TargetEndpoint>default</TargetEndpoint></RouteRule>
      </ProxyEndpoint>
      """
    And the inline bundle is deployed to "test"
    When I send POST /v1/weather/reports with a body of 16 MB
    Then the fault code is "protocol.http.TooBigBody"

  @assumed
  # Assumed: the page gives 10M and 30M as the smallest and largest configurable limits, not what a value outside them does; the gateway refuses the bundle
  Scenario: A request.payload.parse.limit of 5M is refused at deployment
    Given this proxy endpoint XML:
      """
      <ProxyEndpoint name="default">
        <HTTPProxyConnection>
          <BasePath>/v1/weather</BasePath>
          <Properties>
            <Property name="request.payload.parse.limit">5M</Property>
          </Properties>
        </HTTPProxyConnection>
        <RouteRule name="default"><TargetEndpoint>default</TargetEndpoint></RouteRule>
      </ProxyEndpoint>
      """
    When I deploy the inline bundle to "test"
    Then the deployment is refused
    And the deployment error mentions "request.payload.parse.limit must be between 10M and 30M"

  @assumed
  # Assumed: the page gives 10M and 30M as the smallest and largest configurable limits, not what a value outside them does; the gateway refuses the bundle
  Scenario: A request.payload.parse.limit of 31M is refused at deployment
    Given this proxy endpoint XML:
      """
      <ProxyEndpoint name="default">
        <HTTPProxyConnection>
          <BasePath>/v1/weather</BasePath>
          <Properties>
            <Property name="request.payload.parse.limit">31M</Property>
          </Properties>
        </HTTPProxyConnection>
        <RouteRule name="default"><TargetEndpoint>default</TargetEndpoint></RouteRule>
      </ProxyEndpoint>
      """
    When I deploy the inline bundle to "test"
    Then the deployment is refused
    And the deployment error mentions "request.payload.parse.limit must be between 10M and 30M"

  # Apigee: reference/endpoint-properties-reference (TargetEndpoint Transport Property Specification, response.payload.parse.limit)
  Scenario: A response body within the default limit of 10M is returned
    Given the inline bundle is deployed to "test"
    And the backend responds with a body of 9 MB
    When I send GET /v1/weather/reports
    Then the response status is 200
    And the response body has 9 MB

  # Apigee: reference/endpoint-properties-reference (TargetEndpoint Transport Property Specification, response.payload.parse.limit)
  # Apigee: develop/enabling-streaming
  Scenario: A response body over the default limit of 10M gets protocol.http.TooBigBody
    Given the inline bundle is deployed to "test"
    And the backend responds with a body of 11 MB
    When I send GET /v1/weather/reports
    Then the fault code is "protocol.http.TooBigBody"
    And the fault string is "Body buffer overflow"

  @assumed
  # Assumed: the pages give the fault code and string of TooBigBody but not its status; Apigee's runtime answers 502 for a response
  Scenario: A response body over the limit is answered with 502
    Given the inline bundle is deployed to "test"
    And the backend responds with a body of 11 MB
    When I send GET /v1/weather/reports
    Then the response status is 502

  # Apigee: reference/endpoint-properties-reference (TargetEndpoint Transport Property Specification, response.payload.parse.limit)
  Scenario: response.payload.parse.limit raises the response limit
    Given this target endpoint XML:
      """
      <TargetEndpoint name="default">
        <HTTPTargetConnection>
          <URL>http://mocktarget.apigee.net</URL>
          <Properties>
            <Property name="response.payload.parse.limit">15M</Property>
          </Properties>
        </HTTPTargetConnection>
      </TargetEndpoint>
      """
    And the inline bundle is deployed to "test"
    And the backend responds with a body of 11 MB
    When I send GET /v1/weather/reports
    Then the response status is 200
    And the response body has 11 MB

  @assumed
  # Assumed: the page gives 10M and 30M as the smallest and largest configurable limits, not what a value outside them does; the gateway refuses the bundle
  Scenario: A response.payload.parse.limit of 40M is refused at deployment
    Given this target endpoint XML:
      """
      <TargetEndpoint name="default">
        <HTTPTargetConnection>
          <URL>http://mocktarget.apigee.net</URL>
          <Properties>
            <Property name="response.payload.parse.limit">40M</Property>
          </Properties>
        </HTTPTargetConnection>
      </TargetEndpoint>
      """
    When I deploy the inline bundle to "test"
    Then the deployment is refused
    And the deployment error mentions "response.payload.parse.limit must be between 10M and 30M"

  # Apigee: develop/enabling-streaming
  # Apigee: reference/limits (System)
  Scenario: With request streaming on both endpoints a body over 10 MB reaches the backend
    Given this proxy endpoint XML:
      """
      <ProxyEndpoint name="default">
        <HTTPProxyConnection>
          <BasePath>/v1/weather</BasePath>
          <Properties>
            <Property name="allow.http10">true</Property>
            <Property name="response.streaming.enabled">true</Property>
            <Property name="request.streaming.enabled">true</Property>
          </Properties>
        </HTTPProxyConnection>
        <RouteRule name="default"><TargetEndpoint>default</TargetEndpoint></RouteRule>
      </ProxyEndpoint>
      """
    And this target endpoint XML:
      """
      <TargetEndpoint name="default">
        <HTTPTargetConnection>
          <URL>http://mocktarget.apigee.net</URL>
          <Properties>
            <Property name="response.streaming.enabled">true</Property>
            <Property name="request.streaming.enabled">true</Property>
            <Property name="supports.http10">true</Property>
            <Property name="request.retain.headers">User-Agent,Referer,Accept-Language</Property>
            <Property name="retain.queryparams">apikey</Property>
          </Properties>
        </HTTPTargetConnection>
      </TargetEndpoint>
      """
    And the inline bundle is deployed to "test"
    When I send POST /v1/weather/reports with a body of 11 MB
    Then the response status is 200
    And the backend received a request with a body of 11 MB

  # Apigee: develop/enabling-streaming
  # Apigee: reference/limits (System)
  Scenario: With response streaming on both endpoints a body over 10 MB reaches the client
    Given this proxy endpoint XML:
      """
      <ProxyEndpoint name="default">
        <HTTPProxyConnection>
          <BasePath>/v1/weather</BasePath>
          <Properties>
            <Property name="allow.http10">true</Property>
            <Property name="response.streaming.enabled">true</Property>
            <Property name="request.streaming.enabled">true</Property>
          </Properties>
        </HTTPProxyConnection>
        <RouteRule name="default"><TargetEndpoint>default</TargetEndpoint></RouteRule>
      </ProxyEndpoint>
      """
    And this target endpoint XML:
      """
      <TargetEndpoint name="default">
        <HTTPTargetConnection>
          <URL>http://mocktarget.apigee.net</URL>
          <Properties>
            <Property name="response.streaming.enabled">true</Property>
            <Property name="request.streaming.enabled">true</Property>
            <Property name="supports.http10">true</Property>
            <Property name="request.retain.headers">User-Agent,Referer,Accept-Language</Property>
            <Property name="retain.queryparams">apikey</Property>
          </Properties>
        </HTTPTargetConnection>
      </TargetEndpoint>
      """
    And the inline bundle is deployed to "test"
    And the backend responds with a body of 11 MB
    When I send GET /v1/weather/reports
    Then the response status is 200
    And the response body has 11 MB

  # Apigee: reference/endpoint-properties-reference (TargetEndpoint Transport Property Specification, request.streaming.enabled)
  Scenario: Streaming is off by default on the target: a streamed request is buffered there, up to the limit
    Given this proxy endpoint XML:
      """
      <ProxyEndpoint name="default">
        <HTTPProxyConnection>
          <BasePath>/v1/weather</BasePath>
          <Properties>
            <Property name="request.streaming.enabled">true</Property>
          </Properties>
        </HTTPProxyConnection>
        <RouteRule name="default"><TargetEndpoint>default</TargetEndpoint></RouteRule>
      </ProxyEndpoint>
      """
    And the inline bundle is deployed to "test"
    When I send POST /v1/weather/reports with a body of 11 MB
    Then the fault code is "protocol.http.TooBigBody"
    And the backend received 0 requests

  # Apigee: reference/endpoint-properties-reference (ProxyEndpoint Transport Property Specification, response.streaming.enabled)
  Scenario: Streaming is off by default on the proxy endpoint: a streamed response is buffered there, up to the limit
    Given this target endpoint XML:
      """
      <TargetEndpoint name="default">
        <HTTPTargetConnection>
          <URL>http://mocktarget.apigee.net</URL>
          <Properties>
            <Property name="response.streaming.enabled">true</Property>
          </Properties>
        </HTTPTargetConnection>
      </TargetEndpoint>
      """
    And the inline bundle is deployed to "test"
    And the backend responds with a body of 11 MB
    When I send GET /v1/weather/reports
    Then the fault code is "protocol.http.TooBigBody"

  # Apigee: reference/endpoint-properties-reference (ProxyEndpoint Transport Property Specification, request.streaming.enabled)
  Scenario: With request streaming a policy in the proxy request flow does not get the payload, and the backend still does
    Given this policy XML:
      """
      <AssignMessage name="AM-Length">
        <Set><Headers><Header name="X-Seen-Body">[{request.content}]</Header></Headers></Set>
        <AssignTo createNew="false" type="request"/>
      </AssignMessage>
      """
    And this proxy endpoint XML:
      """
      <ProxyEndpoint name="default">
        <PreFlow name="PreFlow"><Request><Step><Name>AM-Length</Name></Step></Request></PreFlow>
        <HTTPProxyConnection>
          <BasePath>/v1/weather</BasePath>
          <Properties>
            <Property name="request.streaming.enabled">true</Property>
          </Properties>
        </HTTPProxyConnection>
        <RouteRule name="default"><TargetEndpoint>default</TargetEndpoint></RouteRule>
      </ProxyEndpoint>
      """
    And this target endpoint XML:
      """
      <TargetEndpoint name="default">
        <HTTPTargetConnection>
          <URL>http://mocktarget.apigee.net</URL>
          <Properties>
            <Property name="request.streaming.enabled">true</Property>
          </Properties>
        </HTTPTargetConnection>
      </TargetEndpoint>
      """
    And the inline bundle is deployed to "test"
    When I send POST /v1/weather/reports with body:
      """
      sunny
      """
    Then the response status is 200
    And the backend received a request with header "X-Seen-Body" equal to "[]"
    And the backend received a request with the body:
      """
      sunny
      """

  @assumed
  # Assumed: the streaming page does not cover errors; a status outside success.codes is returned as without streaming
  Scenario: With response streaming the fault of a failed backend is still returned
    Given this proxy endpoint XML:
      """
      <ProxyEndpoint name="default">
        <HTTPProxyConnection>
          <BasePath>/v1/weather</BasePath>
          <Properties>
            <Property name="allow.http10">true</Property>
            <Property name="response.streaming.enabled">true</Property>
            <Property name="request.streaming.enabled">true</Property>
          </Properties>
        </HTTPProxyConnection>
        <RouteRule name="default"><TargetEndpoint>default</TargetEndpoint></RouteRule>
      </ProxyEndpoint>
      """
    And this target endpoint XML:
      """
      <TargetEndpoint name="default">
        <HTTPTargetConnection>
          <URL>http://mocktarget.apigee.net</URL>
          <Properties>
            <Property name="response.streaming.enabled">true</Property>
            <Property name="request.streaming.enabled">true</Property>
            <Property name="supports.http10">true</Property>
            <Property name="request.retain.headers">User-Agent,Referer,Accept-Language</Property>
            <Property name="retain.queryparams">apikey</Property>
          </Properties>
        </HTTPTargetConnection>
      </TargetEndpoint>
      """
    And the inline bundle is deployed to "test"
    And the backend responds with status 500 and the body:
      """
      broken
      """
    When I send GET /v1/weather/reports
    Then the response status is 500
    And the response body is "broken"

  # Apigee: reference/endpoint-properties-reference (TargetEndpoint Transport Property Specification, request.streaming.enabled)
  Scenario: With request streaming a policy in the target request flow does not get the payload
    Given this policy XML:
      """
      <AssignMessage name="AM-Seen">
        <Set><Headers><Header name="X-Seen-Body">[{request.content}]</Header></Headers></Set>
        <AssignTo createNew="false" type="request"/>
      </AssignMessage>
      """
    And this proxy endpoint XML:
      """
      <ProxyEndpoint name="default">
        <HTTPProxyConnection>
          <BasePath>/v1/weather</BasePath>
          <Properties>
            <Property name="request.streaming.enabled">true</Property>
          </Properties>
        </HTTPProxyConnection>
        <RouteRule name="default"><TargetEndpoint>default</TargetEndpoint></RouteRule>
      </ProxyEndpoint>
      """
    And this target endpoint XML:
      """
      <TargetEndpoint name="default">
        <PreFlow name="PreFlow"><Request><Step><Name>AM-Seen</Name></Step></Request></PreFlow>
        <HTTPTargetConnection>
          <URL>http://mocktarget.apigee.net</URL>
          <Properties>
            <Property name="request.streaming.enabled">true</Property>
          </Properties>
        </HTTPTargetConnection>
      </TargetEndpoint>
      """
    And the inline bundle is deployed to "test"
    When I send POST /v1/weather/reports with body:
      """
      sunny
      """
    Then the backend received a request with header "X-Seen-Body" equal to "[]"
    And the backend received a request with the body:
      """
      sunny
      """

  # Apigee: reference/endpoint-properties-reference (TargetEndpoint Transport Property Specification, response.streaming.enabled)
  Scenario: With response streaming a policy in the target response flow does not get the payload
    Given this policy XML:
      """
      <AssignMessage name="AM-Seen">
        <Set><Headers><Header name="X-Seen-Body">[{response.content}]</Header></Headers></Set>
        <AssignTo createNew="false" type="response"/>
      </AssignMessage>
      """
    And this proxy endpoint XML:
      """
      <ProxyEndpoint name="default">
        <HTTPProxyConnection>
          <BasePath>/v1/weather</BasePath>
          <Properties>
            <Property name="response.streaming.enabled">true</Property>
          </Properties>
        </HTTPProxyConnection>
        <RouteRule name="default"><TargetEndpoint>default</TargetEndpoint></RouteRule>
      </ProxyEndpoint>
      """
    And this target endpoint XML:
      """
      <TargetEndpoint name="default">
        <PreFlow name="PreFlow"><Response><Step><Name>AM-Seen</Name></Step></Response></PreFlow>
        <HTTPTargetConnection>
          <URL>http://mocktarget.apigee.net</URL>
          <Properties>
            <Property name="response.streaming.enabled">true</Property>
          </Properties>
        </HTTPTargetConnection>
      </TargetEndpoint>
      """
    And the inline bundle is deployed to "test"
    And the backend responds with the body:
      """
      cloudy
      """
    When I send GET /v1/weather/reports
    Then the response header "X-Seen-Body" is "[]"
    And the response body is "cloudy"

  # Apigee: reference/endpoint-properties-reference (ProxyEndpoint Transport Property Specification, response.streaming.enabled)
  Scenario: With response streaming a policy in the proxy response flow does not get the payload
    Given this policy XML:
      """
      <AssignMessage name="AM-Seen">
        <Set><Headers><Header name="X-Seen-Body">[{response.content}]</Header></Headers></Set>
        <AssignTo createNew="false" type="response"/>
      </AssignMessage>
      """
    And this proxy endpoint XML:
      """
      <ProxyEndpoint name="default">
        <PreFlow name="PreFlow"><Response><Step><Name>AM-Seen</Name></Step></Response></PreFlow>
        <HTTPProxyConnection>
          <BasePath>/v1/weather</BasePath>
          <Properties>
            <Property name="response.streaming.enabled">true</Property>
          </Properties>
        </HTTPProxyConnection>
        <RouteRule name="default"><TargetEndpoint>default</TargetEndpoint></RouteRule>
      </ProxyEndpoint>
      """
    And this target endpoint XML:
      """
      <TargetEndpoint name="default">
        <HTTPTargetConnection>
          <URL>http://mocktarget.apigee.net</URL>
          <Properties>
            <Property name="response.streaming.enabled">true</Property>
          </Properties>
        </HTTPTargetConnection>
      </TargetEndpoint>
      """
    And the inline bundle is deployed to "test"
    And the backend responds with the body:
      """
      cloudy
      """
    When I send GET /v1/weather/reports
    Then the response header "X-Seen-Body" is "[]"
    And the response body is "cloudy"

  # Apigee: reference/endpoint-properties-reference (ProxyEndpoint Transport Property Specification, response.streaming.enabled)
  Scenario: With response streaming on the target only, the proxy response flow still gets the payload
    Given this policy XML:
      """
      <AssignMessage name="AM-Seen">
        <Set><Headers><Header name="X-Seen-Body">[{response.content}]</Header></Headers></Set>
        <AssignTo createNew="false" type="response"/>
      </AssignMessage>
      """
    And this proxy endpoint XML:
      """
      <ProxyEndpoint name="default">
        <PreFlow name="PreFlow"><Response><Step><Name>AM-Seen</Name></Step></Response></PreFlow>
        <HTTPProxyConnection><BasePath>/v1/weather</BasePath></HTTPProxyConnection>
        <RouteRule name="default"><TargetEndpoint>default</TargetEndpoint></RouteRule>
      </ProxyEndpoint>
      """
    And this target endpoint XML:
      """
      <TargetEndpoint name="default">
        <HTTPTargetConnection>
          <URL>http://mocktarget.apigee.net</URL>
          <Properties>
            <Property name="response.streaming.enabled">true</Property>
          </Properties>
        </HTTPTargetConnection>
      </TargetEndpoint>
      """
    And the inline bundle is deployed to "test"
    And the backend responds with the body:
      """
      cloudy
      """
    When I send GET /v1/weather/reports
    Then the response header "X-Seen-Body" is "[cloudy]"

