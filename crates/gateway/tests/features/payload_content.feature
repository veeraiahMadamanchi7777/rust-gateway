Feature: A <Payload> is sent exactly as it was written
  The content of a <Payload> element (AssignMessage's <Set>, RaiseFault's
  <FaultResponse>) may be XML, JSON or plain text. The gateway keeps the
  inner text of the element as the bundle has it: the order of elements,
  the whitespace between them, comments and CDATA sections.

  Background:
    Given this policy XML:
      """
      <AssignMessage name="AM-Vars">
        <AssignVariable>
          <Name>var1</Name>
          <Value>monday</Value>
        </AssignVariable>
        <AssignVariable>
          <Name>variable_name</Name>
          <Value>baz</Value>
        </AssignVariable>
      </AssignMessage>
      """

  # Apigee: reference/policies/assign-message-policy#set-payload
  @assumed
  # Assumed: the page shows the policy, not the bytes sent; whitespace around the whole content is dropped and everything inside it is kept
  Scenario: The documented XML payload keeps its lines and indentation
    Given this policy XML:
      """
      <AssignMessage name="AM-set-payload-4">
        <Set>
          <Payload contentType="text/xml">
            <root>
              <e1>sunday</e1>
              <e2>funday</e2>
              <e3>{var1}</e3>
            </root>
          </Payload>
        </Set>
      </AssignMessage>
      """
    And a proxy "payload" with base path "/payload" that runs "AM-Vars" on the request and "AM-set-payload-4" on the response
    And the inline bundle is deployed to "test"
    When I send GET /payload
    Then the response header "Content-Type" is "text/xml"
    And the response body is:
      """
      <root>
              <e1>sunday</e1>
              <e2>funday</e2>
              <e3>monday</e3>
            </root>
      """

  # Apigee: reference/policies/assign-message-policy#4:-set-dynamic-content
  Scenario: A flow variable is embedded in an XML element
    Given this policy XML:
      """
      <AssignMessage name="AM-set-dynamic-content">
        <AssignTo>response</AssignTo>
        <Set>
          <Payload contentType="text/xml">
            <User-agent>{request.header.user-agent}</User-agent>
          </Payload>
        </Set>
        <IgnoreUnresolvedVariables>false</IgnoreUnresolvedVariables>
      </AssignMessage>
      """
    And a proxy "payload" with base path "/payload" that runs "AM-Vars" on the request and "AM-set-dynamic-content" on the response
    And the inline bundle is deployed to "test"
    And the request header "User-Agent" is "curl/8.5"
    When I send GET /payload
    Then the response body is "<User-agent>curl/8.5</User-agent>"

  # Apigee: reference/policies/assign-message-policy#set-payload
  Scenario: The documented JSON payload with variablePrefix and variableSuffix
    Given this policy XML:
      """
      <AssignMessage name="AM-set-payload-3b">
        <Set>
          <Payload contentType="application/json" variablePrefix="@" variableSuffix="#">
            {"name":"foo", "type":"@variable_name#"}
          </Payload>
        </Set>
      </AssignMessage>
      """
    And a proxy "payload" with base path "/payload" that runs "AM-Vars" on the request and "AM-set-payload-3b" on the response
    And the inline bundle is deployed to "test"
    When I send GET /payload
    Then the response header "Content-Type" is "application/json"
    And the response body is '{"name":"foo", "type":"baz"}'

  # Apigee: reference/policies/assign-message-policy#set-payload
  Scenario: The documented JSON payload with curly braces
    Given this policy XML:
      """
      <AssignMessage name="AM-set-payload-3">
        <Set>
          <Payload contentType="application/json">
            {"name":"foo", "type":"{variable_name}"}
          </Payload>
        </Set>
      </AssignMessage>
      """
    And a proxy "payload" with base path "/payload" that runs "AM-Vars" on the request and "AM-set-payload-3" on the response
    And the inline bundle is deployed to "test"
    When I send GET /payload
    Then the response body is '{"name":"foo", "type":"baz"}'

  # Apigee: reference/policies/assign-message-policy#set-payload
  @assumed
  # Assumed: the page says the payload "can be any valid content type" and gives no mixed example; the content is sent as written
  Scenario: Sibling order, attributes, comments, CDATA and entities survive
    Given this policy XML:
      """
      <AssignMessage name="AM-Mixed">
        <Set>
          <Payload contentType="application/xml" variablePrefix="@" variableSuffix="#">
            <order id='7' xmlns:x="urn:x">
              <item>a</item><note>first</note><item>b</item>
              <!-- kept -->
              <x:raw><![CDATA[1 < 2 & {not a variable}]]></x:raw>
              <text>fish &amp; chips for @var1#</text>
              <empty/>
            </order>
          </Payload>
        </Set>
      </AssignMessage>
      """
    And a proxy "payload" with base path "/payload" that runs "AM-Vars" on the request and "AM-Mixed" on the response
    And the inline bundle is deployed to "test"
    When I send GET /payload
    Then the response body is:
      """
      <order id='7' xmlns:x="urn:x">
              <item>a</item><note>first</note><item>b</item>
              <!-- kept -->
              <x:raw><![CDATA[1 < 2 & {not a variable}]]></x:raw>
              <text>fish &amp; chips for monday</text>
              <empty/>
            </order>
      """

  # Apigee: reference/policies/raise-fault-policy#faultresponse
  @assumed
  # Assumed: RaiseFault's <Payload> follows AssignMessage's; the page shows text and JSON payloads only
  Scenario: A RaiseFault XML payload is sent as written
    Given this policy XML:
      """
      <RaiseFault name="RF-Xml">
        <FaultResponse>
          <Set>
            <StatusCode>404</StatusCode>
            <Payload contentType="text/xml">
              <error>
                <code>404</code>
                <path>{proxy.pathsuffix}</path>
              </error>
            </Payload>
          </Set>
        </FaultResponse>
      </RaiseFault>
      """
    And a proxy "payload" with base path "/payload" that runs "RF-Xml" on the request
    And the inline bundle is deployed to "test"
    When I send GET /payload/missing
    Then the response status is 404
    And the response body is:
      """
      <error>
                <code>404</code>
                <path>/missing</path>
              </error>
      """

  Rule: convert keeps the payload

    Background:
      Given this policy XML:
        """
        <AssignMessage name="AM-Converted">
          <Set>
            <Payload contentType="text/xml">
              <root>
                <e1>sunday</e1><e3>{var1}</e3>
                <e1>again</e1>
              </root>
            </Payload>
          </Set>
        </AssignMessage>
        """
      And a proxy "payload" with base path "/payload" that runs "AM-Vars" on the request and "AM-Converted" on the response

    @gateway-only
    Scenario: The payload is the same from the YAML form of the bundle
      Given the inline bundle is converted to YAML and deployed to "test"
      When I send GET /payload
      Then the response body is:
        """
        <root>
                <e1>sunday</e1><e3>monday</e3>
                <e1>again</e1>
              </root>
        """

    @gateway-only
    Scenario: The payload is the same after YAML and back to XML
      Given the inline bundle is converted to YAML and back to XML and deployed to "test"
      When I send GET /payload
      Then the response body is:
        """
        <root>
                <e1>sunday</e1><e3>monday</e3>
                <e1>again</e1>
              </root>
        """
