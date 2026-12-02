Feature: Which headers and query parameters a target keeps
  The TargetEndpoint transport properties `request.retain.headers`,
  `request.retain.headers.enabled`, `response.retain.headers`,
  `response.retain.headers.enabled`, `retain.queryparams` and
  `retain.queryparams.enabled`.

  Background:
    Given a proxy "retain" with base path "/retain" that runs "" on the request
    And the request header "Referer" is "https://shop.example.com"
    And the request header "X-Debug" is "1"

  # Apigee: reference/endpoint-properties-reference (TargetEndpoint Transport Property Specification, request.retain.headers.enabled)
  Scenario: By default every request header and query parameter is passed on
    Given the inline bundle is deployed to "test"
    When I send GET /retain/x?apikey=k1&environment=test
    Then the backend received a request with header "Referer" equal to "https://shop.example.com"
    And the backend received a request with header "X-Debug" equal to "1"
    And the backend received a request with query parameter "apikey" equal to "k1"
    And the backend received a request with query parameter "environment" equal to "test"

  # Apigee: reference/endpoint-properties-reference (TargetEndpoint Transport Property Specification, request.retain.headers)
  Scenario: With request.retain.headers.enabled false only the listed request headers are passed on
    Given this target endpoint XML:
      """
      <TargetEndpoint name="default">
        <HTTPTargetConnection>
          <URL>http://mocktarget.apigee.net</URL>
          <Properties>
            <Property name="request.retain.headers.enabled">false</Property>
            <Property name="request.retain.headers">User-Agent,Referer,Accept-Language</Property>
          </Properties>
        </HTTPTargetConnection>
      </TargetEndpoint>
      """
    And the inline bundle is deployed to "test"
    When I send GET /retain/x
    Then the backend received a request with header "Referer" equal to "https://shop.example.com"
    And the backend received a request without the header "X-Debug"

  # Apigee: reference/endpoint-properties-reference (TargetEndpoint Transport Property Specification, request.retain.headers.enabled)
  Scenario: With request.retain.headers.enabled false and no list no request header is passed on
    Given this target endpoint XML:
      """
      <TargetEndpoint name="default">
        <HTTPTargetConnection>
          <URL>http://mocktarget.apigee.net</URL>
          <Properties>
            <Property name="request.retain.headers.enabled">false</Property>
          </Properties>
        </HTTPTargetConnection>
      </TargetEndpoint>
      """
    And the inline bundle is deployed to "test"
    When I send GET /retain/x
    Then the backend received a request without the header "Referer"
    And the backend received a request without the header "X-Debug"

  # Apigee: reference/endpoint-properties-reference (TargetEndpoint Transport Property Specification, retain.queryparams)
  Scenario: With retain.queryparams.enabled false only the listed query parameters are passed on
    Given this target endpoint XML:
      """
      <TargetEndpoint name="default">
        <HTTPTargetConnection>
          <URL>http://mocktarget.apigee.net</URL>
          <Properties>
            <Property name="retain.queryparams.enabled">false</Property>
            <Property name="retain.queryparams">apikey</Property>
          </Properties>
        </HTTPTargetConnection>
      </TargetEndpoint>
      """
    And the inline bundle is deployed to "test"
    When I send GET /retain/x?apikey=k1&environment=test
    Then the backend received a request with query parameter "apikey" equal to "k1"
    And the backend received a request without the query parameter "environment"

  # Apigee: reference/endpoint-properties-reference (TargetEndpoint Transport Property Specification, response.retain.headers)
  Scenario: With response.retain.headers.enabled false only the listed response headers reach the client
    Given this target endpoint XML:
      """
      <TargetEndpoint name="default">
        <HTTPTargetConnection>
          <URL>http://mocktarget.apigee.net</URL>
          <Properties>
            <Property name="response.retain.headers.enabled">false</Property>
            <Property name="response.retain.headers">Expires,Set-Cookie</Property>
          </Properties>
        </HTTPTargetConnection>
      </TargetEndpoint>
      """
    And the inline bundle is deployed to "test"
    And the backend responds with the headers:
      | name      | value                         |
      | Expires   | Wed, 21 Oct 2037 07:28:00 GMT |
      | X-Backend | internal-7                    |
    When I send GET /retain/x
    Then the response header "Expires" is "Wed, 21 Oct 2037 07:28:00 GMT"
    And the response header "X-Backend" is absent

  # Apigee: reference/endpoint-properties-reference (TargetEndpoint Transport Property Specification, response.retain.headers.enabled)
  Scenario: By default every response header of the target reaches the client
    Given the inline bundle is deployed to "test"
    And the backend responds with the header "X-Backend" set to "internal-7"
    When I send GET /retain/x
    Then the response header "X-Backend" is "internal-7"
