Feature: The address of the target that answered
  `target.ip` holds the IP address of the target service that returned the
  response, and the analytics record carries it.

  # Apigee: reference/variables-reference (target.ip: "The IP address of the target
  # service returning the response to the API proxy"; Target response)
  Scenario: target.ip is the address the backend answered from
    Given this policy XML:
      """
      <AssignMessage name="AM-Ip">
        <Set><Headers><Header name="x-target-ip">{target.ip}</Header></Headers></Set>
        <IgnoreUnresolvedVariables>true</IgnoreUnresolvedVariables>
      </AssignMessage>
      """
    And a proxy "ip" with base path "/ip" that runs "" on the request and "AM-Ip" on the response
    And the inline bundle is deployed to "test"
    When I send GET /ip
    Then the response status is 200
    And the response header "x-target-ip" is "127.0.0.1"
