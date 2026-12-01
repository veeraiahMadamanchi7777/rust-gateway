Feature: AssignMessage <AssignVariable>
  <AssignVariable> gives a flow variable a value from a literal (<Value>),
  another variable (<Ref>), a message template (<Template>) or a resource
  file (<ResourceURL>). The scenarios show variables through an
  AssignMessage in the response flow that writes them into the payload.

  Background:
    Given this policy XML:
      """
      <AssignMessage name="AM-Show">
        <Set>
          <Payload contentType="text/plain">[{myvar}][{Country}][{my_destination_variable}]</Payload>
        </Set>
        <IgnoreUnresolvedVariables>true</IgnoreUnresolvedVariables>
        <AssignTo>response</AssignTo>
      </AssignMessage>
      """

  # Apigee: reference/policies/assign-message-policy#example-1_5
  # Apigee: reference/policies/assign-message-policy#assignvariable-name
  # Apigee: reference/policies/assign-message-policy#example-1_11
  Scenario: A variable that does not exist is created with a literal value
    Given this policy XML:
      """
      <AssignMessage name="assignvariable-1">
        <AssignVariable>
          <Name>myvar</Name>
          <Value>42</Value>
        </AssignVariable>
      </AssignMessage>
      """
    And a proxy "am" with base path "/am" that runs "assignvariable-1" on the request and "AM-Show" on the response
    And the inline bundle is deployed to "test"
    When I send GET /am
    Then the response body is "[42][][]"

  # Apigee: reference/policies/assign-message-policy#example-2_3
  # Apigee: reference/policies/assign-message-policy#example-2_5
  # Apigee: reference/policies/assign-message-policy#example-2_8
  Scenario: Ref copies a variable and Value is used when it cannot be read
    Given this policy XML:
      """
      <AssignMessage name="assignvariable-2">
        <AssignVariable>
          <Name>myvar</Name>
          <Ref>request.header.user-agent</Ref>
          <Value>ErrorOnCopy</Value>
        </AssignVariable>
        <AssignVariable>
          <Name>Country</Name>
          <Ref>request.queryparam.country</Ref>
          <Value>ErrorOnCopy</Value>
        </AssignVariable>
      </AssignMessage>
      """
    And a proxy "am" with base path "/am" that runs "assignvariable-2" on the request and "AM-Show" on the response
    And the inline bundle is deployed to "test"
    And the request header "User-Agent" is "curl/8.5"
    When I send GET /am
    Then the response body is "[curl/8.5][ErrorOnCopy][]"

  # Apigee: reference/policies/assign-message-policy#example-1_8
  Scenario: Ref without a fallback copies variables that exist
    Given this policy XML:
      """
      <AssignMessage name="assignvariable-4">
        <AssignVariable>
          <Name>myvar</Name>
          <Ref>request.header.user-agent</Ref>
        </AssignVariable>
        <AssignVariable>
          <Name>Country</Name>
          <Ref>request.queryparam.country</Ref>
        </AssignVariable>
      </AssignMessage>
      """
    And a proxy "am" with base path "/am" that runs "assignvariable-4" on the request and "AM-Show" on the response
    And the inline bundle is deployed to "test"
    And the request header "User-Agent" is "curl/8.5"
    When I send GET /am?country=fr
    Then the response body is "[curl/8.5][fr][]"

  # Apigee: reference/policies/assign-message-policy#example-3_4
  Scenario: A query parameter left out of the request gets a default value
    Given this policy XML:
      """
      <AssignMessage continueOnError="false" enabled="true" name="assignvariable-3">
        <AssignTo createNew="false" transport="http" type="request"/>
        <IgnoreUnresolvedVariables>true</IgnoreUnresolvedVariables>
        <AssignVariable>
          <Name>request.queryparam.w</Name>
          <Ref>request.queryparam.w</Ref>
          <Value>12797282</Value>
        </AssignVariable>
      </AssignMessage>
      """
    And a proxy "am" with base path "/am" that runs "assignvariable-3" on the request
    And the inline bundle is deployed to "test"
    When I send GET /am/forecastrss
    Then the backend received a request with query parameter "w" equal to "12797282"

  # Apigee: reference/policies/assign-message-policy#example-3_4
  Scenario: A query parameter given in the request keeps its value
    Given this policy XML:
      """
      <AssignMessage continueOnError="false" enabled="true" name="assignvariable-3">
        <AssignTo createNew="false" transport="http" type="request"/>
        <IgnoreUnresolvedVariables>true</IgnoreUnresolvedVariables>
        <AssignVariable>
          <Name>request.queryparam.w</Name>
          <Ref>request.queryparam.w</Ref>
          <Value>12797282</Value>
        </AssignVariable>
      </AssignMessage>
      """
    And a proxy "am" with base path "/am" that runs "assignvariable-3" on the request
    And the inline bundle is deployed to "test"
    When I send GET /am/forecastrss?w=2459115
    Then the backend received a request with query parameter "w" equal to "2459115"

  # Apigee: reference/policies/assign-message-policy#assignvariable-ref
  @assumed
  # Assumed: the page says Apigee "throws an error" when <Ref> names a variable that does not exist and IgnoreUnresolvedVariables is false, without naming the fault; SetVariableFailed is taken
  Scenario: A Ref that does not exist is an error when unresolved variables are not ignored
    Given this policy XML:
      """
      <AssignMessage name="AM-ref-strict">
        <AssignVariable>
          <Name>myvar</Name>
          <Ref>no.such.variable</Ref>
        </AssignVariable>
        <IgnoreUnresolvedVariables>false</IgnoreUnresolvedVariables>
      </AssignMessage>
      """
    And a proxy "am" with base path "/am" that runs "AM-ref-strict" on the request and "AM-Show" on the response
    And the inline bundle is deployed to "test"
    When I send GET /am
    Then the response status is 500
    And the fault code is "steps.assignmessage.SetVariableFailed"

  @assumed
  # Assumed: the page does not say what the destination holds when <Ref> does not resolve, there is no <Value> and unresolved variables are ignored; no fault is raised and the variable stays unset
  Scenario: A Ref that does not exist is passed over when unresolved variables are ignored
    Given this policy XML:
      """
      <AssignMessage name="AM-ref-lenient">
        <AssignVariable>
          <Name>myvar</Name>
          <Ref>no.such.variable</Ref>
        </AssignVariable>
        <IgnoreUnresolvedVariables>true</IgnoreUnresolvedVariables>
      </AssignMessage>
      """
    And a proxy "am" with base path "/am" that runs "AM-ref-lenient" on the request and "AM-Show" on the response
    And the inline bundle is deployed to "test"
    When I send GET /am
    Then the response status is 200
    And the response body is "[][][]"

  # Apigee: reference/policies/assign-message-policy#assignvariable-value
  Scenario: Value is a literal string even when it is wrapped in braces
    Given this policy XML:
      """
      <AssignMessage name="AM-literal">
        <AssignVariable>
          <Name>myvar</Name>
          <Value>{request.verb}</Value>
        </AssignVariable>
      </AssignMessage>
      """
    And this policy XML:
      """
      <AssignMessage name="AM-Show-Header">
        <Set>
          <Headers>
            <Header name="X-Myvar">{myvar}</Header>
          </Headers>
        </Set>
      </AssignMessage>
      """
    And a proxy "am" with base path "/am" that runs "AM-literal" on the request and "AM-Show-Header" on the response
    And the inline bundle is deployed to "test"
    When I send GET /am
    Then the response header "X-Myvar" is "{request.verb}"

  # Apigee: reference/policies/assign-message-policy#example-4
  Scenario: The path suffix is not sent to the target when target.copy.pathsuffix is false
    Given this policy XML:
      """
      <AssignMessage name='AM-PathSuffixFalse'>
        <AssignVariable>
          <Name>target.copy.pathsuffix</Name>
          <Value>false</Value>
        </AssignVariable>
      </AssignMessage>
      """
    And a proxy "am" with base path "/am" that runs "AM-PathSuffixFalse" on the request
    And the inline bundle is deployed to "test"
    When I send GET /am/not/forwarded
    Then the response status is 200
    And the backend received a request with path "/"

  # Apigee: reference/policies/assign-message-policy#assignvariable
  Scenario: Several AssignVariable elements run in the order they are written
    Given this policy XML:
      """
      <AssignMessage name="AM-in-order">
        <AssignVariable>
          <Name>myvar</Name>
          <Value>first</Value>
        </AssignVariable>
        <AssignVariable>
          <Name>Country</Name>
          <Ref>myvar</Ref>
        </AssignVariable>
        <AssignVariable>
          <Name>myvar</Name>
          <Value>second</Value>
        </AssignVariable>
      </AssignMessage>
      """
    And a proxy "am" with base path "/am" that runs "AM-in-order" on the request and "AM-Show" on the response
    And the inline bundle is deployed to "test"
    When I send GET /am
    Then the response body is "[second][first][]"

  Rule: Template

    Background:
      Given this policy XML:
        """
        <AssignMessage name="AM-Parts">
          <AssignVariable>
            <Name>part.one</Name>
            <Value>left</Value>
          </AssignVariable>
          <AssignVariable>
            <Name>part.two</Name>
            <Value>right</Value>
          </AssignVariable>
        </AssignMessage>
        """

    # Apigee: reference/policies/assign-message-policy#example-3_3
    # Apigee: reference/policies/assign-message-policy#example-1_10
    # Apigee: reference/policies/assign-message-policy#assignvariable
    Scenario: A template joins two variables and takes precedence over Value
      Given this policy XML:
        """
        <AssignMessage name='AV-via-template-1'>
          <IgnoreUnresolvedVariables>false</IgnoreUnresolvedVariables>
          <AssignVariable>
            <Name>my_destination_variable</Name>
            <Value>BADDBEEF</Value>
            <Template>{part.one}-{part.two}</Template>
          </AssignVariable>
        </AssignMessage>
        """
      And a proxy "am" with base path "/am" that runs "AM-Parts, AV-via-template-1" on the request and "AM-Show" on the response
      And the inline bundle is deployed to "test"
      When I send GET /am
      Then the response body is "[][][left-right]"

    # Apigee: reference/policies/assign-message-policy#assignvariable
    Scenario: A template takes precedence over Ref
      Given this policy XML:
        """
        <AssignMessage name='AV-template-over-ref'>
          <AssignVariable>
            <Name>my_destination_variable</Name>
            <Ref>part.one</Ref>
            <Template>{part.two}!</Template>
          </AssignVariable>
        </AssignMessage>
        """
      And a proxy "am" with base path "/am" that runs "AM-Parts, AV-template-over-ref" on the request and "AM-Show" on the response
      And the inline bundle is deployed to "test"
      When I send GET /am
      Then the response body is "[][][right!]"

    # Apigee: reference/policies/assign-message-policy#example-2_7
    Scenario: The template is taken from the variable named by ref
      Given this policy XML:
        """
        <AssignMessage name="AM-Template-Variable">
          <AssignVariable>
            <Name>my_template_variable</Name>
            <Value>{part.two}/{part.one}</Value>
          </AssignVariable>
        </AssignMessage>
        """
      And this policy XML:
        """
        <AssignMessage name='AV-via-template-indirectly'>
          <IgnoreUnresolvedVariables>false</IgnoreUnresolvedVariables>
          <AssignVariable>
            <Name>my_destination_variable</Name>
            <Value>BADDBEEF</Value>
            <Template ref='my_template_variable'/>
          </AssignVariable>
        </AssignMessage>
        """
      And a proxy "am" with base path "/am" that runs "AM-Parts, AM-Template-Variable, AV-via-template-indirectly" on the request and "AM-Show" on the response
      And the inline bundle is deployed to "test"
      When I send GET /am
      Then the response body is "[][][right/left]"

    # Apigee: reference/policies/assign-message-policy#example-3_5
    Scenario: The text of the template is used when the variable named by ref is null
      Given this policy XML:
        """
        <AssignMessage name='AV-template-with-fallback'>
          <IgnoreUnresolvedVariables>false</IgnoreUnresolvedVariables>
          <AssignVariable>
            <Name>my_destination_variable</Name>
            <Template ref='my_variable'>{part.one}-{part.two}</Template>
          </AssignVariable>
        </AssignMessage>
        """
      And a proxy "am" with base path "/am" that runs "AM-Parts, AV-template-with-fallback" on the request and "AM-Show" on the response
      And the inline bundle is deployed to "test"
      When I send GET /am
      Then the response body is "[][][left-right]"

    # Apigee: reference/policies/assign-message-policy#example-3_5
    Scenario: The variable named by ref overrides the text of the template
      Given this policy XML:
        """
        <AssignMessage name="AM-Override">
          <AssignVariable>
            <Name>my_variable</Name>
            <Value>override:{part.one}</Value>
          </AssignVariable>
        </AssignMessage>
        """
      And this policy XML:
        """
        <AssignMessage name='AV-template-with-fallback'>
          <IgnoreUnresolvedVariables>false</IgnoreUnresolvedVariables>
          <AssignVariable>
            <Name>my_destination_variable</Name>
            <Template ref='my_variable'>{part.one}-{part.two}</Template>
          </AssignVariable>
        </AssignMessage>
        """
      And a proxy "am" with base path "/am" that runs "AM-Parts, AM-Override, AV-template-with-fallback" on the request and "AM-Show" on the response
      And the inline bundle is deployed to "test"
      When I send GET /am
      Then the response body is "[][][override:left]"

    # Apigee: reference/policies/assign-message-policy#assignvariable-template
    Scenario: A template may call a message template function
      Given this policy XML:
        """
        <AssignMessage name='AV-function'>
          <AssignVariable>
            <Name>my_destination_variable</Name>
            <Template>{toUpperCase(part.one)}</Template>
          </AssignVariable>
        </AssignMessage>
        """
      And a proxy "am" with base path "/am" that runs "AM-Parts, AV-function" on the request and "AM-Show" on the response
      And the inline bundle is deployed to "test"
      When I send GET /am
      Then the response body is "[][][LEFT]"

    @assumed
    # Assumed: the page does not name the fault for a template whose variable does not resolve when IgnoreUnresolvedVariables is false; SetVariableFailed is taken, as for <Ref>
    Scenario: A template with an unresolved variable is an error when they are not ignored
      Given this policy XML:
        """
        <AssignMessage name='AV-template-strict'>
          <IgnoreUnresolvedVariables>false</IgnoreUnresolvedVariables>
          <AssignVariable>
            <Name>my_destination_variable</Name>
            <Template>{part.one}-{no.such.variable}</Template>
          </AssignVariable>
        </AssignMessage>
        """
      And a proxy "am" with base path "/am" that runs "AM-Parts, AV-template-strict" on the request and "AM-Show" on the response
      And the inline bundle is deployed to "test"
      When I send GET /am
      Then the response status is 500
      And the fault code is "steps.assignmessage.SetVariableFailed"

  Rule: ResourceURL

    Background:
      Given the resource file "jsc/settings.json":
        """
        {"mode":"test"}
        """
      And the resource file "oas/Fulfillment.yaml":
        """
        openapi: 3.0.0
        info:
          title: Fulfillment
        """

    # Apigee: reference/policies/assign-message-policy#example-1_9
    Scenario: The content of a resource in the jsc folder is assigned to the variable
      Given this policy XML:
        """
        <AssignMessage name='AM-From-ResourceURL-Proxy-JSC'>
          <AssignVariable>
            <Name>assigned-variable</Name>
            <ResourceURL>jsc://settings.json</ResourceURL>
          </AssignVariable>
        </AssignMessage>
        """
      And this policy XML:
        """
        <AssignMessage name="AM-Show-Resource">
          <Set>
            <Payload contentType="application/json">{assigned-variable}</Payload>
          </Set>
        </AssignMessage>
        """
      And a proxy "am" with base path "/am" that runs "AM-From-ResourceURL-Proxy-JSC" on the request and "AM-Show-Resource" on the response
      And the inline bundle is deployed to "test"
      When I send GET /am
      Then the response body is '{"mode":"test"}'

    # Apigee: reference/policies/assign-message-policy#example-2_6
    Scenario: An OpenAPI Spec resource is assigned and set as the response payload
      Given this policy XML:
        """
        <AssignMessage name='AM-Response'>
          <AssignVariable>
            <Name>assigned-variable</Name>
            <ResourceURL>oas://Fulfillment.yaml</ResourceURL>
          </AssignVariable>
          <Set>
            <Payload contentType='application/yaml'>{assigned-variable}</Payload>
          </Set>
        </AssignMessage>
        """
      And a proxy "am" with base path "/am" that runs "" on the request and "AM-Response" on the response
      And the inline bundle is deployed to "test"
      When I send GET /am
      Then the response header "Content-Type" is "application/yaml"
      And the response body is:
        """
        openapi: 3.0.0
        info:
          title: Fulfillment
        """

    # Apigee: reference/policies/assign-message-policy#assignvariable-resourceurl
    Scenario: The resource URL is a message template
      Given this policy XML:
        """
        <AssignMessage name='AM-Resource-Template'>
          <AssignVariable>
            <Name>assigned-variable</Name>
            <ResourceURL>jsc://{request.queryparam.file}</ResourceURL>
          </AssignVariable>
        </AssignMessage>
        """
      And this policy XML:
        """
        <AssignMessage name="AM-Show-Resource">
          <Set>
            <Payload contentType="application/json">{assigned-variable}</Payload>
          </Set>
        </AssignMessage>
        """
      And a proxy "am" with base path "/am" that runs "AM-Resource-Template" on the request and "AM-Show-Resource" on the response
      And the inline bundle is deployed to "test"
      When I send GET /am?file=settings.json
      Then the response body is '{"mode":"test"}'

    # Apigee: reference/policies/assign-message-policy#assignvariable
    Scenario: ResourceURL takes precedence over Template, Ref and Value
      Given this policy XML:
        """
        <AssignMessage name='AM-Resource-First'>
          <AssignVariable>
            <Name>assigned-variable</Name>
            <Value>literal</Value>
            <Ref>request.verb</Ref>
            <Template>{request.verb}!</Template>
            <ResourceURL>jsc://settings.json</ResourceURL>
          </AssignVariable>
        </AssignMessage>
        """
      And this policy XML:
        """
        <AssignMessage name="AM-Show-Resource">
          <Set>
            <Payload contentType="application/json">{assigned-variable}</Payload>
          </Set>
        </AssignMessage>
        """
      And a proxy "am" with base path "/am" that runs "AM-Resource-First" on the request and "AM-Show-Resource" on the response
      And the inline bundle is deployed to "test"
      When I send GET /am
      Then the response body is '{"mode":"test"}'

    # Apigee: reference/policies/assign-message-policy#assignvariable-resourceurl
    Scenario: A missing resource assigns null when unresolved variables are ignored
      Given this policy XML:
        """
        <AssignMessage name='AM-Resource-Missing'>
          <AssignVariable>
            <Name>assigned-variable</Name>
            <Value>before</Value>
          </AssignVariable>
          <AssignVariable>
            <Name>assigned-variable</Name>
            <ResourceURL>jsc://not-there.json</ResourceURL>
          </AssignVariable>
          <IgnoreUnresolvedVariables>true</IgnoreUnresolvedVariables>
        </AssignMessage>
        """
      And this policy XML:
        """
        <AssignMessage name="AM-Show-Resource">
          <Set>
            <Payload contentType="text/plain">[{assigned-variable}]</Payload>
          </Set>
          <IgnoreUnresolvedVariables>true</IgnoreUnresolvedVariables>
        </AssignMessage>
        """
      And a proxy "am" with base path "/am" that runs "AM-Resource-Missing" on the request and "AM-Show-Resource" on the response
      And the inline bundle is deployed to "test"
      When I send GET /am
      Then the response status is 200
      And the response body is "[]"

    # Apigee: reference/policies/assign-message-policy#assignvariable-resourceurl
    @assumed
    # Assumed: the page says Apigee "throws an error" for a missing resource when IgnoreUnresolvedVariables is false, without naming the fault; SetVariableFailed is taken
    Scenario: A missing resource is an error when unresolved variables are not ignored
      Given this policy XML:
        """
        <AssignMessage name='AM-Resource-Missing-Strict'>
          <AssignVariable>
            <Name>assigned-variable</Name>
            <ResourceURL>jsc://not-there.json</ResourceURL>
          </AssignVariable>
          <IgnoreUnresolvedVariables>false</IgnoreUnresolvedVariables>
        </AssignMessage>
        """
      And a proxy "am" with base path "/am" that runs "AM-Resource-Missing-Strict" on the request
      And the inline bundle is deployed to "test"
      When I send GET /am
      Then the response status is 500
      And the fault code is "steps.assignmessage.SetVariableFailed"
