Feature: The flow variables of a shared flow attached to a flow hook

  Background:
    Given this Apigee XML:
      """
      <?xml version="1.0" encoding="UTF-8" standalone="yes"?>
      <SharedFlowBundle revision="1" name="hook-flow"/>
      """
    And this shared flow XML:
      """
      <SharedFlow name="default">
        <Step>
          <Name>AM-Mark</Name>
        </Step>
      </SharedFlow>
      """
    And this policy XML:
      """
      <AssignMessage name="AM-Mark">
        <Set>
          <Headers>
            <Header name="X-Hook">{apigee.edge.flowhook.name}</Header>
            <Header name="X-Shared-Flow">{apigee.edge.sharedflow.name}</Header>
          </Headers>
        </Set>
        <IgnoreUnresolvedVariables>true</IgnoreUnresolvedVariables>
      </AssignMessage>
      """
    And the inline bundle is deployed to "test"
    And this policy XML:
      """
      <AssignMessage name="AM-After">
        <Set>
          <Headers>
            <Header name="X-Hook-After">{apigee.edge.flowhook.name:none}</Header>
          </Headers>
        </Set>
        <IgnoreUnresolvedVariables>true</IgnoreUnresolvedVariables>
      </AssignMessage>
      """
    And a proxy "orders" with base path "/orders" that runs "AM-After" on the request
    And the inline bundle is deployed to "test"

  # Apigee: reference/policies/flow-callout-policy#flow-variables
  # apigee.edge.flowhook.name: "During execution of the shared flow attached
  # to the flow hook ... The name of the flow hook."
  Scenario: apigee.edge.flowhook.name is the hook's name while its shared flow runs
    When I call the management API PUT /environments/test/flowhooks/PreProxyFlowHook with body:
      """
      {"sharedFlow": "hook-flow"}
      """
    And I send GET /orders
    Then the response status is 200
    And the backend received a request with header "X-Hook" equal to "PreProxyFlowHook"

  # Apigee: reference/policies/flow-callout-policy#flow-variables
  # Its scope is the execution of the shared flow attached to the flow hook.
  Scenario: apigee.edge.flowhook.name is gone once the hook's shared flow has finished
    When I call the management API PUT /environments/test/flowhooks/PreProxyFlowHook with body:
      """
      {"sharedFlow": "hook-flow"}
      """
    And I send GET /orders
    Then the backend received a request with header "X-Hook-After" equal to "none"

  # Apigee: reference/policies/flow-callout-policy#flow-variables
  # apigee.edge.sharedflow.name: "During the shared flow execution ... The
  # value of the shared flow's name attribute."
  Scenario: apigee.edge.sharedflow.name is set in a shared flow run by a flow hook
    When I call the management API PUT /environments/test/flowhooks/PreProxyFlowHook with body:
      """
      {"sharedFlow": "hook-flow"}
      """
    And I send GET /orders
    Then the backend received a request with header "X-Shared-Flow" equal to "hook-flow"
