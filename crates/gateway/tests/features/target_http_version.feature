Feature: supports.http11 decides the HTTP version sent to the target
  The TargetEndpoint transport property `supports.http11` (default true):
  when true and the client sends HTTP/1.1, the target gets HTTP/1.1;
  otherwise it gets HTTP/1.0.

  Background:
    Given a proxy "versions" with base path "/versions" that runs "" on the request

  # Apigee: reference/endpoint-properties-reference (TargetEndpoint Transport Property Specification, supports.http11)
  Scenario: By default an HTTP/1.1 request reaches the target as HTTP/1.1
    Given the inline bundle is deployed to "test"
    When I send GET /versions/thing
    Then the backend received an HTTP/1.1 request

  # Apigee: reference/endpoint-properties-reference (TargetEndpoint Transport Property Specification, supports.http11)
  Scenario: With supports.http11 false the target gets HTTP/1.0
    Given this target endpoint XML:
      """
      <TargetEndpoint name="default">
        <HTTPTargetConnection>
          <URL>http://backend.example.com</URL>
          <Properties>
            <Property name="supports.http11">false</Property>
          </Properties>
        </HTTPTargetConnection>
      </TargetEndpoint>
      """
    And the inline bundle is deployed to "test"
    When I send GET /versions/thing
    Then the response status is 200
    And the backend received an HTTP/1.0 request
