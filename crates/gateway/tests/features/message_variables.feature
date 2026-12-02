Feature: One rule for what a variable write does to a message, and for naming a message
  Every policy that writes a flow variable a bundle names (AssignMessage's
  AssignVariable, JavaScript, BasicAuthentication) follows the same rule: a
  name that addresses a writable part of a message changes that message.
  Every policy that reads a message named in <Source> resolves the name the
  same way.

  # Apigee: reference/variables-reference (request.formparam.{param_name}: Read/Write)
  Scenario: BasicAuthentication's AssignTo can name a form parameter of the request
    Given this policy XML:
      """
      <BasicAuthentication name="Encode-To-Form">
        <Operation>Encode</Operation>
        <IgnoreUnresolvedVariables>false</IgnoreUnresolvedVariables>
        <User ref="request.header.x-user"/>
        <Password ref="request.header.x-pass"/>
        <AssignTo createNew="true">request.formparam.credentials</AssignTo>
      </BasicAuthentication>
      """
    And a proxy "ba" with base path "/ba" that runs "Encode-To-Form" on the request
    And the inline bundle is deployed to "test"
    And the request header "Content-Type" is "application/x-www-form-urlencoded"
    And the request header "x-user" is "user"
    And the request header "x-pass" is "pass"
    When I send POST /ba with body:
      """
      a=1
      """
    Then the response status is 200
    And the backend received a request with the body:
      """
      a=1&credentials=Basic+dXNlcjpwYXNz
      """

  # Apigee: reference/policies/json-threat-protection-policy (<Source>: request, response or message)
  @assumed
  # Assumed: the page does not say how whitespace around the name is read; it is
  # trimmed, as every other element's text is.
  Scenario: A Source written with spaces around the name still names the request
    Given this policy XML:
      """
      <JSONThreatProtection name="JTP-Spaces">
        <ArrayElementCount>2</ArrayElementCount>
        <Source> request </Source>
      </JSONThreatProtection>
      """
    And a proxy "jtp" with base path "/jtp" that runs "JTP-Spaces" on the request
    And the inline bundle is deployed to "test"
    And the request header "Content-Type" is "application/json"
    When I send POST /jtp with body:
      """
      {"a": [1, 2, 3]}
      """
    Then the response status is 500
    And the response JSON at "fault.detail.errorcode" is "steps.jsonthreatprotection.ExecutionFailed"
