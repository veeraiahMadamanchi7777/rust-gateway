Feature: FlowCallout calls a shared flow and passes it parameters
  Every expected value is taken from the FlowCallout policy reference.
  The shared flow and the calling proxy are written as Apigee writes them.

  Background:
    Given this Apigee XML:
      """
      <?xml version="1.0" encoding="UTF-8" standalone="yes"?>
      <SharedFlowBundle revision="1" name="StringHandler"/>
      """
    And this shared flow XML:
      """
      <?xml version="1.0" encoding="UTF-8" standalone="yes"?>
      <SharedFlow name="default">
        <Step>
          <Name>SharedStringFunctions</Name>
        </Step>
        <Step>
          <Name>AM-Seen</Name>
        </Step>
      </SharedFlow>
      """
    And this policy XML:
      """
      <?xml version="1.0" encoding="UTF-8" standalone="yes"?>
      <Javascript async="false" continueOnError="false" enabled="true" timeLimit="200" name="SharedStringFunctions">
        <DisplayName>SharedStringFunctions</DisplayName> <Properties/>
        <ResourceURL>jsc://SharedStringFunctions.js</ResourceURL>
      </Javascript>
      """
    And this policy XML:
      """
      <AssignMessage name="AM-Seen">
        <AssignVariable>
          <Name>seen.sharedflow.name</Name>
          <Ref>apigee.edge.sharedflow.name</Ref>
        </AssignVariable>
        <AssignVariable>
          <Name>seen.operations</Name>
          <Ref>operations</Ref>
          <Value>none</Value>
        </AssignVariable>
      </AssignMessage>
      """
    And the resource file "jsc/SharedStringFunctions.js":
      """
      // Input value from the calling API proxy.
      var handledString = context.getVariable("input");
      // Variable to use for output from this script.
      var outputVariable = context.getVariable("outputVariable");
      // A space-separated list of things to do to the input string.
      // Convert to lower case to handle unintentional capitals in configuration.
      var operation = context.getVariable("operations").toLowerCase();

      // If "lowercase" was given as an operation, convert the input to lowercase.
      if (operation.includes("tolowercase")) {
          handledString = handledString.toLowerCase();
      }

      // If "concatenate" was given as an operation, concatenate the input.
      if (operation.includes("concatenate")) {
          handledString = handledString.replace(/\s+/g, '');
      }
      // Assign the resulting string to the output variable specified by
      // the calling API proxy.
      context.setVariable(outputVariable, handledString);
      """
    And the inline bundle is deployed to "test"
    And this policy XML:
      """
      <AssignMessage name="AM-Show">
        <Set>
          <Headers>
            <Header name="X-Output">{string.handler.output}</Header>
            <Header name="X-Shared-Flow">{seen.sharedflow.name}</Header>
            <Header name="X-Operations-Inside">{seen.operations}</Header>
          </Headers>
        </Set>
        <AssignVariable>
          <Name>after.input</Name>
          <Ref>input</Ref>
          <Value>not-set</Value>
        </AssignVariable>
        <AssignVariable>
          <Name>after.sharedflow.name</Name>
          <Ref>apigee.edge.sharedflow.name</Ref>
          <Value>not-set</Value>
        </AssignVariable>
        <IgnoreUnresolvedVariables>true</IgnoreUnresolvedVariables>
      </AssignMessage>
      """
    And this policy XML:
      """
      <AssignMessage name="AM-After">
        <Set>
          <Headers>
            <Header name="X-Input-After">{after.input}</Header>
            <Header name="X-Shared-Flow-After">{after.sharedflow.name}</Header>
          </Headers>
        </Set>
      </AssignMessage>
      """

  # Apigee: reference/policies/flow-callout-policy#pass-parameters-to-a-shared-flow
  Scenario: The documented String-Handler sample lower-cases and concatenates its input
    Given this policy XML:
      """
      <?xml version="1.0" encoding="UTF-8" standalone="yes"?>
      <FlowCallout async="false" continueOnError="false" enabled="true" name="String-Handler">
        <DisplayName>String Handler</DisplayName>
        <Parameters>
          <Parameter name="input">Gladys Kravitz</Parameter>
          <Parameter name="operations">concatenate tolowercase</Parameter>
          <Parameter name="outputVariable">string.handler.output</Parameter>
        </Parameters>
        <SharedFlowBundle>StringHandler</SharedFlowBundle>
      </FlowCallout>
      """
    And a proxy "strings" with base path "/strings" that runs "String-Handler, AM-Show" on the request
    And the inline bundle is deployed to "test"
    When I send GET /strings
    Then the response status is 200
    And the backend received a request with header "X-Output" equal to "gladyskravitz"

  # Apigee: reference/policies/flow-callout-policy#parameter-element
  Scenario: A parameter takes a literal or a variable, in an attribute or in the element content
    Given this policy XML:
      """
      <FlowCallout name="String-Handler">
        <Parameters>
          <Parameter name="input" ref="request.header.x-name"/>
          <Parameter name="operations" value="tolowercase"/>
          <Parameter name="outputVariable">{request.queryparam.out}</Parameter>
        </Parameters>
        <SharedFlowBundle>StringHandler</SharedFlowBundle>
      </FlowCallout>
      """
    And a proxy "strings" with base path "/strings" that runs "String-Handler, AM-Show" on the request
    And the inline bundle is deployed to "test"
    And the request header "x-name" is "Samantha Stephens"
    When I send GET /strings?out=string.handler.output
    Then the response status is 200
    And the backend received a request with header "X-Output" equal to "samantha stephens"
    And the backend received a request with header "X-Operations-Inside" equal to "tolowercase"

  # Apigee: reference/policies/flow-callout-policy#parameter-element
  # "FlowCallout parameters are visible only during the shared flow's execution."
  Scenario: A parameter is gone once the shared flow has finished
    Given this policy XML:
      """
      <FlowCallout name="String-Handler">
        <Parameters>
          <Parameter name="input">Gladys Kravitz</Parameter>
          <Parameter name="operations">tolowercase</Parameter>
          <Parameter name="outputVariable">string.handler.output</Parameter>
        </Parameters>
        <SharedFlowBundle>StringHandler</SharedFlowBundle>
      </FlowCallout>
      """
    And a proxy "strings" with base path "/strings" that runs "String-Handler, AM-Show, AM-After" on the request
    And the inline bundle is deployed to "test"
    When I send GET /strings
    Then the backend received a request with header "X-Input-After" equal to "not-set"

  # Apigee: reference/policies/flow-callout-policy#flow-variables
  # apigee.edge.sharedflow.name: "Scope: During the shared flow execution ...
  # The value of the shared flow's name attribute."
  Scenario: apigee.edge.sharedflow.name holds the shared flow's name while it runs, and only then
    Given this policy XML:
      """
      <FlowCallout name="String-Handler">
        <Parameters>
          <Parameter name="input">a</Parameter>
          <Parameter name="operations">tolowercase</Parameter>
          <Parameter name="outputVariable">string.handler.output</Parameter>
        </Parameters>
        <SharedFlowBundle>StringHandler</SharedFlowBundle>
      </FlowCallout>
      """
    And a proxy "strings" with base path "/strings" that runs "String-Handler, AM-Show, AM-After" on the request
    And the inline bundle is deployed to "test"
    When I send GET /strings
    Then the backend received a request with header "X-Shared-Flow" equal to "StringHandler"
    And the backend received a request with header "X-Shared-Flow-After" equal to "not-set"

  # Apigee: reference/policies/flow-callout-policy
  # "You can call one shared flow from another by implementing a FlowCallout
  # policy from within a shared flow."
  Scenario: A shared flow calls another shared flow
    Given this Apigee XML:
      """
      <SharedFlowBundle revision="1" name="Outer"/>
      """
    And this shared flow XML:
      """
      <SharedFlow name="default">
        <Step>
          <Name>String-Handler</Name>
        </Step>
      </SharedFlow>
      """
    And this policy XML:
      """
      <FlowCallout name="String-Handler">
        <Parameters>
          <Parameter name="input">Endora</Parameter>
          <Parameter name="operations">tolowercase</Parameter>
          <Parameter name="outputVariable">string.handler.output</Parameter>
        </Parameters>
        <SharedFlowBundle>StringHandler</SharedFlowBundle>
      </FlowCallout>
      """
    And the inline bundle is deployed to "test"
    And this policy XML:
      """
      <FlowCallout name="Call-Outer">
        <SharedFlowBundle>Outer</SharedFlowBundle>
      </FlowCallout>
      """
    And this policy XML:
      """
      <AssignMessage name="AM-Out">
        <Set>
          <Headers>
            <Header name="X-Output">{string.handler.output}</Header>
          </Headers>
        </Set>
      </AssignMessage>
      """
    And a proxy "strings" with base path "/strings" that runs "Call-Outer, AM-Out" on the request
    And the inline bundle is deployed to "test"
    When I send GET /strings
    Then the response status is 200
    And the backend received a request with header "X-Output" equal to "endora"

  # Apigee: reference/policies/flow-callout-policy#runtime-errors
  # flow.SharedFlowNotFound, 500: "Either the shared flow does not exist, or
  # the shared flow exists but is not deployed."
  Scenario: Calling a shared flow that is not deployed raises SharedFlowNotFound
    Given this policy XML:
      """
      <FlowCallout async="false" continueOnError="false" enabled="true" name="Auth-Flow-Callout">
        <DisplayName>Auth Flow Callout</DisplayName>
        <SharedFlowBundle>verify-apikey-shared</SharedFlowBundle>
      </FlowCallout>
      """
    And a proxy "strings" with base path "/strings" that runs "Auth-Flow-Callout" on the request
    And the inline bundle is deployed to "test"
    When I send GET /strings
    Then the response status is 500
    And the fault code is "flow.SharedFlowNotFound"
    And the backend received 0 requests

  # Apigee: reference/policies/flow-callout-policy#sharedflowbundle-element
  # Presence: Required.
  @assumed
  # Assumed: the page lists no deployment errors; a policy without the
  # required element is refused at deployment, as other policies are.
  Scenario: A FlowCallout without SharedFlowBundle is refused at deployment
    Given this policy XML:
      """
      <FlowCallout name="Auth-Flow-Callout">
        <DisplayName>Auth Flow Callout</DisplayName>
      </FlowCallout>
      """
    And a proxy "strings" with base path "/strings" that runs "Auth-Flow-Callout" on the request
    When I deploy the inline bundle to "test"
    Then the deployment is refused
    And the deployment error mentions "SharedFlowBundle"

  @gateway-only
  Scenario: migrate-check finds every documented FlowCallout element supported
    Given this policy XML:
      """
      <FlowCallout async="false" continueOnError="false" enabled="true" name="String-Handler">
        <DisplayName>String Handler</DisplayName>
        <Parameters>
          <Parameter name="input" ref="request.header.x-name"/>
          <Parameter name="operations" value="tolowercase"/>
          <Parameter name="outputVariable">string.handler.output</Parameter>
        </Parameters>
        <SharedFlowBundle>StringHandler</SharedFlowBundle>
      </FlowCallout>
      """
    And a proxy "strings" with base path "/strings" that runs "String-Handler" on the request
    When I run migrate-check on the inline bundle
    Then the migration report lists "String-Handler" as "supported"

  @gateway-only
  Scenario: A parameter named like a variable of the gateway's own does not skip the target
    Given this policy XML:
      """
      <FlowCallout name="String-Handler">
        <Parameters>
          <Parameter name="input">x</Parameter>
          <Parameter name="operations">tolowercase</Parameter>
          <Parameter name="outputVariable">string.handler.output</Parameter>
          <Parameter name="gateway.skip_to_response">true</Parameter>
        </Parameters>
        <SharedFlowBundle>StringHandler</SharedFlowBundle>
      </FlowCallout>
      """
    And a proxy "strings" with base path "/strings" that runs "String-Handler" on the request
    And the inline bundle is deployed to "test"
    When I send GET /strings
    Then the response status is 200
    And the backend received 1 request
