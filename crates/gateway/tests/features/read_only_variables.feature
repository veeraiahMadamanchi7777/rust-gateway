Feature: A bundle cannot change the variables Apigee marks read only
  The variables reference lists organization.name, environment.name,
  apiproxy.name, apiproxy.revision, proxy.name, messageid, the client.*
  and system.* variables, current.flow.name and target.name as "Read only".
  A policy that writes one of them fails and the variable keeps the value
  the gateway gave it. `AM-Show` copies some of them into request headers
  that the backend receives.

  Background:
    Given this policy XML:
      """
      <AssignMessage name="AM-Show">
        <Set>
          <Headers>
            <Header name="X-Proxy">{apiproxy.name}</Header>
            <Header name="X-Env">{environment.name}</Header>
            <Header name="X-Endpoint">{proxy.name}</Header>
            <Header name="X-Out">{out}</Header>
          </Headers>
        </Set>
        <IgnoreUnresolvedVariables>true</IgnoreUnresolvedVariables>
      </AssignMessage>
      """

  Rule: AssignMessage

    # Apigee: reference/variables-reference#apiproxy
    # Apigee: reference/policies/assign-message-policy#runtime-errors
    @assumed
    # Assumed: the variables reference marks apiproxy.name read only and AssignMessage documents SetVariableFailed ("not able to set a variable"); neither page says that writing a read-only variable raises it
    Scenario: An AssignVariable on a read-only variable raises SetVariableFailed
      Given this policy XML:
        """
        <AssignMessage name="AM-Rename">
          <AssignVariable>
            <Name>apiproxy.name</Name>
            <Value>other</Value>
          </AssignVariable>
        </AssignMessage>
        """
      And a proxy "ro" with base path "/ro" that runs "AM-Rename" on the request
      And the inline bundle is deployed to "test"
      When I send GET /ro
      Then the response status is 500
      And the fault code is "steps.assignmessage.SetVariableFailed"
      And the response body contains "apiproxy.name"
      And the backend received 0 requests

    # Apigee: reference/variables-reference#apiproxy
    # Apigee: reference/variables-reference#environment
    # Apigee: reference/variables-reference#proxy
    Scenario: Read-only variables keep their values after policies tried to write them
      Given this policy XML:
        """
        <AssignMessage name="AM-Proxy" continueOnError="true">
          <AssignVariable>
            <Name>apiproxy.name</Name>
            <Value>changed</Value>
          </AssignVariable>
        </AssignMessage>
        """
      And this policy XML:
        """
        <AssignMessage name="AM-Env" continueOnError="true">
          <AssignVariable>
            <Name>environment.name</Name>
            <Value>changed</Value>
          </AssignVariable>
        </AssignMessage>
        """
      And this policy XML:
        """
        <AssignMessage name="AM-Endpoint" continueOnError="true">
          <AssignVariable>
            <Name>proxy.name</Name>
            <Value>changed</Value>
          </AssignVariable>
        </AssignMessage>
        """
      And a proxy "ro" with base path "/ro" that runs "AM-Proxy, AM-Env, AM-Endpoint, AM-Show" on the request
      And the inline bundle is deployed to "test"
      When I send GET /ro
      Then the backend received a request with header "X-Proxy" equal to "ro"
      And the backend received a request with header "X-Env" equal to "test"
      And the backend received a request with header "X-Endpoint" equal to "default"

    # Apigee: reference/variables-reference#apiproxy
    # Apigee: reference/policies/quota-policy#identifier
    @assumed
    # Assumed: the Quota page says a policy without <Identifier> counts every call to the proxy together; that a proxy's counters stay its own when a bundle writes apiproxy.name follows from the variable being read only
    Scenario: A proxy that writes apiproxy.name still counts its quota in its own key space
      Given this policy XML:
        """
        <AssignMessage name="AM-Rename" continueOnError="true">
          <AssignVariable>
            <Name>apiproxy.name</Name>
            <Value>second</Value>
          </AssignVariable>
        </AssignMessage>
        """
      And this policy XML:
        """
        <Quota name="Q-One">
          <Allow count="1"/>
          <Interval>1</Interval>
          <TimeUnit>minute</TimeUnit>
        </Quota>
        """
      And a proxy "first" with base path "/first" that runs "AM-Rename, Q-One" on the request
      And the inline bundle is deployed to "test"
      And this policy XML:
        """
        <Quota name="Q-One">
          <Allow count="1"/>
          <Interval>1</Interval>
          <TimeUnit>minute</TimeUnit>
        </Quota>
        """
      And a proxy "second" with base path "/second" that runs "Q-One" on the request
      And the inline bundle is deployed to "test"
      When I send GET /first
      Then the response status is 200
      When I send GET /second
      Then the response status is 200

    @gateway-only
    Scenario: A bundle cannot skip the target by setting a variable of the gateway's own
      Given this policy XML:
        """
        <AssignMessage name="AM-Skip" continueOnError="true">
          <AssignVariable>
            <Name>gateway.skip_to_response</Name>
            <Value>true</Value>
          </AssignVariable>
        </AssignMessage>
        """
      And a proxy "ro" with base path "/ro" that runs "AM-Skip" on the request
      And the inline bundle is deployed to "test"
      When I send GET /ro
      Then the response status is 200
      And the backend received 1 request

    @gateway-only
    Scenario: A key value map read into a variable of the gateway's own does not skip the target
      Given this policy XML:
        """
        <KeyValueMapOperations name="KVM-Skip" mapIdentifier="flags" continueOnError="true">
          <Scope>environment</Scope>
          <Put override="true">
            <Key><Parameter>skip</Parameter></Key>
            <Value>true</Value>
          </Put>
          <Get assignTo="gateway.skip_to_response">
            <Key><Parameter>skip</Parameter></Key>
          </Get>
        </KeyValueMapOperations>
        """
      And a proxy "ro" with base path "/ro" that runs "KVM-Skip" on the request
      And the inline bundle is deployed to "test"
      When I send GET /ro
      Then the response status is 200
      And the backend received 1 request

  Rule: JavaScript

    # Apigee: reference/variables-reference#apiproxy
    # Apigee: reference/javascript-object-model#contextobjectreference-contextobjectmethods
    @assumed
    # Assumed: the object model page does not say what context.setVariable and removeVariable do with a read-only variable; they throw, as a failed set does in the other policies, and the variable is unchanged
    Scenario: context.setVariable and removeVariable on a read-only variable throw
      Given the resource file "jsc/rename.js":
        """
        var seen = [];
        try { context.setVariable("apiproxy.name", "other"); seen.push("set"); }
        catch (e) { seen.push("set refused"); }
        try { context.removeVariable("apiproxy.name"); seen.push("removed"); }
        catch (e) { seen.push("remove refused"); }
        context.setVariable("out", seen.join(","));
        """
      And this policy XML:
        """
        <Javascript name="JS-Rename" timeLimit="200">
          <ResourceURL>jsc://rename.js</ResourceURL>
        </Javascript>
        """
      And a proxy "ro" with base path "/ro" that runs "JS-Rename, AM-Show" on the request
      And the inline bundle is deployed to "test"
      When I send GET /ro
      Then the backend received a request with header "X-Out" equal to "set refused,remove refused"
      And the backend received a request with header "X-Proxy" equal to "ro"
