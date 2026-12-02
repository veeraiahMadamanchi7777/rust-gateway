Feature: ignore.allow.header.for.405 passes a backend's 405 to the client
  The TargetEndpoint transport property `ignore.allow.header.for.405`
  (default true): with it, Apigee returns 405 instead of 502.

  Background:
    Given a proxy "verbs" with base path "/verbs" that runs "" on the request

  # Apigee: reference/endpoint-properties-reference (TargetEndpoint Transport Property Specification, ignore.allow.header.for.405)
  Scenario: By default the client gets the backend's 405
    Given the inline bundle is deployed to "test"
    And the backend responds with status 405
    When I send DELETE /verbs/thing
    Then the response status is 405

  # Apigee: reference/endpoint-properties-reference (TargetEndpoint Transport Property Specification, ignore.allow.header.for.405)
  Scenario: With the property false the client gets 502
    Given this target endpoint XML:
      """
      <TargetEndpoint name="default">
        <HTTPTargetConnection>
          <URL>http://backend.example.com</URL>
          <Properties>
            <Property name="ignore.allow.header.for.405">false</Property>
          </Properties>
        </HTTPTargetConnection>
      </TargetEndpoint>
      """
    And the inline bundle is deployed to "test"
    And the backend responds with status 405
    When I send DELETE /verbs/thing
    Then the response status is 502
