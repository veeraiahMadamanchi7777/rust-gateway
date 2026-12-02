Feature: XPath expressions can reference flow variables
  An XPath expression in a policy may name a flow variable with `$name`; its
  value takes part in the expression when the policy runs.

  # Apigee: reference/policies/regular-expression-protection (<XMLPayload>/<XPath>/<Expression>:
  # "/company/employee[@age>=$request.header.age] extracts details for employees whose age
  # is greater than or equal to the value specified in request.header.age")
  Scenario: RegularExpressionProtection screens only the nodes a variable selects
    Given this policy XML:
      """
      <RegularExpressionProtection name="REP">
        <Source>request</Source>
        <XMLPayload>
          <XPath>
            <Expression>/company/employee[@age>=$request.header.age]</Expression>
            <Type>nodeset</Type>
            <Pattern>(?i)drop\s+table</Pattern>
          </XPath>
        </XMLPayload>
      </RegularExpressionProtection>
      """
    And a proxy "rep" with base path "/rep" that runs "REP" on the request
    And the inline bundle is deployed to "test"
    And the request header "Content-Type" is "application/xml"
    And the request header "age" is "40"
    When I send POST /rep with body:
      """
      <company><employee age="30">drop table</employee><employee age="50">Ada</employee></company>
      """
    Then the response status is 200
    When I send POST /rep with body:
      """
      <company><employee age="30">Ada</employee><employee age="50">drop table</employee></company>
      """
    Then the fault name is "ThreatDetected"

  # Apigee: reference/policies/regular-expression-protection (<XPath>/<Expression>)
  @assumed
  # Assumed: the ExtractVariables page does not mention variables in <XPath>; the gateway
  # reads them as RegularExpressionProtection's page shows.
  Scenario: ExtractVariables selects a node by a flow variable
    Given this policy XML:
      """
      <ExtractVariables name="EV">
        <Source>request</Source>
        <XMLPayload>
          <Variable name="name" type="string">
            <XPath>/company/employee[@id=$request.queryparam.id]/name</XPath>
          </Variable>
        </XMLPayload>
        <VariablePrefix>found</VariablePrefix>
      </ExtractVariables>
      """
    And this policy XML:
      """
      <AssignMessage name="AM-Show">
        <Set><Payload contentType="text/plain">name=[{found.name}]</Payload></Set>
        <IgnoreUnresolvedVariables>true</IgnoreUnresolvedVariables>
      </AssignMessage>
      """
    And a proxy "ev" with base path "/ev" that runs "EV" on the request and "AM-Show" on the response
    And the inline bundle is deployed to "test"
    And the request header "Content-Type" is "application/xml"
    When I send POST /ev?id=2 with body:
      """
      <company><employee id="1"><name>Ada</name></employee><employee id="2"><name>Grace</name></employee></company>
      """
    Then the response body is "name=[Grace]"
