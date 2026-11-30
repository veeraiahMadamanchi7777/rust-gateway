Feature: success.codes decides which backend statuses are errors
  The TargetEndpoint transport property `success.codes`. A status that is
  not a success puts the proxy in the error flow, so the response flow's
  policies do not run.

  Background:
    Given this policy XML:
      """
      <AssignMessage name="AM-ResponseFlowRan">
        <Set><Headers><Header name="X-Response-Flow">ran</Header></Headers></Set>
        <AssignTo createNew="false" type="response"/>
      </AssignMessage>
      """
    And a proxy "codes" with base path "/codes" that runs "" on the request and "AM-ResponseFlowRan" on the response

  # Apigee: reference/endpoint-properties-reference (TargetEndpoint Transport Property Specification, success.codes)
  Scenario Outline: By default <status> is <outcome>
    Given the inline bundle is deployed to "test"
    And the backend responds with status <status>
    When I send GET /codes/thing
    Then the response status is <status>
    And the response header "X-Response-Flow" is <header>

    Examples:
      | status | outcome    | header  |
      | 200    | a success  | "ran"   |
      | 302    | a success  | "ran"   |
      | 404    | an error   | absent  |
      | 500    | an error   | absent  |

  # Apigee: reference/endpoint-properties-reference (TargetEndpoint Transport Property Specification, success.codes)
  Scenario: With success.codes "1xx,2xx,3xx,400" the status 400 is a success
    Given this target endpoint XML:
      """
      <TargetEndpoint name="default">
        <HTTPTargetConnection>
          <URL>http://backend.example.com</URL>
          <Properties>
            <Property name="success.codes">1xx,2xx,3xx,400</Property>
          </Properties>
        </HTTPTargetConnection>
      </TargetEndpoint>
      """
    And the inline bundle is deployed to "test"
    And the backend responds with status 400
    When I send GET /codes/thing
    Then the response header "X-Response-Flow" is "ran"

  # Apigee: reference/endpoint-properties-reference (TargetEndpoint Transport Property Specification, success.codes)
  Scenario: With success.codes "1xx,2xx,3xx,400" the status 200 is a success
    Given this target endpoint XML:
      """
      <TargetEndpoint name="default">
        <HTTPTargetConnection>
          <URL>http://backend.example.com</URL>
          <Properties>
            <Property name="success.codes">1xx,2xx,3xx,400</Property>
          </Properties>
        </HTTPTargetConnection>
      </TargetEndpoint>
      """
    And the inline bundle is deployed to "test"
    And the backend responds with status 200
    When I send GET /codes/thing
    Then the response header "X-Response-Flow" is "ran"

  # Apigee: reference/endpoint-properties-reference (TargetEndpoint Transport Property Specification, success.codes)
  Scenario: With success.codes "1xx,2xx,3xx,400" the status 404 is an error
    Given this target endpoint XML:
      """
      <TargetEndpoint name="default">
        <HTTPTargetConnection>
          <URL>http://backend.example.com</URL>
          <Properties>
            <Property name="success.codes">1xx,2xx,3xx,400</Property>
          </Properties>
        </HTTPTargetConnection>
      </TargetEndpoint>
      """
    And the inline bundle is deployed to "test"
    And the backend responds with status 404
    When I send GET /codes/thing
    Then the response header "X-Response-Flow" is absent

  # Apigee: reference/endpoint-properties-reference (TargetEndpoint Transport Property Specification, success.codes)
  Scenario: With success.codes "400" the status 400 is a success
    Given this target endpoint XML:
      """
      <TargetEndpoint name="default">
        <HTTPTargetConnection>
          <URL>http://backend.example.com</URL>
          <Properties>
            <Property name="success.codes">400</Property>
          </Properties>
        </HTTPTargetConnection>
      </TargetEndpoint>
      """
    And the inline bundle is deployed to "test"
    And the backend responds with status 400
    When I send GET /codes/thing
    Then the response header "X-Response-Flow" is "ran"

  # Apigee: reference/endpoint-properties-reference (TargetEndpoint Transport Property Specification, success.codes)
  Scenario: With success.codes "400" the status 200 is an error
    Given this target endpoint XML:
      """
      <TargetEndpoint name="default">
        <HTTPTargetConnection>
          <URL>http://backend.example.com</URL>
          <Properties>
            <Property name="success.codes">400</Property>
          </Properties>
        </HTTPTargetConnection>
      </TargetEndpoint>
      """
    And the inline bundle is deployed to "test"
    And the backend responds with status 200
    When I send GET /codes/thing
    Then the response header "X-Response-Flow" is absent

  # Apigee: reference/endpoint-properties-reference (TargetEndpoint Transport Property Specification, success.codes)
  Scenario: With success.codes "400" the status 301 is an error
    Given this target endpoint XML:
      """
      <TargetEndpoint name="default">
        <HTTPTargetConnection>
          <URL>http://backend.example.com</URL>
          <Properties>
            <Property name="success.codes">400</Property>
          </Properties>
        </HTTPTargetConnection>
      </TargetEndpoint>
      """
    And the inline bundle is deployed to "test"
    And the backend responds with status 301
    When I send GET /codes/thing
    Then the response header "X-Response-Flow" is absent

  # Apigee: reference/endpoint-properties-reference (TargetEndpoint Transport Property Specification, success.codes)
  Scenario: With success.codes "2XX, 1XX, 505" the status 200 is a success
    Given this target endpoint XML:
      """
      <TargetEndpoint name="default">
        <HTTPTargetConnection>
          <URL>http://backend.example.com</URL>
          <Properties>
            <Property name="success.codes">2XX, 1XX, 505</Property>
          </Properties>
        </HTTPTargetConnection>
      </TargetEndpoint>
      """
    And the inline bundle is deployed to "test"
    And the backend responds with status 200
    When I send GET /codes/thing
    Then the response header "X-Response-Flow" is "ran"

  # Apigee: reference/endpoint-properties-reference (TargetEndpoint Transport Property Specification, success.codes)
  Scenario: With success.codes "2XX, 1XX, 505" the status 505 is a success
    Given this target endpoint XML:
      """
      <TargetEndpoint name="default">
        <HTTPTargetConnection>
          <URL>http://backend.example.com</URL>
          <Properties>
            <Property name="success.codes">2XX, 1XX, 505</Property>
          </Properties>
        </HTTPTargetConnection>
      </TargetEndpoint>
      """
    And the inline bundle is deployed to "test"
    And the backend responds with status 505
    When I send GET /codes/thing
    Then the response header "X-Response-Flow" is "ran"

  # Apigee: reference/endpoint-properties-reference (TargetEndpoint Transport Property Specification, success.codes)
  Scenario: With success.codes "2XX, 1XX, 505" the status 302 is an error
    Given this target endpoint XML:
      """
      <TargetEndpoint name="default">
        <HTTPTargetConnection>
          <URL>http://backend.example.com</URL>
          <Properties>
            <Property name="success.codes">2XX, 1XX, 505</Property>
          </Properties>
        </HTTPTargetConnection>
      </TargetEndpoint>
      """
    And the inline bundle is deployed to "test"
    And the backend responds with status 302
    When I send GET /codes/thing
    Then the response header "X-Response-Flow" is absent

  @assumed
  # Assumed: the properties page does not name the fault; Apigee's runtime raises ErrorResponseCode and passes the backend's response on
  Scenario: A status outside success.codes raises ErrorResponseCode and the backend's response is returned
    Given this policy XML:
      """
      <AssignMessage name="AM-NameFault">
        <Set><Headers><Header name="X-Fault-Name">{fault.name}</Header></Headers></Set>
        <AssignTo createNew="false" type="response"/>
      </AssignMessage>
      """
    And this target endpoint XML:
      """
      <TargetEndpoint name="default">
        <FaultRules>
          <FaultRule name="any"><Step><Name>AM-NameFault</Name></Step></FaultRule>
        </FaultRules>
        <HTTPTargetConnection><URL>http://backend.example.com</URL></HTTPTargetConnection>
      </TargetEndpoint>
      """
    And the inline bundle is deployed to "test"
    And the backend responds with status 404 and the body:
      """
      no such thing
      """
    When I send GET /codes/thing
    Then the response status is 404
    And the response body is "no such thing"
    And the response header "X-Fault-Name" is "ErrorResponseCode"

  @gateway-only
  Scenario: A success.codes value that is not a status is refused at deployment
    Given this target endpoint XML:
      """
      <TargetEndpoint name="default">
        <HTTPTargetConnection>
          <URL>http://backend.example.com</URL>
          <Properties>
            <Property name="success.codes">fine</Property>
          </Properties>
        </HTTPTargetConnection>
      </TargetEndpoint>
      """
    When I deploy the inline bundle to "test"
    Then the deployment is refused
    And the deployment error mentions "success.codes"
