Feature: ExtractVariables faults, unresolved variables and deployment errors
  The runtime faults carry Apigee's code, status 500 and set
  extractvariables.<policy>.failed. A policy Apigee refuses to deploy is
  refused here too, with the documented error name.

  Rule: Runtime faults

    # Apigee: reference/policies/extract-variables-policy#runtime-errors
    Scenario: An empty JSON payload fails with ExecutionFailed
      Given this policy XML:
        """
        <ExtractVariables name="EV-ParseJson">
          <JSONPayload>
            <Variable name="name">
              <JSONPath>$.name</JSONPath>
            </Variable>
          </JSONPayload>
        </ExtractVariables>
        """
      And a proxy "faults" with base path "/faults" that runs "EV-ParseJson" on the request
      And the inline bundle is deployed to "test"
      When I send POST /faults with headers:
        | Content-Type | application/json |
      Then the response status is 500
      And the fault code is "steps.extractvariables.ExecutionFailed"
      And the fault name is "ExecutionFailed"

    # Apigee: reference/policies/extract-variables-policy#runtime-errors
    Scenario: A malformed JSON payload fails with ExecutionFailed
      Given this policy XML:
        """
        <ExtractVariables name="EV-ParseJson">
          <JSONPayload>
            <Variable name="name">
              <JSONPath>$.name</JSONPath>
            </Variable>
          </JSONPayload>
        </ExtractVariables>
        """
      And a proxy "faults" with base path "/faults" that runs "EV-ParseJson" on the request
      And the inline bundle is deployed to "test"
      And the request header "Content-Type" is "application/json"
      When I send POST /faults with body:
        """
        {"name": "unfinished
        """
      Then the response status is 500
      And the fault code is "steps.extractvariables.ExecutionFailed"

    # Apigee: reference/policies/extract-variables-policy#runtime-errors
    Scenario: An empty XML payload fails with ExecutionFailed
      Given this policy XML:
        """
        <ExtractVariables name="EV-ParseXml">
          <XMLPayload>
            <Variable name="name" type="string">
              <XPath>/test/example</XPath>
            </Variable>
          </XMLPayload>
        </ExtractVariables>
        """
      And a proxy "faults" with base path "/faults" that runs "EV-ParseXml" on the request
      And the inline bundle is deployed to "test"
      When I send POST /faults with headers:
        | Content-Type | application/xml |
      Then the response status is 500
      And the fault code is "steps.extractvariables.ExecutionFailed"

    # Apigee: reference/policies/extract-variables-policy#runtime-errors
    Scenario: A malformed XML payload fails with ExecutionFailed
      Given this policy XML:
        """
        <ExtractVariables name="EV-ParseXml">
          <XMLPayload>
            <Variable name="name" type="string">
              <XPath>/test/example</XPath>
            </Variable>
          </XMLPayload>
        </ExtractVariables>
        """
      And a proxy "faults" with base path "/faults" that runs "EV-ParseXml" on the request
      And the inline bundle is deployed to "test"
      And the request header "Content-Type" is "application/xml"
      When I send POST /faults with body:
        """
        <test><example>unfinished</test>
        """
      Then the response status is 500
      And the fault code is "steps.extractvariables.ExecutionFailed"

    # Apigee: reference/policies/extract-variables-policy#runtime-errors
    @assumed
    # Assumed: the page does not list the immutable variables; organization.name is one of the read-only variables of the flow variables reference
    Scenario: Writing to an immutable variable fails with ImmutableVariable
      Given this policy XML:
        """
        <ExtractVariables name="EV-Immutable">
          <QueryParam name="org">
            <Pattern>{name}</Pattern>
          </QueryParam>
          <VariablePrefix>organization</VariablePrefix>
        </ExtractVariables>
        """
      And a proxy "faults" with base path "/faults" that runs "EV-Immutable" on the request
      And the inline bundle is deployed to "test"
      When I send GET /faults?org=other
      Then the response status is 500
      And the fault code is "steps.extractvariables.ImmutableVariable"

    # Apigee: reference/policies/extract-variables-policy#runtime-errors
    # Apigee: reference/policies/extract-variables-policy#ignoreunresolvedvariableselement
    Scenario: A JSONPath to an object the payload does not have fails with InvalidJSONPath
      Given this policy XML:
        """
        <ExtractVariables name="EV-ParseJson">
          <JSONPayload>
            <Variable name="name">
              <JSONPath>$.Name</JSONPath>
            </Variable>
          </JSONPayload>
        </ExtractVariables>
        """
      And a proxy "faults" with base path "/faults" that runs "EV-ParseJson" on the request
      And the inline bundle is deployed to "test"
      And the request header "Content-Type" is "application/json"
      When I send POST /faults with body:
        """
        {"firstName": "John", "lastName": "Doe"}
        """
      Then the response status is 500
      And the fault code is "steps.extractvariables.InvalidJSONPath"

    # Apigee: reference/policies/extract-variables-policy#runtime-errors
    @assumed
    # Assumed: the page names the usual cause (the Source variable does not exist) and not which source; a Source that is no message and no variable gives this fault when a JSONPayload reads it
    Scenario: A JSONPayload whose Source variable does not exist fails with JsonPathParsingFailure
      Given this policy XML:
        """
        <ExtractVariables name="EV-ParseJson">
          <Source>calloutResponse.content</Source>
          <JSONPayload>
            <Variable name="name">
              <JSONPath>$.name</JSONPath>
            </Variable>
          </JSONPayload>
        </ExtractVariables>
        """
      And a proxy "faults" with base path "/faults" that runs "EV-ParseJson" on the request
      And the inline bundle is deployed to "test"
      When I send GET /faults
      Then the response status is 500
      And the fault code is "steps.extractvariables.JsonPathParsingFailure"

    # Apigee: reference/policies/extract-variables-policy#runtime-errors
    Scenario: Variables nested under one another by dots fail with SetVariableFailed
      Given this policy XML:
        """
        <ExtractVariables name="EV-Nested">
          <JSONPayload>
            <Variable name="var.color">
              <JSONPath>$.color</JSONPath>
            </Variable>
            <Variable name="var.color.next">
              <JSONPath>$.next</JSONPath>
            </Variable>
          </JSONPayload>
        </ExtractVariables>
        """
      And a proxy "faults" with base path "/faults" that runs "EV-Nested" on the request
      And the inline bundle is deployed to "test"
      And the request header "Content-Type" is "application/json"
      When I send POST /faults with body:
        """
        {"color": "red", "next": "green"}
        """
      Then the response status is 500
      And the fault code is "steps.extractvariables.SetVariableFailed"

    # Apigee: reference/policies/extract-variables-policy#runtime-errors
    # Apigee: reference/policies/extract-variables-policy#example-error-response
    Scenario: A response source in the request flow fails with SourceMessageNotAvailable
      Given this policy XML:
        """
        <ExtractVariables name="EV-ParseJsonResponse">
          <Source>response</Source>
          <JSONPayload>
            <Variable name="name">
              <JSONPath>$.name</JSONPath>
            </Variable>
          </JSONPayload>
        </ExtractVariables>
        """
      And a proxy "faults" with base path "/faults" that runs "EV-ParseJsonResponse" on the request
      And the inline bundle is deployed to "test"
      When I send GET /faults
      Then the response status is 500
      And the fault code is "steps.extractvariables.SourceMessageNotAvailable"
      And the fault name is "SourceMessageNotAvailable"
      And the fault string is "response message is not available for ExtractVariable: EV-ParseJsonResponse"

    # Apigee: reference/policies/extract-variables-policy#runtime-errors
    Scenario: A source that is not defined fails with SourceMessageNotAvailable
      Given this policy XML:
        """
        <ExtractVariables name="EV-NoSource">
          <Source>calloutResponse</Source>
          <Header name="X-Id">
            <Pattern>{id}</Pattern>
          </Header>
        </ExtractVariables>
        """
      And a proxy "faults" with base path "/faults" that runs "EV-NoSource" on the request
      And the inline bundle is deployed to "test"
      When I send GET /faults
      Then the response status is 500
      And the fault code is "steps.extractvariables.SourceMessageNotAvailable"

    # Apigee: reference/policies/extract-variables-policy#runtime-errors
    Scenario: A JSON value that is not of the Variable's type fails with UnableToCast
      Given this policy XML:
        """
        <ExtractVariables name="EV-Cast">
          <JSONPayload>
            <Variable name="count" type="integer">
              <JSONPath>$.name</JSONPath>
            </Variable>
          </JSONPayload>
        </ExtractVariables>
        """
      And a proxy "faults" with base path "/faults" that runs "EV-Cast" on the request
      And the inline bundle is deployed to "test"
      And the request header "Content-Type" is "application/json"
      When I send POST /faults with body:
        """
        {"name": "abc"}
        """
      Then the response status is 500
      And the fault code is "steps.extractvariables.UnableToCast"

    # Apigee: reference/policies/extract-variables-policy#runtime-errors
    Scenario: An XML value that is not of the Variable's type fails with UnableToCast
      Given this policy XML:
        """
        <ExtractVariables name="EV-Cast">
          <XMLPayload>
            <Variable name="count" type="integer">
              <XPath>/test/example</XPath>
            </Variable>
          </XMLPayload>
        </ExtractVariables>
        """
      And a proxy "faults" with base path "/faults" that runs "EV-Cast" on the request
      And the inline bundle is deployed to "test"
      And the request header "Content-Type" is "application/xml"
      When I send POST /faults with body:
        """
        <test><example>abc</example></test>
        """
      Then the response status is 500
      And the fault code is "steps.extractvariables.UnableToCast"

    # Apigee: reference/policies/extract-variables-policy#fault-variables
    # Apigee: reference/policies/extract-variables-policy#example-fault-rule
    Scenario: The documented fault rule runs on extractvariables.<policy>.failed and fault.name
      Given this policy XML:
        """
        <ExtractVariables name="EV-ParseJsonResponse">
          <Source>response</Source>
          <JSONPayload>
            <Variable name="name">
              <JSONPath>$.name</JSONPath>
            </Variable>
          </JSONPayload>
        </ExtractVariables>
        """
      And this policy XML:
        """
        <AssignMessage name="AM-CustomErrorMessage">
          <Set>
            <Payload contentType="text/plain">failed={extractvariables.EV-ParseJsonResponse.failed} name={fault.name}</Payload>
          </Set>
        </AssignMessage>
        """
      And this proxy endpoint XML:
        """
        <ProxyEndpoint name="default">
          <FaultRules>
            <FaultRule name="Extract Variable Faults">
                <Step>
                    <Name>AM-CustomErrorMessage</Name>
                    <Condition>(fault.name = "SourceMessageNotAvailable") </Condition>
                </Step>
                <Condition>(extractvariables.EV-ParseJsonResponse.failed = true) </Condition>
            </FaultRule>
          </FaultRules>
          <PreFlow name="PreFlow">
            <Request>
              <Step><Name>EV-ParseJsonResponse</Name></Step>
            </Request>
          </PreFlow>
          <HTTPProxyConnection><BasePath>/faults</BasePath></HTTPProxyConnection>
          <RouteRule name="noroute"/>
        </ProxyEndpoint>
        """
      And the inline bundle is deployed to "test"
      When I send GET /faults
      Then the response status is 500
      And the response body is "failed=true name=SourceMessageNotAvailable"

    # Apigee: reference/policies/extract-variables-policy#extractvariablesattributes
    Scenario: With continueOnError="true" the flow continues after the policy fails
      Given this policy XML:
        """
        <ExtractVariables continueOnError="true" name="EV-Continue">
          <Source>response</Source>
          <Header name="X-Id">
            <Pattern>{id}</Pattern>
          </Header>
        </ExtractVariables>
        """
      And a proxy "faults" with base path "/faults" that runs "EV-Continue" on the request
      And the inline bundle is deployed to "test"
      When I send GET /faults
      Then the response status is 200

    # Apigee: reference/policies/extract-variables-policy#extractvariablesattributes
    Scenario: With enabled="false" the policy is not enforced
      Given this policy XML:
        """
        <ExtractVariables enabled="false" name="EV-Disabled">
          <Source>response</Source>
          <Header name="X-Id">
            <Pattern>{id}</Pattern>
          </Header>
        </ExtractVariables>
        """
      And a proxy "faults" with base path "/faults" that runs "EV-Disabled" on the request
      And the inline bundle is deployed to "test"
      When I send GET /faults
      Then the response status is 200

  Rule: IgnoreUnresolvedVariables

    Background:
      Given this policy XML:
        """
        <AssignMessage name="AM-Show">
          <Set><Payload contentType="text/plain">name=[{name}] user=[{user}]</Payload></Set>
          <IgnoreUnresolvedVariables>true</IgnoreUnresolvedVariables>
        </AssignMessage>
        """

    # Apigee: reference/policies/extract-variables-policy#ignoreunresolvedvariableselement
    @assumed
    # Assumed: the page says true treats an unresolvable variable as empty and ties InvalidJSONPath to a path the payload lacks; with true that path creates no variable and no fault
    Scenario: With IgnoreUnresolvedVariables true a JSONPath the payload lacks creates no variable
      Given this policy XML:
        """
        <ExtractVariables name="EV-Lenient">
          <JSONPayload>
            <Variable name="name">
              <JSONPath>$.Name</JSONPath>
            </Variable>
            <Variable name="user">
              <JSONPath>$.firstName</JSONPath>
            </Variable>
          </JSONPayload>
          <IgnoreUnresolvedVariables>true</IgnoreUnresolvedVariables>
        </ExtractVariables>
        """
      And a proxy "lenient" with base path "/lenient" that runs "EV-Lenient" on the request and "AM-Show" on the response
      And the inline bundle is deployed to "test"
      And the request header "Content-Type" is "application/json"
      When I send POST /lenient with body:
        """
        {"firstName": "John", "lastName": "Doe"}
        """
      Then the response status is 200
      And the response body is "name=[] user=[John]"

    # Apigee: reference/policies/extract-variables-policy#ignoreunresolvedvariableselement
    @assumed
    # Assumed: the page says the policy throws an error and not which; a Variable element naming a variable that does not exist fails with ExecutionFailed
    Scenario: IgnoreUnresolvedVariables is false unless set, so a referenced variable that does not exist is an error
      Given this policy XML:
        """
        <ExtractVariables name="EV-Strict">
          <Header name="Accept">
            <Pattern>{accept}</Pattern>
          </Header>
          <Variable name="nosuch.variable">
            <Pattern>hello {user}</Pattern>
          </Variable>
        </ExtractVariables>
        """
      And a proxy "strict" with base path "/strict" that runs "EV-Strict" on the request and "AM-Show" on the response
      And the inline bundle is deployed to "test"
      When I send GET /strict
      Then the response status is 500
      And the fault code is "steps.extractvariables.ExecutionFailed"

    # Apigee: reference/policies/extract-variables-policy#ignoreunresolvedvariableselement
    Scenario: With IgnoreUnresolvedVariables true a referenced variable that does not exist is treated as empty
      Given this policy XML:
        """
        <ExtractVariables name="EV-Lenient">
          <Header name="Accept">
            <Pattern>{accept}</Pattern>
          </Header>
          <Variable name="nosuch.variable">
            <Pattern>hello {user}</Pattern>
          </Variable>
          <IgnoreUnresolvedVariables>true</IgnoreUnresolvedVariables>
        </ExtractVariables>
        """
      And a proxy "lenient" with base path "/lenient" that runs "EV-Lenient" on the request and "AM-Show" on the response
      And the inline bundle is deployed to "test"
      When I send GET /lenient
      Then the response status is 200
      And the response body is "name=[] user=[]"

    # Apigee: reference/policies/extract-variables-policy#elementreference
    Scenario: A pattern that does not match creates no variable and is no error, whatever IgnoreUnresolvedVariables is
      Given this policy XML:
        """
        <ExtractVariables name="EV-NoMatch">
          <Header name="Authorization">
            <Pattern>Bearer {user}</Pattern>
          </Header>
          <QueryParam name="absent">
            <Pattern>{name}</Pattern>
          </QueryParam>
          <IgnoreUnresolvedVariables>false</IgnoreUnresolvedVariables>
        </ExtractVariables>
        """
      And a proxy "strict" with base path "/strict" that runs "EV-NoMatch" on the request and "AM-Show" on the response
      And the inline bundle is deployed to "test"
      And the request header "Authorization" is "Basic abc"
      When I send GET /strict
      Then the response status is 200
      And the response body is "name=[] user=[]"

    @gateway-only
    Scenario: migrate-check lists a policy with every element of the reference as supported
      Given this policy XML:
        """
        <ExtractVariables async="false" continueOnError="false" enabled="true" name="Extract-Variables-1">
           <DisplayName> 1</DisplayName>
           <Source clearPayload="false">request</Source>
           <VariablePrefix>myprefix</VariablePrefix>
           <IgnoreUnresolvedVariables>true</IgnoreUnresolvedVariables>
           <URIPath>
              <Pattern ignoreCase="false">/accounts/{id}</Pattern>
           </URIPath>
           <QueryParam name="code">
              <Pattern ignoreCase="true">DBN{dbncode}</Pattern>
           </QueryParam>
           <Header name="Authorization">
              <Pattern ignoreCase="false">Bearer {oauthtoken}</Pattern>
           </Header>
           <FormParam name="greeting">
              <Pattern>hello {user}</Pattern>
           </FormParam>
           <Variable name="request.content">
               <Pattern>hello {user}</Pattern>
           </Variable>
           <JSONPayload>
              <Variable name="name">
                 <JSONPath>{example}</JSONPath>
              </Variable>
           </JSONPayload>
           <XMLPayload stopPayloadProcessing="false">
              <Namespaces/>
              <Variable name="name" type="boolean">
                 <XPath>/test/example</XPath>
              </Variable>
           </XMLPayload>
        </ExtractVariables>
        """
      And a proxy "reference" with base path "/reference" that runs "Extract-Variables-1" on the request
      When I run migrate-check on the inline bundle
      Then the migration report lists "Extract-Variables-1" as "supported"
      And the migrate-check exit code is 0

  Rule: Deployment errors

    # Apigee: reference/policies/extract-variables-policy#deployment-errors
    Scenario: A policy with nothing to extract is refused with NothingToExtract
      Given this policy XML:
        """
        <ExtractVariables name="EV-Bad">
          <Source>request</Source>
          <VariablePrefix>myprefix</VariablePrefix>
        </ExtractVariables>
        """
      And a proxy "bad" with base path "/bad" that runs "EV-Bad" on the request
      When I deploy the inline bundle to "test"
      Then the deployment is refused
      And the deployment error mentions "NothingToExtract"

    # Apigee: reference/policies/extract-variables-policy#deployment-errors
    Scenario: A namespace prefix without a URI is refused with NONEmptyPrefixMappedToEmptyURI
      Given this policy XML:
        """
        <ExtractVariables name="EV-Bad">
          <XMLPayload>
            <Namespaces>
              <Namespace prefix="apigee"></Namespace>
            </Namespaces>
            <Variable name="name" type="string">
              <XPath>/apigee:test/apigee:example</XPath>
            </Variable>
          </XMLPayload>
        </ExtractVariables>
        """
      And a proxy "bad" with base path "/bad" that runs "EV-Bad" on the request
      When I deploy the inline bundle to "test"
      Then the deployment is refused
      And the deployment error mentions "NONEmptyPrefixMappedToEmptyURI"

    # Apigee: reference/policies/extract-variables-policy#deployment-errors
    Scenario: A namespace prefix defined twice is refused with DuplicatePrefix
      Given this policy XML:
        """
        <ExtractVariables name="EV-Bad">
          <XMLPayload>
            <Namespaces>
              <Namespace prefix="apigee">http://www.apigee.com</Namespace>
              <Namespace prefix="apigee">http://www.example.com</Namespace>
            </Namespaces>
            <Variable name="name" type="string">
              <XPath>/apigee:test/apigee:example</XPath>
            </Variable>
          </XMLPayload>
        </ExtractVariables>
        """
      And a proxy "bad" with base path "/bad" that runs "EV-Bad" on the request
      When I deploy the inline bundle to "test"
      Then the deployment is refused
      And the deployment error mentions "DuplicatePrefix"

    # Apigee: reference/policies/extract-variables-policy#deployment-errors
    Scenario: An XMLPayload without an XPath is refused with NoXPathsToEvaluate
      Given this policy XML:
        """
        <ExtractVariables name="EV-Bad">
          <XMLPayload>
            <Variable name="name" type="string"/>
          </XMLPayload>
        </ExtractVariables>
        """
      And a proxy "bad" with base path "/bad" that runs "EV-Bad" on the request
      When I deploy the inline bundle to "test"
      Then the deployment is refused
      And the deployment error mentions "NoXPathsToEvaluate"

    # Apigee: reference/policies/extract-variables-policy#deployment-errors
    Scenario: An empty XPath is refused with EmptyXPathExpression
      Given this policy XML:
        """
        <ExtractVariables name="EV-Bad">
          <XMLPayload>
            <Variable name="name" type="string">
              <XPath></XPath>
            </Variable>
          </XMLPayload>
        </ExtractVariables>
        """
      And a proxy "bad" with base path "/bad" that runs "EV-Bad" on the request
      When I deploy the inline bundle to "test"
      Then the deployment is refused
      And the deployment error mentions "EmptyXPathExpression"

    # Apigee: reference/policies/extract-variables-policy#deployment-errors
    Scenario: A JSONPayload without a JSONPath is refused with NoJSONPathsToEvaluate
      Given this policy XML:
        """
        <ExtractVariables name="EV-Bad">
          <JSONPayload>
            <Variable name="name"/>
          </JSONPayload>
        </ExtractVariables>
        """
      And a proxy "bad" with base path "/bad" that runs "EV-Bad" on the request
      When I deploy the inline bundle to "test"
      Then the deployment is refused
      And the deployment error mentions "NoJSONPathsToEvaluate"

    # Apigee: reference/policies/extract-variables-policy#deployment-errors
    @assumed
    # Assumed: the page describes EmptyJSONPathExpression with the words of EmptyXPathExpression; it is taken to mean an empty JSONPath in a JSONPayload
    Scenario: An empty JSONPath is refused with EmptyJSONPathExpression
      Given this policy XML:
        """
        <ExtractVariables name="EV-Bad">
          <JSONPayload>
            <Variable name="name">
              <JSONPath></JSONPath>
            </Variable>
          </JSONPayload>
        </ExtractVariables>
        """
      And a proxy "bad" with base path "/bad" that runs "EV-Bad" on the request
      When I deploy the inline bundle to "test"
      Then the deployment is refused
      And the deployment error mentions "EmptyJSONPathExpression"

    # Apigee: reference/policies/extract-variables-policy#deployment-errors
    Scenario: A QueryParam without a name is refused with MissingName
      Given this policy XML:
        """
        <ExtractVariables name="EV-Bad">
          <QueryParam>
            <Pattern>{code}</Pattern>
          </QueryParam>
        </ExtractVariables>
        """
      And a proxy "bad" with base path "/bad" that runs "EV-Bad" on the request
      When I deploy the inline bundle to "test"
      Then the deployment is refused
      And the deployment error mentions "MissingName"

    # Apigee: reference/policies/extract-variables-policy#deployment-errors
    Scenario: A payload Variable without a name is refused with MissingName
      Given this policy XML:
        """
        <ExtractVariables name="EV-Bad">
          <XMLPayload>
            <Variable type="string">
              <XPath>/test/example</XPath>
            </Variable>
          </XMLPayload>
        </ExtractVariables>
        """
      And a proxy "bad" with base path "/bad" that runs "EV-Bad" on the request
      When I deploy the inline bundle to "test"
      Then the deployment is refused
      And the deployment error mentions "MissingName"

    # Apigee: reference/policies/extract-variables-policy#deployment-errors
    Scenario: A Pattern that names no variable is refused with PatternWithoutVariable
      Given this policy XML:
        """
        <ExtractVariables name="EV-Bad">
          <Header name="Authorization">
            <Pattern>Bearer</Pattern>
          </Header>
        </ExtractVariables>
        """
      And a proxy "bad" with base path "/bad" that runs "EV-Bad" on the request
      When I deploy the inline bundle to "test"
      Then the deployment is refused
      And the deployment error mentions "PatternWithoutVariable"

    # Apigee: reference/policies/extract-variables-policy#deployment-errors
    @assumed
    # Assumed: the page gives InvalidPattern the same cause as PatternWithoutVariable; here it is the error for a pattern whose braces do not hold a variable name ("{" never closed, or "{}")
    Scenario: A Pattern whose braces are not closed is refused with InvalidPattern
      Given this policy XML:
        """
        <ExtractVariables name="EV-Bad">
          <Header name="Authorization">
            <Pattern>Bearer {oauthtoken</Pattern>
          </Header>
        </ExtractVariables>
        """
      And a proxy "bad" with base path "/bad" that runs "EV-Bad" on the request
      When I deploy the inline bundle to "test"
      Then the deployment is refused
      And the deployment error mentions "InvalidPattern"

    # Apigee: reference/policies/extract-variables-policy#deployment-errors
    Scenario: A nodeset Variable whose XPath is not a node-set is refused with CannotBeConvertedToNodeset
      Given this policy XML:
        """
        <ExtractVariables name="EV-Bad">
          <XMLPayload>
            <Variable name="name" type="nodeset">
              <XPath>count(/test/example)</XPath>
            </Variable>
          </XMLPayload>
        </ExtractVariables>
        """
      And a proxy "bad" with base path "/bad" that runs "EV-Bad" on the request
      When I deploy the inline bundle to "test"
      Then the deployment is refused
      And the deployment error mentions "CannotBeConvertedToNodeset"

    # Apigee: reference/policies/extract-variables-policy#deployment-errors
    Scenario: A JSONPath that does not compile is refused with JSONPathCompilationFailed
      Given this policy XML:
        """
        <ExtractVariables name="EV-Bad">
          <JSONPayload>
            <Variable name="name">
              <JSONPath>$.results[</JSONPath>
            </Variable>
          </JSONPayload>
        </ExtractVariables>
        """
      And a proxy "bad" with base path "/bad" that runs "EV-Bad" on the request
      When I deploy the inline bundle to "test"
      Then the deployment is refused
      And the deployment error mentions "JSONPathCompilationFailed"

    # Apigee: reference/policies/extract-variables-policy#deployment-errors
    Scenario: An XPath with a prefix that is not declared is refused with XPathCompilationFailed
      Given this policy XML:
        """
        <ExtractVariables name="EV-Bad">
          <XMLPayload>
            <Namespaces>
              <Namespace prefix="apigee">http://www.apigee.com</Namespace>
            </Namespaces>
            <Variable name="name" type="string">
              <XPath>/gmail:test/gmail:example</XPath>
            </Variable>
          </XMLPayload>
        </ExtractVariables>
        """
      And a proxy "bad" with base path "/bad" that runs "EV-Bad" on the request
      When I deploy the inline bundle to "test"
      Then the deployment is refused
      And the deployment error mentions "XPathCompilationFailed"

    # Apigee: reference/policies/extract-variables-policy#xmlpayloadelement-xmlpayloadvariablexpathelement
    @gateway-only
    Scenario: An XPath on an axis Apigee does not support is refused when deployed
      Given this policy XML:
        """
        <ExtractVariables name="EV-Bad">
          <XMLPayload>
            <Variable name="name" type="string">
              <XPath>/test/example/parent::test/@id</XPath>
            </Variable>
          </XMLPayload>
        </ExtractVariables>
        """
      And a proxy "bad" with base path "/bad" that runs "EV-Bad" on the request
      When I deploy the inline bundle to "test"
      Then the deployment is refused
      And the deployment error mentions "XPathCompilationFailed"
