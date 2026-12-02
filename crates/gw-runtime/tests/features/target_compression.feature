Feature: compression.algorithm decides how the request reaches the target
  The TargetEndpoint transport property `compression.algorithm`: gzip,
  deflate or none always sends the message that way; without it the
  compression the message came with is kept.

  Background:
    Given a proxy "zip" with base path "/zip" that runs "" on the request

  # Apigee: reference/endpoint-properties-reference (TargetEndpoint Transport Property Specification, compression.algorithm)
  Scenario: With gzip the backend receives Content-Encoding gzip
    Given this target endpoint XML:
      """
      <TargetEndpoint name="default">
        <HTTPTargetConnection>
          <URL>http://backend.example.com</URL>
          <Properties>
            <Property name="compression.algorithm">gzip</Property>
          </Properties>
        </HTTPTargetConnection>
      </TargetEndpoint>
      """
    And the inline bundle is deployed to "test"
    When I send POST /zip/thing with body:
      """
      hello, compressed world
      """
    Then the backend received a request with header "Content-Encoding" equal to "gzip"

  # Apigee: reference/endpoint-properties-reference (TargetEndpoint Transport Property Specification, compression.algorithm)
  Scenario: With deflate the backend receives Content-Encoding deflate
    Given this target endpoint XML:
      """
      <TargetEndpoint name="default">
        <HTTPTargetConnection>
          <URL>http://backend.example.com</URL>
          <Properties>
            <Property name="compression.algorithm">deflate</Property>
          </Properties>
        </HTTPTargetConnection>
      </TargetEndpoint>
      """
    And the inline bundle is deployed to "test"
    When I send POST /zip/thing with body:
      """
      hello, compressed world
      """
    Then the backend received a request with header "Content-Encoding" equal to "deflate"

  # Apigee: reference/endpoint-properties-reference (TargetEndpoint Transport Property Specification, compression.algorithm)
  Scenario: With none the backend receives the body uncompressed
    Given this target endpoint XML:
      """
      <TargetEndpoint name="default">
        <HTTPTargetConnection>
          <URL>http://backend.example.com</URL>
          <Properties>
            <Property name="compression.algorithm">none</Property>
          </Properties>
        </HTTPTargetConnection>
      </TargetEndpoint>
      """
    And the inline bundle is deployed to "test"
    When I send POST /zip/thing with body:
      """
      plain
      """
    Then the backend received a request without the header "Content-Encoding"
    And the backend received a request with the body:
      """
      plain
      """
