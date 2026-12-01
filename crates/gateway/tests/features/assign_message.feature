Feature: AssignMessage: the documented samples, unresolved variables and errors
  The numbered samples of the AssignMessage page, <IgnoreUnresolvedVariables>,
  the runtime faults and the deployment errors. The elements have their own
  files: assign_message_add_set, assign_message_copy, assign_message_remove,
  assign_message_variables and assign_message_assign_to. Sample 4 (dynamic
  content in a payload) is in payload_content.feature.

  # Apigee: reference/policies/assign-message-policy#1:-add-header
  Scenario: Sample 1 adds a header to the request
    Given this policy XML:
      """
      <AssignMessage name="AM-partner">
        <AssignVariable>
          <Name>verifyapikey.VAK-1.developer.app.partner-id</Name>
          <Value>p-42</Value>
        </AssignVariable>
      </AssignMessage>
      """
    And this policy XML:
      """
      <AssignMessage name="AM-add-headers-1">
        <Add>
          <Headers>
            <Header name="partner-id">{verifyapikey.VAK-1.developer.app.partner-id}</Header>
          </Headers>
        </Add>
        <AssignTo>request</AssignTo>
      </AssignMessage>
      """
    And a proxy "am" with base path "/am" that runs "AM-partner, AM-add-headers-1" on the request
    And the inline bundle is deployed to "test"
    When I send GET /am
    Then the response status is 200
    And the backend received a request with header "partner-id" equal to "p-42"

  # Apigee: reference/policies/assign-message-policy#2:-remove-payload
  Scenario: Sample 2 deletes the payload from the response
    Given this policy XML:
      """
      <AssignMessage name="AM-remove-1">
        <DisplayName>remove-1</DisplayName>
        <Remove>
          <Payload>true</Payload>
        </Remove>
        <AssignTo>response</AssignTo>
      </AssignMessage>
      """
    And a proxy "am" with base path "/am" that runs "" on the request and "AM-remove-1" on the response
    And the inline bundle is deployed to "test"
    And the backend responds with the header "X-Kept" set to "yes"
    And the backend responds with the body:
      """
      {"from":"backend"}
      """
    When I send GET /am
    Then the response status is 200
    And the response body is ""
    And the response header "X-Kept" is "yes"

  # Apigee: reference/policies/assign-message-policy#3:-modify-response
  Scenario: Sample 3 adds a header to the existing response
    Given this policy XML:
      """
      <AssignMessage name="AM-cache">
        <AssignVariable>
          <Name>lookupcache.LookupCache-1.cachehit</Name>
          <Value>true</Value>
        </AssignVariable>
      </AssignMessage>
      """
    And this policy XML:
      """
      <AssignMessage name="AM-modify-response">
        <Set>
          <Headers>
            <Header name="Cache-Hit">{lookupcache.LookupCache-1.cachehit}</Header>
          </Headers>
        </Set>
        <IgnoreUnresolvedVariables>false</IgnoreUnresolvedVariables>
        <AssignTo>response</AssignTo>
      </AssignMessage>
      """
    And a proxy "am" with base path "/am" that runs "AM-cache" on the request and "AM-modify-response" on the response
    And the inline bundle is deployed to "test"
    And the backend responds with the body:
      """
      from the target
      """
    When I send GET /am
    Then the response header "Cache-Hit" is "true"
    And the response body is "from the target"

  # Apigee: reference/policies/assign-message-policy#5:-remove-query-param
  Scenario: Sample 5 removes the apikey query parameter from the request
    Given this policy XML:
      """
      <AssignMessage name="AM-remove-query-param">
        <Remove>
          <QueryParams>
            <QueryParam name="apikey"/>
          </QueryParams>
        </Remove>
        <AssignTo>request</AssignTo>
      </AssignMessage>
      """
    And a proxy "am" with base path "/am" that runs "AM-remove-query-param" on the request
    And the inline bundle is deployed to "test"
    When I send GET /am?apikey=secret&city=paris
    Then the backend received a request without the query parameter "apikey"
    And the backend received a request with query parameter "city" equal to "paris"

  # Apigee: reference/policies/assign-message-policy#6:-setget-variables
  Scenario: Sample 6 sets variables, reads them and puts them in the response payload
    Given this policy XML:
      """
      <AssignMessage name="AM-set-variables">
          <!-- Create a variable named myAppSecret -->
          <AssignVariable>
              <Name>myAppSecret</Name>
              <Value>42</Value>
          </AssignVariable>
          <!-- Create a variable named config.environment -->
          <AssignVariable>
              <Name>config.environment</Name>
              <Value>test</Value>
          </AssignVariable>
          <!-- Create a variable named config.protocol -->
          <AssignVariable>
              <Name>config.protocol</Name>
              <Value>gopher</Value>
          </AssignVariable>
      </AssignMessage>
      """
    And this policy XML:
      """
      <AssignMessage continueOnError="false" enabled="true" name="get-variables">
        <AssignTo createNew="false" transport="http" type="request"/>
        <!-- Get the value of myAppSecret and create a new variable, secret -->
        <AssignVariable>
          <Name>secret</Name>
          <Ref>myAppSecret</Ref>
          <Value>0</Value>
        </AssignVariable>
        <!-- Get the value of config.environment and create a new variable, environment -->
        <AssignVariable>
          <Name>environment</Name>
          <Ref>config.environment</Ref>
          <Value>default</Value>
        </AssignVariable>
        <!-- Get the value of config.protocol and create a new variable, protocol -->
        <AssignVariable>
          <Name>protocol</Name>
          <Ref>config.protocol</Ref>
          <Value>default</Value>
        </AssignVariable>
        <IgnoreUnresolvedVariables>true</IgnoreUnresolvedVariables>
      </AssignMessage>
      """
    And this policy XML:
      """
      <AssignMessage continueOnError="false" enabled="true" name="put-em-in-the-payload">
        <DisplayName>put-em-in-the-payload</DisplayName>
        <Set>
          <Payload contentType="application/xml">
            <wrapper>
              <secret>{secret}</secret>
              <config>
                <environment>{environment}</environment>
                <protocol>{protocol}</protocol>
              </config>
            </wrapper>
          </Payload>
        </Set>
        <IgnoreUnresolvedVariables>true</IgnoreUnresolvedVariables>
        <AssignTo createNew="false" transport="http" type="response"/>
      </AssignMessage>
      """
    And a proxy "am" with base path "/am" that runs "AM-set-variables, get-variables" on the request and "put-em-in-the-payload" on the response
    And the inline bundle is deployed to "test"
    When I send GET /am
    Then the response header "Content-Type" is "application/xml"
    And the response body is:
      """
      <wrapper>
              <secret>42</secret>
              <config>
                <environment>test</environment>
                <protocol>gopher</protocol>
              </config>
            </wrapper>
      """

  # Apigee: reference/policies/assign-message-policy#assignmessage
  Scenario: The actions run in the order they are written
    Given this policy XML:
      """
      <AssignMessage name="AM-remove-then-set">
        <Remove>
          <Headers/>
        </Remove>
        <Set>
          <Headers>
            <Header name="X-Only">1</Header>
          </Headers>
        </Set>
      </AssignMessage>
      """
    And this policy XML:
      """
      <AssignMessage name="AM-set-then-remove">
        <Set>
          <Headers>
            <Header name="X-Gone">1</Header>
          </Headers>
        </Set>
        <Remove>
          <Headers>
            <Header name="X-Gone"/>
          </Headers>
        </Remove>
      </AssignMessage>
      """
    And a proxy "am" with base path "/am" that runs "AM-remove-then-set, AM-set-then-remove" on the request
    And the inline bundle is deployed to "test"
    And the request header "X-Client" is "abc"
    When I send GET /am
    Then the backend received a request with header "X-Only" equal to "1"
    And the backend received a request without the header "X-Client"
    And the backend received a request without the header "X-Gone"

  # Apigee: reference/policies/assign-message-policy#default-policy
  Scenario: The policy the Apigee UI inserts deploys and runs as it is
    Given this policy XML:
      """
      <AssignMessage continueOnError="false" enabled="true" name="assign-message-default">
        <DisplayName>Assign Message-1</DisplayName>
        <Properties/>
        <Copy source="request">
          <Headers/>
          <QueryParams/>
          <FormParams/>
          <Payload/>
          <Verb/>
          <StatusCode/>
          <Path/>
        </Copy>
        <Remove>
          <Headers>
            <Header name="h1"/>
          </Headers>
          <QueryParams>
            <QueryParam name="q1"/>
          </QueryParams>
          <FormParams>
            <FormParam name="f1"/>
          </FormParams>
          <Payload/>
        </Remove>
        <Add>
          <Headers/>
          <QueryParams/>
          <FormParams/>
        </Add>
        <Set>
          <Headers/>
          <QueryParams/>
          <FormParams/>
          <!-- <Verb>GET</Verb> -->
          <Path/>
        </Set>
        <AssignVariable>
          <Name>name</Name>
          <Value/>
          <Ref/>
        </AssignVariable>
        <IgnoreUnresolvedVariables>true</IgnoreUnresolvedVariables>
        <AssignTo createNew="false" transport="http" type="request"/>
      </AssignMessage>
      """
    And a proxy "am" with base path "/am" that runs "assign-message-default" on the request
    And the inline bundle is deployed to "test"
    When I send GET /am/things?q1=a&q2=b with headers:
      | name | value |
      | h1   | one   |
      | h2   | two   |
    Then the response status is 200
    And the backend received a GET request
    And the backend received a request without the header "h1"
    And the backend received a request with header "h2" equal to "two"
    And the backend received a request without the query parameter "q1"
    And the backend received a request with query parameter "q2" equal to "b"

  Rule: IgnoreUnresolvedVariables

    Background:
      Given this policy XML:
        """
        <AssignMessage name="AM-Default">
          <Set>
            <Headers>
              <Header name="new-header">{possibly-defined-variable}</Header>
            </Headers>
          </Set>
        </AssignMessage>
        """
      And this policy XML:
        """
        <AssignMessage name="AM-Set-Headers">
          <Set>
            <Headers>
              <Header name='new-header'>{possibly-defined-variable}</Header>
            </Headers>
          </Set>
          <IgnoreUnresolvedVariables>true</IgnoreUnresolvedVariables>
        </AssignMessage>
        """
      And this policy XML:
        """
        <AssignMessage name="AM-Strict">
          <Set>
            <Headers>
              <Header name="new-header">{possibly-defined-variable}</Header>
            </Headers>
          </Set>
          <IgnoreUnresolvedVariables>false</IgnoreUnresolvedVariables>
        </AssignMessage>
        """
      And this policy XML:
        """
        <AssignMessage name="AM-Define">
          <AssignVariable>
            <Name>possibly-defined-variable</Name>
            <Value>defined</Value>
          </AssignVariable>
        </AssignMessage>
        """

    # Apigee: reference/policies/assign-message-policy#ignoreunresolvedvariables
    # Apigee: reference/policies/assign-message-policy#runtime-errors
    Scenario: By default an unresolved variable stops processing with UnresolvedVariable
      Given a proxy "am" with base path "/am" that runs "AM-Default" on the request
      And the inline bundle is deployed to "test"
      When I send GET /am
      Then the response status is 500
      And the fault code is "steps.assignmessage.UnresolvedVariable"
      And the fault name is "UnresolvedVariable"
      And the backend received 0 requests

    # Apigee: reference/policies/assign-message-policy#ignoreunresolvedvariables
    Scenario: False stops processing on an unresolved variable
      Given a proxy "am" with base path "/am" that runs "AM-Strict" on the request
      And the inline bundle is deployed to "test"
      When I send GET /am
      Then the response status is 500
      And the fault code is "steps.assignmessage.UnresolvedVariable"

    # Apigee: reference/policies/assign-message-policy#example-1_21
    Scenario: True ignores the unresolved variable and no fault is thrown
      Given a proxy "am" with base path "/am" that runs "AM-Set-Headers" on the request
      And the inline bundle is deployed to "test"
      When I send GET /am
      Then the response status is 200
      And the backend received 1 request

    # Apigee: reference/policies/assign-message-policy#ignoreunresolvedvariables
    Scenario: A variable that resolves is used whatever the setting
      Given a proxy "am" with base path "/am" that runs "AM-Define, AM-Strict" on the request
      And the inline bundle is deployed to "test"
      When I send GET /am
      Then the response status is 200
      And the backend received a request with header "new-header" equal to "defined"

    @assumed
    # Assumed: the page says no fault is thrown; that the unresolved reference renders as an empty string is not stated
    Scenario: An ignored unresolved variable renders as nothing
      Given this policy XML:
        """
        <AssignMessage name="AM-Around">
          <Set>
            <Headers>
              <Header name="new-header">[{possibly-defined-variable}]</Header>
            </Headers>
          </Set>
          <IgnoreUnresolvedVariables>true</IgnoreUnresolvedVariables>
        </AssignMessage>
        """
      And a proxy "am" with base path "/am" that runs "AM-Around" on the request
      And the inline bundle is deployed to "test"
      When I send GET /am
      Then the backend received a request with header "new-header" equal to "[]"

    # Apigee: reference/policies/assign-message-policy#ignoreunresolvedvariables
    Scenario: continueOnError lets the flow go on after the fault
      Given this policy XML:
        """
        <AssignMessage name="AM-Continue" continueOnError="true">
          <Set>
            <Headers>
              <Header name="new-header">{possibly-defined-variable}</Header>
            </Headers>
          </Set>
        </AssignMessage>
        """
      And a proxy "am" with base path "/am" that runs "AM-Continue" on the request
      And the inline bundle is deployed to "test"
      When I send GET /am
      Then the response status is 200
      And the backend received a request without the header "new-header"

  Rule: Runtime errors

    Background:
      Given this policy XML:
        """
        <AssignMessage name="AM-Text">
          <AssignVariable>
            <Name>some.text</Name>
            <Value>just a string</Value>
          </AssignVariable>
        </AssignMessage>
        """
      And this policy XML:
        """
        <AssignMessage name="AM-SetResponse">
          <Copy source="some.text">
            <Headers/>
          </Copy>
        </AssignMessage>
        """
      And this policy XML:
        """
        <AssignMessage name="AM-SetVar">
          <AssignVariable>
            <Name>copied</Name>
            <Ref>no.such.variable</Ref>
          </AssignVariable>
          <IgnoreUnresolvedVariables>false</IgnoreUnresolvedVariables>
        </AssignMessage>
        """
      And this policy XML:
        """
        <AssignMessage name="AM-CustomNonMessageTypeErrorResponse">
          <Set>
            <Payload contentType="text/plain">non-message {fault.name} {assignmessage.AM-SetResponse.failed}</Payload>
            <StatusCode>400</StatusCode>
          </Set>
        </AssignMessage>
        """
      And this policy XML:
        """
        <AssignMessage name="AM-CustomSetVariableErrorResponse">
          <Set>
            <Payload contentType="text/plain">set-variable {fault.name} {assignmessage.AM-SetVar.failed}</Payload>
            <StatusCode>422</StatusCode>
          </Set>
        </AssignMessage>
        """

    # Apigee: reference/policies/assign-message-policy#runtime-errors
    # Apigee: reference/policies/assign-message-policy#example-error-response
    Scenario: A Copy source that is not a message raises VariableOfNonMsgType
      Given a proxy "am" with base path "/am" that runs "AM-Text, AM-SetResponse" on the request
      And the inline bundle is deployed to "test"
      When I send GET /am
      Then the response status is 500
      And the fault code is "steps.assignmessage.VariableOfNonMsgType"
      And the fault name is "VariableOfNonMsgType"
      And the fault string is "AssignMessage[AM-SetResponse]: value of variable is not of type Message"

    # Apigee: reference/policies/assign-message-policy#runtime-errors
    @assumed
    # Assumed: the page gives the code and status of SetVariableFailed and says the fault string names the unresolved variable; that an <AssignVariable> whose <Ref> does not resolve and has no <Value> is what raises it is not stated
    Scenario: An AssignVariable that cannot get its value raises SetVariableFailed
      Given a proxy "am" with base path "/am" that runs "AM-SetVar" on the request
      And the inline bundle is deployed to "test"
      When I send GET /am
      Then the response status is 500
      And the fault code is "steps.assignmessage.SetVariableFailed"
      And the fault name is "SetVariableFailed"
      And the response body contains "no.such.variable"

    # Apigee: reference/policies/assign-message-policy#fault-variables
    # Apigee: reference/policies/assign-message-policy#example-fault-rule
    Scenario: The documented fault rule answers a VariableOfNonMsgType fault
      Given a proxy "am" with base path "/am" that runs "AM-Text, AM-SetResponse" on the request
      And this proxy endpoint XML:
        """
        <ProxyEndpoint name="default">
          <FaultRules>
            <FaultRule name="Assign Message Faults">
                <Step>
                    <Name>AM-CustomNonMessageTypeErrorResponse</Name>
                    <Condition>(fault.name Matches "VariableOfNonMsgType") </Condition>
                </Step>
                <Step>
                    <Name>AM-CustomSetVariableErrorResponse</Name>
                    <Condition>(fault.name = "SetVariableFailed")</Condition>
                </Step>
                <Condition>(assignmessage.failed = true) </Condition>
            </FaultRule>
          </FaultRules>
          <PreFlow name="PreFlow">
            <Request>
              <Step><Name>AM-Text</Name></Step>
              <Step><Name>AM-SetResponse</Name></Step>
            </Request>
          </PreFlow>
          <HTTPProxyConnection><BasePath>/am</BasePath></HTTPProxyConnection>
          <RouteRule name="default"><TargetEndpoint>default</TargetEndpoint></RouteRule>
        </ProxyEndpoint>
        """
      And the inline bundle is deployed to "test"
      When I send GET /am
      Then the response status is 400
      And the response body is "non-message VariableOfNonMsgType true"

    # Apigee: reference/policies/assign-message-policy#fault-variables
    # Apigee: reference/policies/assign-message-policy#example-fault-rule
    Scenario: The documented fault rule answers a SetVariableFailed fault
      Given a proxy "am" with base path "/am" that runs "AM-SetVar" on the request
      And this proxy endpoint XML:
        """
        <ProxyEndpoint name="default">
          <FaultRules>
            <FaultRule name="Assign Message Faults">
                <Step>
                    <Name>AM-CustomNonMessageTypeErrorResponse</Name>
                    <Condition>(fault.name Matches "VariableOfNonMsgType") </Condition>
                </Step>
                <Step>
                    <Name>AM-CustomSetVariableErrorResponse</Name>
                    <Condition>(fault.name = "SetVariableFailed")</Condition>
                </Step>
                <Condition>(assignmessage.failed = true) </Condition>
            </FaultRule>
          </FaultRules>
          <PreFlow name="PreFlow">
            <Request>
              <Step><Name>AM-SetVar</Name></Step>
            </Request>
          </PreFlow>
          <HTTPProxyConnection><BasePath>/am</BasePath></HTTPProxyConnection>
          <RouteRule name="default"><TargetEndpoint>default</TargetEndpoint></RouteRule>
        </ProxyEndpoint>
        """
      And the inline bundle is deployed to "test"
      When I send GET /am
      Then the response status is 422
      And the response body is "set-variable SetVariableFailed true"

  Rule: Deployment errors

    # Apigee: reference/policies/assign-message-policy#deployment-errors
    Scenario: Index 0 in a Copy is refused with InvalidIndex
      Given this policy XML:
        """
        <AssignMessage name="AM-copy-index-0">
          <Copy source="request">
            <Headers>
              <Header name="h3.0"/>
            </Headers>
          </Copy>
          <AssignTo createNew="true" transport="http" type="request">MyCustomRequest</AssignTo>
        </AssignMessage>
        """
      And a proxy "am" with base path "/am" that runs "AM-copy-index-0" on the request
      When I deploy the inline bundle to "test"
      Then the deployment is refused
      And the deployment error mentions "InvalidIndex"
      And the deployment error mentions "AM-copy-index-0"

    # Apigee: reference/policies/assign-message-policy#deployment-errors
    Scenario: A negative index in a Remove is refused with InvalidIndex
      Given this policy XML:
        """
        <AssignMessage name="AM-remove-index-negative">
          <Remove>
            <QueryParams>
              <QueryParam name="qp3.-1"/>
            </QueryParams>
          </Remove>
        </AssignMessage>
        """
      And a proxy "am" with base path "/am" that runs "AM-remove-index-negative" on the request
      When I deploy the inline bundle to "test"
      Then the deployment is refused
      And the deployment error mentions "InvalidIndex"

    # Apigee: reference/policies/assign-message-policy#deployment-errors
    Scenario: An AssignVariable without a Name is refused with InvalidVariableName
      Given this policy XML:
        """
        <AssignMessage name="AM-no-name">
          <AssignVariable>
            <Value>42</Value>
          </AssignVariable>
        </AssignMessage>
        """
      And a proxy "am" with base path "/am" that runs "AM-no-name" on the request
      When I deploy the inline bundle to "test"
      Then the deployment is refused
      And the deployment error mentions "InvalidVariableName"

    # Apigee: reference/policies/assign-message-policy#deployment-errors
    Scenario: An AssignVariable with an empty Name is refused with InvalidVariableName
      Given this policy XML:
        """
        <AssignMessage name="AM-empty-name">
          <AssignVariable>
            <Name></Name>
            <Value>42</Value>
          </AssignVariable>
        </AssignMessage>
        """
      And a proxy "am" with base path "/am" that runs "AM-empty-name" on the request
      When I deploy the inline bundle to "test"
      Then the deployment is refused
      And the deployment error mentions "InvalidVariableName"

    # Apigee: reference/policies/assign-message-policy#deployment-errors
    @assumed
    # Assumed: the page says only "A payload specified in the policy is invalid"; a payload that calls a template function that does not exist is taken as such a payload
    Scenario: A payload that cannot be read as a message template is refused with InvalidPayload
      Given this policy XML:
        """
        <AssignMessage name="AM-bad-payload">
          <Set>
            <Payload contentType="text/plain">{noSuchFunction(request.verb)}</Payload>
          </Set>
        </AssignMessage>
        """
      And a proxy "am" with base path "/am" that runs "AM-bad-payload" on the request
      When I deploy the inline bundle to "test"
      Then the deployment is refused
      And the deployment error mentions "InvalidPayload"

  Rule: What this gateway does not do is refused by name

    @gateway-only
    Scenario: AssignVariable with PropertySetRef is refused at deployment
      Given this policy XML:
        """
        <AssignMessage async="false" continueOnError="false" enabled="true" name="assignMessage">
          <DisplayName>Assign Message-1</DisplayName>
          <Properties/>
          <AssignVariable>
            <Name>flow_variable</Name>
            <PropertySetRef>{request.header.propset_name}.{request.header.propset_key}</PropertySetRef>
          </AssignVariable>
        </AssignMessage>
        """
      And a proxy "am" with base path "/am" that runs "assignMessage" on the request
      When I deploy the inline bundle to "test"
      Then the deployment is refused
      And the deployment error mentions "PropertySetRef"
      And the deployment error mentions "assignMessage"

    @gateway-only
    Scenario: migrate-check lists a policy with PropertySetRef as unsupported
      Given this policy XML:
        """
        <AssignMessage name="AM-PropSet">
          <AssignVariable>
            <Name>flow_variable</Name>
            <PropertySetRef>{request.header.propset_name}.key1</PropertySetRef>
          </AssignVariable>
        </AssignMessage>
        """
      And a proxy "am" with base path "/am" that runs "AM-PropSet" on the request
      When I run migrate-check on the inline bundle
      Then the migration report lists "AM-PropSet" as "unsupported"
      And the migration report mentions "PropertySetRef"
      And the migrate-check exit code is 1

    @gateway-only
    Scenario: Set with Authentication is refused at deployment
      Given this policy XML:
        """
        <AssignMessage name="AM-Google-Token">
          <Set>
            <Authentication>
              <HeaderName>Authorization</HeaderName>
              <GoogleAccessToken>
                <Scopes>
                  <Scope>https://www.googleapis.com/auth/cloud-platform</Scope>
                </Scopes>
              </GoogleAccessToken>
            </Authentication>
          </Set>
        </AssignMessage>
        """
      And a proxy "am" with base path "/am" that runs "AM-Google-Token" on the request
      When I deploy the inline bundle to "test"
      Then the deployment is refused
      And the deployment error mentions "Authentication"

    @gateway-only
    Scenario: A policy that uses only what the gateway reads is reported as supported
      Given this policy XML:
        """
        <AssignMessage name="AM-Everything">
          <AssignTo createNew="false" transport="http" type="request"/>
          <Set>
            <Headers>
              <Header name="X-A">1</Header>
            </Headers>
            <Verb>GET</Verb>
            <Version>1.1</Version>
          </Set>
          <Copy source="request">
            <Version>true</Version>
          </Copy>
          <IgnoreUnresolvedVariables>true</IgnoreUnresolvedVariables>
        </AssignMessage>
        """
      And a proxy "am" with base path "/am" that runs "AM-Everything" on the request
      When I run migrate-check on the inline bundle
      Then the migration report lists "AM-Everything" as "supported"
