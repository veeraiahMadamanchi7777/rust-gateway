Feature: RaiseFault
  RaiseFault stops the flow and returns the fault response it describes.
  <FaultResponse> takes the same settings as AssignMessage.

  # Apigee: reference/policies/raise-fault-policy#return-faultresponse
  Scenario: The first sample returns a 404 with no payload
    Given this policy XML:
      """
      <RaiseFault name="404">
       <IgnoreUnresolvedVariables>true</IgnoreUnresolvedVariables>
       <FaultResponse>
         <Set>
           <StatusCode>404</StatusCode>
         </Set>
       </FaultResponse>
      </RaiseFault>
      """
    And a proxy "rf" with base path "/rf" that runs "404" on the request
    And the inline bundle is deployed to "test"
    When I send GET /rf
    Then the response status is 404
    And the response body is ""

  # Apigee: reference/policies/raise-fault-policy
  Scenario: No further policy runs and the target is not called
    Given this policy XML:
      """
      <RaiseFault name="404">
       <FaultResponse>
         <Set>
           <StatusCode>404</StatusCode>
         </Set>
       </FaultResponse>
      </RaiseFault>
      """
    And this policy XML:
      """
      <AssignMessage name="AM-After">
        <Set>
          <Headers>
            <Header name="X-After">ran</Header>
          </Headers>
        </Set>
        <AssignTo>response</AssignTo>
      </AssignMessage>
      """
    And a proxy "rf" with base path "/rf" that runs "404, AM-After" on the request and "AM-After" on the response
    And the inline bundle is deployed to "test"
    When I send GET /rf
    Then the response status is 404
    And the response header "X-After" is absent
    And the backend received 0 requests

  # Apigee: reference/policies/raise-fault-policy#return-faultresponse-payload
  Scenario: The second sample returns a payload, the status of the response and the fault name in a header
    Given this policy XML:
      """
      <RaiseFault name="RF-First">
        <FaultResponse>
          <Set>
            <StatusCode>503</StatusCode>
          </Set>
        </FaultResponse>
      </RaiseFault>
      """
    And this policy XML:
      """
      <RaiseFault name="ExceptionHandler">
       <IgnoreUnresolvedVariables>true</IgnoreUnresolvedVariables>
       <FaultResponse>
         <Set>
           <Payload contentType="text/xml">
             <root>Please contact support@company.com</root>
           </Payload>
           <StatusCode>{response.status.code}</StatusCode>
         </Set>
         <Add>
           <Headers>
             <Header name="FaultHeader">{fault.name}</Header>
           </Headers>
         </Add>
       </FaultResponse>
      </RaiseFault>
      """
    And a proxy "rf" with base path "/rf" that runs "RF-First" on the request
    And this proxy endpoint XML:
      """
      <ProxyEndpoint name="default">
        <FaultRules>
          <FaultRule name="handler">
            <Step><Name>ExceptionHandler</Name></Step>
          </FaultRule>
        </FaultRules>
        <PreFlow name="PreFlow">
          <Request>
            <Step><Name>RF-First</Name></Step>
          </Request>
        </PreFlow>
        <HTTPProxyConnection><BasePath>/rf</BasePath></HTTPProxyConnection>
        <RouteRule name="default"><TargetEndpoint>default</TargetEndpoint></RouteRule>
      </ProxyEndpoint>
      """
    And the inline bundle is deployed to "test"
    When I send GET /rf
    Then the response status is 503
    And the response header "Content-Type" is "text/xml"
    And the response header "FaultHeader" is "RaiseFault"
    And the response body is "<root>Please contact support@company.com</root>"

  # Apigee: reference/policies/raise-fault-policy#example-use-of-raisefault
  Scenario: The fault is raised when the zipcode query parameter is missing
    Given this policy XML:
      """
      <RaiseFault name='RF-Error-MissingQueryParam'>
        <IgnoreUnresolvedVariables>true</IgnoreUnresolvedVariables>
        <FaultResponse>
          <Set>
            <Payload contentType='application/json'>{
        "error" : {
          "code" : 400.02,
          "message" : "invalid request. Pass a zipcode queryparam."
        }
      }
      </Payload>
            <StatusCode>400</StatusCode>
          </Set>
        </FaultResponse>
      </RaiseFault>
      """
    And a proxy "rf" with base path "/rf" that runs "" on the request
    And this proxy endpoint XML:
      """
      <ProxyEndpoint name="default">
        <Flows>
          <Flow name="flow-1">
            <Request>
              <Step>
                  <Name>RF-Error-MissingQueryParam</Name>
                  <Condition>request.queryparam.zipcode = null</Condition>
              </Step>
             </Request>
             <Condition>(proxy.pathsuffix MatchesPath "/locations") and (request.verb = "GET")</Condition>
          </Flow>
        </Flows>
        <HTTPProxyConnection><BasePath>/rf</BasePath></HTTPProxyConnection>
        <RouteRule name="default"><TargetEndpoint>default</TargetEndpoint></RouteRule>
      </ProxyEndpoint>
      """
    And the inline bundle is deployed to "test"
    When I send GET /rf/locations
    Then the response status is 400
    And the response header "Content-Type" is "application/json"
    And the response JSON at "error.message" is "invalid request. Pass a zipcode queryparam."
    And the response body is:
      """
      {
        "error" : {
          "code" : 400.02,
          "message" : "invalid request. Pass a zipcode queryparam."
        }
      }
      """
    When I send GET /rf/locations?zipcode=94103
    Then the response status is 200

  Rule: The fault and its variables

    Background:
      Given this policy XML:
        """
        <RaiseFault name="Raise-Fault-1">
        </RaiseFault>
        """
      And this policy XML:
        """
        <AssignMessage name="AM-Fault-Variables">
          <Set>
            <Payload contentType="text/plain">name=[{fault.name}] type=[{fault.type}] category=[{fault.category}] failed=[{raisefault.Raise-Fault-1.failed}]</Payload>
          </Set>
          <IgnoreUnresolvedVariables>false</IgnoreUnresolvedVariables>
        </AssignMessage>
        """

    # Apigee: reference/policies/raise-fault-policy#runtime-errors
    # Apigee: reference/policies/raise-fault-policy#shortfaultreason
    Scenario: Without a fault response the fault is steps.raisefault.RaiseFault with status 500
      Given a proxy "rf" with base path "/rf" that runs "Raise-Fault-1" on the request
      And the inline bundle is deployed to "test"
      When I send GET /rf
      Then the response status is 500
      And the fault code is "steps.raisefault.RaiseFault"
      And the fault name is "RaiseFault"
      And the fault string is "Raising fault. Fault name : Raise-Fault-1"

    # Apigee: reference/policies/raise-fault-policy#shortfaultreason
    Scenario: ShortFaultReason false keeps the long fault string
      Given this policy XML:
        """
        <RaiseFault name="Raise-Fault-Long">
          <ShortFaultReason>false</ShortFaultReason>
        </RaiseFault>
        """
      And a proxy "rf" with base path "/rf" that runs "Raise-Fault-Long" on the request
      And the inline bundle is deployed to "test"
      When I send GET /rf
      Then the fault string is "Raising fault. Fault name : Raise-Fault-Long"

    # Apigee: reference/policies/raise-fault-policy#shortfaultreason
    Scenario: ShortFaultReason true shortens the fault string to the policy name
      Given this policy XML:
        """
        <RaiseFault name="Raise-Fault-Short">
          <ShortFaultReason>true</ShortFaultReason>
        </RaiseFault>
        """
      And a proxy "rf" with base path "/rf" that runs "Raise-Fault-Short" on the request
      And the inline bundle is deployed to "test"
      When I send GET /rf
      Then the response status is 500
      And the fault string is "Raise-Fault-Short"
      And the fault code is "steps.raisefault.RaiseFault"

    # Apigee: reference/policies/raise-fault-policy#flowvariables
    # Apigee: reference/policies/raise-fault-policy#fault-variables
    Scenario: fault.name is RaiseFault, fault.type and fault.category are empty strings and the failed variable is true
      Given a proxy "rf" with base path "/rf" that runs "Raise-Fault-1" on the request
      And this proxy endpoint XML:
        """
        <ProxyEndpoint name="default">
          <FaultRules>
            <FaultRule name="raised">
              <Step><Name>AM-Fault-Variables</Name></Step>
              <Condition>(fault.name = "RaiseFault") and (raisefault.Raise-Fault-1.failed = true)</Condition>
            </FaultRule>
          </FaultRules>
          <PreFlow name="PreFlow">
            <Request>
              <Step><Name>Raise-Fault-1</Name></Step>
            </Request>
          </PreFlow>
          <HTTPProxyConnection><BasePath>/rf</BasePath></HTTPProxyConnection>
          <RouteRule name="default"><TargetEndpoint>default</TargetEndpoint></RouteRule>
        </ProxyEndpoint>
        """
      And the inline bundle is deployed to "test"
      When I send GET /rf
      Then the response status is 500
      And the response body is "name=[RaiseFault] type=[] category=[] failed=[true]"

    # Apigee: reference/policies/raise-fault-policy#raisefaultattributes
    Scenario: A disabled RaiseFault raises nothing
      Given this policy XML:
        """
        <RaiseFault async="false" continueOnError="false" enabled="false" name="Raise-Fault-Off">
          <DisplayName>RaiseFault off</DisplayName>
          <FaultResponse>
            <Set>
              <StatusCode>404</StatusCode>
            </Set>
          </FaultResponse>
        </RaiseFault>
        """
      And a proxy "rf" with base path "/rf" that runs "Raise-Fault-Off" on the request
      And the inline bundle is deployed to "test"
      When I send GET /rf
      Then the response status is 200

  Rule: IgnoreUnresolvedVariables

    # Apigee: reference/policies/raise-fault-policy#ignoreunresolvedvariableselement
    Scenario: By default an unresolved variable is ignored and the fault response is returned
      Given this policy XML:
        """
        <RaiseFault name="RF-Default">
          <FaultResponse>
            <Set>
              <Payload contentType="text/plain">[{no.such.variable}]</Payload>
              <StatusCode>418</StatusCode>
            </Set>
          </FaultResponse>
        </RaiseFault>
        """
      And a proxy "rf" with base path "/rf" that runs "RF-Default" on the request
      And the inline bundle is deployed to "test"
      When I send GET /rf
      Then the response status is 418
      And the response body is "[]"

    # Apigee: reference/policies/raise-fault-policy#ignoreunresolvedvariableselement
    Scenario: True ignores an unresolved variable
      Given this policy XML:
        """
        <RaiseFault name="RF-Lenient">
          <IgnoreUnresolvedVariables>true</IgnoreUnresolvedVariables>
          <FaultResponse>
            <Set>
              <Payload contentType="text/plain">[{no.such.variable}]</Payload>
              <StatusCode>418</StatusCode>
            </Set>
          </FaultResponse>
        </RaiseFault>
        """
      And a proxy "rf" with base path "/rf" that runs "RF-Lenient" on the request
      And the inline bundle is deployed to "test"
      When I send GET /rf
      Then the response status is 418
      And the response body is "[]"

    # Apigee: reference/policies/raise-fault-policy#runtime-errors
    @assumed
    # Assumed: the page does not say what is returned when IgnoreUnresolvedVariables is false and a variable does not resolve; the configured response is dropped and the policy's own fault (steps.raisefault.RaiseFault, 500) names the variable
    Scenario: False makes an unresolved variable fail the fault response
      Given this policy XML:
        """
        <RaiseFault name="RF-Strict">
          <IgnoreUnresolvedVariables>false</IgnoreUnresolvedVariables>
          <FaultResponse>
            <Set>
              <Payload contentType="text/plain">[{no.such.variable}]</Payload>
              <StatusCode>418</StatusCode>
            </Set>
          </FaultResponse>
        </RaiseFault>
        """
      And a proxy "rf" with base path "/rf" that runs "RF-Strict" on the request
      And the inline bundle is deployed to "test"
      When I send GET /rf
      Then the response status is 500
      And the fault code is "steps.raisefault.RaiseFault"
      And the response body contains "no.such.variable"

  Rule: FaultResponse

    # Apigee: reference/policies/raise-fault-policy#faultresponseelement-assignvar
    Scenario: A variable assigned in the fault response is read later in the policy and by a fault rule
      Given this policy XML:
        """
        <RaiseFault name="RF-Assign">
          <FaultResponse>
            <AssignVariable>
              <Name>myFaultVar</Name>
              <Value>42</Value>
            </AssignVariable>
            <Set>
              <Headers>
                <Header name="in-policy">{myFaultVar}</Header>
              </Headers>
              <StatusCode>400</StatusCode>
            </Set>
          </FaultResponse>
        </RaiseFault>
        """
      And this policy XML:
        """
        <AssignMessage enabled="true" name="Assign-Message-1">
          <Add>
            <Headers>
              <Header name="newvar">{myFaultVar}</Header>
            </Headers>
          </Add>
          <IgnoreUnresolvedVariables>false</IgnoreUnresolvedVariables>
        </AssignMessage>
        """
      And a proxy "rf" with base path "/rf" that runs "RF-Assign" on the request
      And this proxy endpoint XML:
        """
        <ProxyEndpoint name="default">
          <FaultRules>
            <FaultRule name="raised">
              <Step><Name>Assign-Message-1</Name></Step>
            </FaultRule>
          </FaultRules>
          <PreFlow name="PreFlow">
            <Request>
              <Step><Name>RF-Assign</Name></Step>
            </Request>
          </PreFlow>
          <HTTPProxyConnection><BasePath>/rf</BasePath></HTTPProxyConnection>
          <RouteRule name="default"><TargetEndpoint>default</TargetEndpoint></RouteRule>
        </ProxyEndpoint>
        """
      And the inline bundle is deployed to "test"
      When I send GET /rf
      Then the response status is 400
      And the response header "in-policy" is "42"
      And the response header "newvar" is "42"

    # Apigee: reference/policies/raise-fault-policy#faultresponseelement-faultresponseaddheaderselement
    Scenario: Add/Headers adds a header from a message template, and an empty Headers adds none
      Given this policy XML:
        """
        <RaiseFault name="RF-Add">
          <FaultResponse>
            <Add>
              <Headers/>
            </Add>
            <Add>
                <Headers>
                    <Header name="user-agent">{request.header.user-agent}</Header>
                    <Header name="X-Tag">one</Header>
                    <Header name="X-Tag">two</Header>
                </Headers>
            </Add>
          </FaultResponse>
        </RaiseFault>
        """
      And a proxy "rf" with base path "/rf" that runs "RF-Add" on the request
      And the inline bundle is deployed to "test"
      And the request header "User-Agent" is "curl/8.5"
      When I send GET /rf
      Then the response status is 500
      And the response header "user-agent" is "curl/8.5"
      And the response header "X-Tag" has the values "one, two"

    # Apigee: reference/policies/raise-fault-policy#faultresponseelement-faultresponsecopyelement
    # Apigee: reference/policies/raise-fault-policy#faultresponseelement-faultresponsecopyheaderselement
    Scenario: Copy/Headers copies a named header, or all of them when empty
      Given this policy XML:
        """
        <RaiseFault name="RF-Copy-One">
          <FaultResponse>
            <Copy source='request'>
                <Headers>
                    <Header name="headerName"/>
                </Headers>
            </Copy>
          </FaultResponse>
        </RaiseFault>
        """
      And this policy XML:
        """
        <RaiseFault name="RF-Copy-All">
          <FaultResponse>
            <Copy source="request">
                <Headers/>
                <StatusCode/>
            </Copy>
          </FaultResponse>
        </RaiseFault>
        """
      And a proxy "rf" with base path "/rf" that runs "" on the request
      And this proxy endpoint XML:
        """
        <ProxyEndpoint name="default">
          <Flows>
            <Flow name="one">
              <Request><Step><Name>RF-Copy-One</Name></Step></Request>
              <Condition>proxy.pathsuffix MatchesPath "/one"</Condition>
            </Flow>
            <Flow name="all">
              <Request><Step><Name>RF-Copy-All</Name></Step></Request>
              <Condition>proxy.pathsuffix MatchesPath "/all"</Condition>
            </Flow>
          </Flows>
          <HTTPProxyConnection><BasePath>/rf</BasePath></HTTPProxyConnection>
          <RouteRule name="default"><TargetEndpoint>default</TargetEndpoint></RouteRule>
        </ProxyEndpoint>
        """
      And the inline bundle is deployed to "test"
      And the request header "headerName" is "wanted"
      And the request header "other" is "too"
      When I send GET /rf/one
      Then the response status is 500
      And the response header "headerName" is "wanted"
      And the response header "other" is absent
      When I send GET /rf/all
      Then the response status is 500
      And the response header "headerName" is "wanted"
      And the response header "other" is "too"

    # Apigee: reference/policies/raise-fault-policy#faultresponseelement-faultresponsecopyheaderselement
    Scenario: Copy/Headers copies the second value of a header by index
      Given this policy XML:
        """
        <RaiseFault name="RF-Copy-Index">
          <FaultResponse>
            <Copy source='request'>
                <Headers>
                  <Header name="h1"/>
                  <Header name="h2"/>
                  <Header name="h3.2"/>
                </Headers>
            </Copy>
          </FaultResponse>
        </RaiseFault>
        """
      And a proxy "rf" with base path "/rf" that runs "RF-Copy-Index" on the request
      And the inline bundle is deployed to "test"
      When I send GET /rf with headers:
        | name | value  |
        | h1   | one    |
        | h2   | two    |
        | h3   | first  |
        | h3   | second |
      Then the response header "h1" is "one"
      And the response header "h2" is "two"
      And the response header "h3" has the values "second"

    # Apigee: reference/policies/raise-fault-policy#faultresponseelement-faultresponsecopystatuscodeelement
    Scenario: Copy/StatusCode copies the status code of the response to the error message
      Given this policy XML:
        """
        <RaiseFault name="RF-Copy-Status">
          <FaultResponse>
            <Copy source='response'>
                <StatusCode>404</StatusCode>
            </Copy>
          </FaultResponse>
        </RaiseFault>
        """
      And a proxy "rf" with base path "/rf" that runs "" on the request and "RF-Copy-Status" on the response
      And the inline bundle is deployed to "test"
      And the backend responds with status 202
      When I send GET /rf
      Then the response status is 202
      And the response body is ""

    # Apigee: reference/policies/raise-fault-policy#faultresponseelement-faultresponseremoveheaderselement
    Scenario: Remove/Headers removes a named header and the second value of another
      Given this policy XML:
        """
        <RaiseFault name="RF-Remove">
          <FaultResponse>
            <Copy source="request">
              <Headers/>
            </Copy>
            <Remove>
                <Headers>
                  <Header name="h1"/>
                  <Header name="h2"/>
                  <Header name="h3.2"/>
                </Headers>
            </Remove>
          </FaultResponse>
        </RaiseFault>
        """
      And a proxy "rf" with base path "/rf" that runs "RF-Remove" on the request
      And the inline bundle is deployed to "test"
      When I send GET /rf with headers:
        | name | value  |
        | h1   | one    |
        | h3   | first  |
        | h3   | second |
        | h4   | four   |
      Then the response header "h1" is absent
      And the response header "h3" has the values "first"
      And the response header "h4" is "four"

    # Apigee: reference/policies/raise-fault-policy#faultresponseelement-faultresponseremoveheaderselement
    Scenario: An empty Remove/Headers removes all the headers
      Given this policy XML:
        """
        <RaiseFault name="RF-Remove-All">
          <FaultResponse>
            <Set>
              <Headers>
                <Header name="X-Set">1</Header>
              </Headers>
            </Set>
            <Remove>
              <Headers/>
            </Remove>
            <Set>
              <StatusCode>409</StatusCode>
            </Set>
          </FaultResponse>
        </RaiseFault>
        """
      And a proxy "rf" with base path "/rf" that runs "RF-Remove-All" on the request
      And the inline bundle is deployed to "test"
      When I send GET /rf
      Then the response status is 409
      And the response header "X-Set" is absent

    # Apigee: reference/policies/raise-fault-policy#faultresponseelement-faultresponsesetheaderselement
    # Apigee: reference/policies/raise-fault-policy#faultresponseelement-faultresponsesetelement
    Scenario: Set/Headers sets a header from a message template, and an empty Headers sets none
      Given this policy XML:
        """
        <RaiseFault name="RF-Set-Headers">
          <FaultResponse>
            <Set>
                <Headers/>
                <Payload> </Payload>
                <StatusCode/>
            </Set>
            <Set>
                <Headers>
                    <Header name="user-agent">{request.header.user-agent}</Header>
                </Headers>
            </Set>
          </FaultResponse>
        </RaiseFault>
        """
      And a proxy "rf" with base path "/rf" that runs "RF-Set-Headers" on the request
      And the inline bundle is deployed to "test"
      And the request header "User-Agent" is "curl/8.5"
      When I send GET /rf
      Then the response status is 500
      And the response header "user-agent" is "curl/8.5"
      And the response body is ""

    # Apigee: reference/policies/raise-fault-policy#faultresponseelement-faultresponsesetpayloadelement
    # Apigee: reference/policies/raise-fault-policy#faultresponseelement-faultresponsesetstatuscodeelement
    Scenario: Set/Payload sets a text payload with its content type, and Set/StatusCode the status
      Given this policy XML:
        """
        <RaiseFault name="RF-Text">
          <FaultResponse>
            <Set>
                <Payload contentType="text/plain">test1234</Payload>
            </Set>
            <Set>
                <StatusCode>404</StatusCode>
            </Set>
          </FaultResponse>
        </RaiseFault>
        """
      And a proxy "rf" with base path "/rf" that runs "RF-Text" on the request
      And the inline bundle is deployed to "test"
      When I send GET /rf
      Then the response status is 404
      And the response header "Content-Type" is "text/plain"
      And the response body is "test1234"

    # Apigee: reference/policies/raise-fault-policy#faultresponseelement-faultresponsesetpayloadelement
    Scenario: Set/Payload sets a JSON payload
      Given this policy XML:
        """
        <RaiseFault name="RF-Json">
          <FaultResponse>
            <Set>
                <Payload contentType="application/json">
                    {"name":"foo", "type":"bar"}
                </Payload>
            </Set>
          </FaultResponse>
        </RaiseFault>
        """
      And a proxy "rf" with base path "/rf" that runs "RF-Json" on the request
      And the inline bundle is deployed to "test"
      When I send GET /rf
      Then the response header "Content-Type" is "application/json"
      And the response body is '{"name":"foo", "type":"bar"}'

    # Apigee: reference/policies/raise-fault-policy#faultresponseelement-faultresponsesetpayloadelement
    # Apigee: reference/policies/raise-fault-policy#attributes_1
    Scenario: Set/Payload inserts variables with variablePrefix and variableSuffix, or with curly braces
      Given this policy XML:
        """
        <RaiseFault name="RF-Delimited">
          <FaultResponse>
            <AssignVariable>
              <Name>variable_name</Name>
              <Value>baz</Value>
            </AssignVariable>
            <Set>
                <Payload contentType="application/json" variablePrefix="@" variableSuffix="#">
                    {"name":"foo", "type":"@variable_name#"}
                </Payload>
            </Set>
          </FaultResponse>
        </RaiseFault>
        """
      And this policy XML:
        """
        <RaiseFault name="RF-Curly">
          <FaultResponse>
            <AssignVariable>
              <Name>variable_name</Name>
              <Value>baz</Value>
            </AssignVariable>
            <Set>
                <Payload contentType="application/json">
                    {"name":"foo", "type":"{variable_name}"}
                </Payload>
            </Set>
          </FaultResponse>
        </RaiseFault>
        """
      And a proxy "rf" with base path "/rf" that runs "" on the request
      And this proxy endpoint XML:
        """
        <ProxyEndpoint name="default">
          <Flows>
            <Flow name="delimited">
              <Request><Step><Name>RF-Delimited</Name></Step></Request>
              <Condition>proxy.pathsuffix MatchesPath "/delimited"</Condition>
            </Flow>
            <Flow name="curly">
              <Request><Step><Name>RF-Curly</Name></Step></Request>
              <Condition>proxy.pathsuffix MatchesPath "/curly"</Condition>
            </Flow>
          </Flows>
          <HTTPProxyConnection><BasePath>/rf</BasePath></HTTPProxyConnection>
          <RouteRule name="default"><TargetEndpoint>default</TargetEndpoint></RouteRule>
        </ProxyEndpoint>
        """
      And the inline bundle is deployed to "test"
      When I send GET /rf/delimited
      Then the response body is '{"name":"foo", "type":"baz"}'
      When I send GET /rf/curly
      Then the response body is '{"name":"foo", "type":"baz"}'

    @assumed
    # Assumed: <ReasonPhrase> is in Apigee's policy schema (and in the RaiseFault the Apigee UI inserts) but not on the page; it is taken to set the reason phrase of the fault response
    Scenario: Set/ReasonPhrase sets the reason phrase of the fault response
      Given this policy XML:
        """
        <RaiseFault async="false" continueOnError="false" enabled="true" name="Raise-Fault-UI">
            <DisplayName>Raise Fault-1</DisplayName>
            <Properties/>
            <FaultResponse>
                <Set>
                    <Headers/>
                    <Payload contentType="text/plain"/>
                    <StatusCode>500</StatusCode>
                    <ReasonPhrase>Server Error</ReasonPhrase>
                </Set>
            </FaultResponse>
            <IgnoreUnresolvedVariables>true</IgnoreUnresolvedVariables>
        </RaiseFault>
        """
      And this policy XML:
        """
        <AssignMessage name="AM-Reason">
          <Set>
            <Headers>
              <Header name="X-Reason">{error.reason.phrase}</Header>
            </Headers>
          </Set>
        </AssignMessage>
        """
      And a proxy "rf" with base path "/rf" that runs "Raise-Fault-UI" on the request
      And this proxy endpoint XML:
        """
        <ProxyEndpoint name="default">
          <FaultRules>
            <FaultRule name="raised">
              <Step><Name>AM-Reason</Name></Step>
            </FaultRule>
          </FaultRules>
          <PreFlow name="PreFlow">
            <Request>
              <Step><Name>Raise-Fault-UI</Name></Step>
            </Request>
          </PreFlow>
          <HTTPProxyConnection><BasePath>/rf</BasePath></HTTPProxyConnection>
          <RouteRule name="default"><TargetEndpoint>default</TargetEndpoint></RouteRule>
        </ProxyEndpoint>
        """
      And the inline bundle is deployed to "test"
      When I send GET /rf
      Then the response status is 500
      And the response header "Content-Type" is "text/plain"
      And the response header "X-Reason" is "Server Error"

    # Apigee: reference/policies/raise-fault-policy#faultresponseelement
    Scenario: Query parameters and a verb mean nothing on a fault response
      Given this policy XML:
        """
        <RaiseFault name="RF-Request-Parts">
          <FaultResponse>
            <Set>
              <QueryParams>
                <QueryParam name="q">1</QueryParam>
              </QueryParams>
              <FormParams>
                <FormParam name="f">1</FormParam>
              </FormParams>
              <Verb>POST</Verb>
              <Payload contentType="text/plain">kept</Payload>
              <StatusCode>400</StatusCode>
            </Set>
          </FaultResponse>
        </RaiseFault>
        """
      And a proxy "rf" with base path "/rf" that runs "RF-Request-Parts" on the request
      And the inline bundle is deployed to "test"
      When I send GET /rf
      Then the response status is 400
      And the response header "Content-Type" is "text/plain"
      And the response body is "kept"

    @gateway-only
    Scenario: A fault response with PropertySetRef is refused at deployment
      Given this policy XML:
        """
        <RaiseFault name="RF-PropSet">
          <FaultResponse>
            <AssignVariable>
              <Name>flow_variable</Name>
              <PropertySetRef>routingrules.rule1</PropertySetRef>
            </AssignVariable>
          </FaultResponse>
        </RaiseFault>
        """
      And a proxy "rf" with base path "/rf" that runs "RF-PropSet" on the request
      When I deploy the inline bundle to "test"
      Then the deployment is refused
      And the deployment error mentions "PropertySetRef"

    @gateway-only
    Scenario: migrate-check reports the policy of the element reference as supported
      Given this policy XML:
        """
        <RaiseFault async="false" continueOnError="false" enabled="true" name="Raise-Fault-1">
            <DisplayName>RaiseFault 1</DisplayName>
            <FaultResponse>
                <AssignVariable>
                  <Name>myFaultVar</Name>
                  <Value/>
                </AssignVariable>
                <Add>
                    <Headers/>
                </Add>
                <Copy source="request">
                    <Headers/>
                    <StatusCode/>
                </Copy>
                <Remove>
                    <Headers/>
                </Remove>
                <Set>
                    <Headers/>
                    <Payload/>
                    <StatusCode/>
                </Set>
            </FaultResponse>
            <IgnoreUnresolvedVariables>true</IgnoreUnresolvedVariables>
        </RaiseFault>
        """
      And a proxy "rf" with base path "/rf" that runs "Raise-Fault-1" on the request
      When I run migrate-check on the inline bundle
      Then the migration report lists "Raise-Fault-1" as "supported"
