Feature: AssignMessage <Copy>
  <Copy> copies parts of the message named by `source` to the message named
  by <AssignTo>. The scenarios show a custom message through an AssignMessage
  in the response flow that writes its parts into the response payload.

  Background:
    Given this policy XML:
      """
      <AssignMessage name="AM-Show">
        <Set>
          <Payload contentType="text/plain">verb=[{MyCustomRequest.verb}] path=[{MyCustomRequest.path}] query=[{MyCustomRequest.queryparam.qp1}][{MyCustomRequest.queryparam.qp2}][{MyCustomRequest.queryparam.qp3}] headers=[{MyCustomRequest.header.h1}][{MyCustomRequest.header.h2}][{MyCustomRequest.header.h3}] type=[{MyCustomRequest.header.Content-Type}] body=[{MyCustomRequest.content}]</Payload>
        </Set>
        <IgnoreUnresolvedVariables>true</IgnoreUnresolvedVariables>
        <AssignTo>response</AssignTo>
      </AssignMessage>
      """

  # Apigee: reference/policies/assign-message-policy#example-1_12
  Scenario: A header, three form parameters, the path and all query parameters are copied to a new request
    Given this policy XML:
      """
      <AssignMessage name="AM-copy-1">
        <AssignTo createNew="true" transport="http" type="request">newRequest</AssignTo>
        <Copy source="request">
          <Headers>
            <Header name="Header_Name_1"/>
          </Headers>
          <FormParams>
            <FormParam name="Form_Param_Name_1"/>
            <FormParam name="Form_Param_Name_2"/>
            <FormParam name="Form_Param_Name_3"/>
          </FormParams>
          <Path>true</Path>
          <QueryParams/>
        </Copy>
      </AssignMessage>
      """
    And this policy XML:
      """
      <AssignMessage name="AM-Show-New">
        <Set>
          <Payload contentType="text/plain">path=[{newRequest.path}] query=[{newRequest.queryparam.a}][{newRequest.queryparam.b}] headers=[{newRequest.header.Header_Name_1}][{newRequest.header.Header_Name_2}] body=[{newRequest.content}]</Payload>
        </Set>
        <IgnoreUnresolvedVariables>true</IgnoreUnresolvedVariables>
        <AssignTo>response</AssignTo>
      </AssignMessage>
      """
    And a proxy "am" with base path "/am" that runs "AM-copy-1" on the request and "AM-Show-New" on the response
    And the inline bundle is deployed to "test"
    And the request header "Content-Type" is "application/x-www-form-urlencoded"
    And the request header "Header_Name_1" is "one"
    And the request header "Header_Name_2" is "two"
    When I send POST /am/orders?a=1&b=2 with body:
      """
      Form_Param_Name_1=x&Form_Param_Name_2=y&Form_Param_Name_3=z&Form_Param_Name_4=no
      """
    Then the response body is "path=[/am/orders] query=[1][2] headers=[one][] body=[Form_Param_Name_1=x&Form_Param_Name_2=y&Form_Param_Name_3=z]"

  # Apigee: reference/policies/assign-message-policy#example-2_9
  # Apigee: reference/policies/assign-message-policy#copy
  Scenario: A Copy with no child elements copies every part of the source message
    Given this policy XML:
      """
      <AssignMessage name="AM-second">
        <AssignTo createNew="true" transport="http" type="response">secondResponse</AssignTo>
        <Set>
          <Headers>
            <Header name="X-Second">yes</Header>
          </Headers>
          <Payload contentType="text/plain">second</Payload>
          <StatusCode>203</StatusCode>
        </Set>
      </AssignMessage>
      """
    And this policy XML:
      """
      <AssignMessage name='AM-Copy-Response'>
        <AssignTo>response</AssignTo>
        <!-- first remove any existing values -->
        <Remove/>
        <!-- then copy everything from the designated message -->
        <Copy source="secondResponse"/>
      </AssignMessage>
      """
    And a proxy "am" with base path "/am" that runs "AM-second" on the request and "AM-Copy-Response" on the response
    And the inline bundle is deployed to "test"
    And the backend responds with the header "X-First" set to "yes"
    And the backend responds with the body:
      """
      first
      """
    When I send GET /am
    Then the response status is 203
    And the response body is "second"
    And the response header "X-Second" is "yes"
    And the response header "X-First" is absent

  # Apigee: reference/policies/assign-message-policy#copy
  # Apigee: reference/policies/assign-message-policy#example-1_37
  Scenario: Without a source the message of the current flow is copied from
    Given this policy XML:
      """
      <AssignMessage name="AssignMessage-3">
        <AssignTo createNew="true" type="request">MyCustomRequest</AssignTo>
        <Copy>
          <Headers>
            <Header name="h1"/>
          </Headers>
        </Copy>
      </AssignMessage>
      """
    And a proxy "am" with base path "/am" that runs "AssignMessage-3" on the request and "AM-Show" on the response
    And the inline bundle is deployed to "test"
    And the request header "h1" is "one"
    When I send GET /am
    Then the response body contains "headers=[one][][]"

  # Apigee: reference/policies/assign-message-policy#copy
  Scenario: A source that cannot be resolved has no effect
    Given this policy XML:
      """
      <AssignMessage name="AM-copy-unknown">
        <Copy source="noSuchMessage">
          <Headers/>
          <Payload>true</Payload>
        </Copy>
        <IgnoreUnresolvedVariables>false</IgnoreUnresolvedVariables>
      </AssignMessage>
      """
    And a proxy "am" with base path "/am" that runs "AM-copy-unknown" on the request
    And the inline bundle is deployed to "test"
    And the request header "h1" is "one"
    When I send GET /am
    Then the response status is 200
    And the backend received a request with header "h1" equal to "one"

  # Apigee: reference/policies/assign-message-policy#copy
  Scenario: A source that is the destination message has no effect
    Given this policy XML:
      """
      <AssignMessage name="AM-copy-self">
        <Remove>
          <Headers>
            <Header name="h1"/>
          </Headers>
        </Remove>
        <Copy source="request"/>
        <AssignTo>request</AssignTo>
      </AssignMessage>
      """
    And a proxy "am" with base path "/am" that runs "AM-copy-self" on the request
    And the inline bundle is deployed to "test"
    And the request header "h1" is "one"
    And the request header "h2" is "two"
    When I send GET /am?q=1
    Then the response status is 200
    And the backend received a request without the header "h1"
    And the backend received a request with header "h2" having the values "two"
    And the backend received a request with query parameter "q" equal to "1"

  Rule: Copy/FormParams

    # Apigee: reference/policies/assign-message-policy#example-1_13
    # Apigee: reference/policies/assign-message-policy#copy-formparams
    Scenario: One form parameter is copied and the destination becomes a form
      Given this policy XML:
        """
        <AssignMessage name="AM-copy-formparams-1">
          <Copy source="request">
            <FormParams>
              <FormParam name="paramName">Form param value 1</FormParam>
            </FormParams>
          </Copy>
          <AssignTo createNew="true" transport="http" type="request">MyCustomRequest</AssignTo>
        </AssignMessage>
        """
      And a proxy "am" with base path "/am" that runs "AM-copy-formparams-1" on the request and "AM-Show" on the response
      And the inline bundle is deployed to "test"
      And the request header "Content-Type" is "application/x-www-form-urlencoded"
      When I send POST /am with body:
        """
        paramName=a&other=b
        """
      Then the response body contains "type=[application/x-www-form-urlencoded] body=[paramName=a]"

    # Apigee: reference/policies/assign-message-policy#example-2_10
    Scenario: An empty FormParams copies all form parameters
      Given this policy XML:
        """
        <AssignMessage name="AM-copy-formparams-2">
          <Copy source="request">
            <FormParams/>
          </Copy>
          <AssignTo createNew="true" transport="http" type="request">MyCustomRequest</AssignTo>
        </AssignMessage>
        """
      And a proxy "am" with base path "/am" that runs "AM-copy-formparams-2" on the request and "AM-Show" on the response
      And the inline bundle is deployed to "test"
      And the request header "Content-Type" is "application/x-www-form-urlencoded"
      When I send POST /am with body:
        """
        paramName=a&other=b
        """
      Then the response body contains "body=[paramName=a&other=b]"

    # Apigee: reference/policies/assign-message-policy#example-3_6
    Scenario: Three form parameters are copied by name
      Given this policy XML:
        """
        <AssignMessage name="AM-copy-formparams-3">
          <Copy source="request">
            <FormParams>
              <FormParam name="paramName1"/>
              <FormParam name="paramName2"/>
              <FormParam name="paramName3"/>
            </FormParams>
          </Copy>
          <AssignTo createNew="true" transport="http" type="request">MyCustomRequest</AssignTo>
        </AssignMessage>
        """
      And a proxy "am" with base path "/am" that runs "AM-copy-formparams-3" on the request and "AM-Show" on the response
      And the inline bundle is deployed to "test"
      And the request header "Content-Type" is "application/x-www-form-urlencoded"
      When I send POST /am with body:
        """
        paramName1=a&paramName2=b&paramName3=c&paramName4=d
        """
      Then the response body contains "body=[paramName1=a&paramName2=b&paramName3=c]"

    # Apigee: reference/policies/assign-message-policy#example-4_1
    Scenario: The second value of a form parameter is copied by index
      Given this policy XML:
        """
        <AssignMessage name="AM-copy-formparams-4">
          <Copy source="request">
            <FormParams>
              <FormParam name="f1"/>
              <FormParam name="f2"/>
              <FormParam name="f3.2"/>
            </FormParams>
          </Copy>
          <AssignTo createNew="true" transport="http" type="request">MyCustomRequest</AssignTo>
        </AssignMessage>
        """
      And a proxy "am" with base path "/am" that runs "AM-copy-formparams-4" on the request and "AM-Show" on the response
      And the inline bundle is deployed to "test"
      And the request header "Content-Type" is "application/x-www-form-urlencoded"
      When I send POST /am with body:
        """
        f1=a&f2=b&f3=first&f3=second&f3=third
        """
      Then the response body contains "body=[f1=a&f2=b&f3=second]"

    # Apigee: reference/policies/assign-message-policy#example-4_1
    Scenario: An indexed form parameter with only one value is not copied
      Given this policy XML:
        """
        <AssignMessage name="AM-copy-formparams-4">
          <Copy source="request">
            <FormParams>
              <FormParam name="f1"/>
              <FormParam name="f2"/>
              <FormParam name="f3.2"/>
            </FormParams>
          </Copy>
          <AssignTo createNew="true" transport="http" type="request">MyCustomRequest</AssignTo>
        </AssignMessage>
        """
      And a proxy "am" with base path "/am" that runs "AM-copy-formparams-4" on the request and "AM-Show" on the response
      And the inline bundle is deployed to "test"
      And the request header "Content-Type" is "application/x-www-form-urlencoded"
      When I send POST /am with body:
        """
        f1=a&f2=b&f3=only
        """
      Then the response body contains "body=[f1=a&f2=b]"

    # Apigee: reference/policies/assign-message-policy#copy-formparams
    Scenario: Form parameters are not copied from a source that is not a form
      Given this policy XML:
        """
        <AssignMessage name="AM-copy-formparams-2">
          <Copy source="request">
            <FormParams/>
          </Copy>
          <AssignTo createNew="true" transport="http" type="request">MyCustomRequest</AssignTo>
        </AssignMessage>
        """
      And a proxy "am" with base path "/am" that runs "AM-copy-formparams-2" on the request and "AM-Show" on the response
      And the inline bundle is deployed to "test"
      And the request header "Content-Type" is "application/json"
      When I send POST /am with body:
        """
        {"a":"b"}
        """
      Then the response body contains "type=[] body=[]"

  Rule: Copy/Headers

    # Apigee: reference/policies/assign-message-policy#example-1_14
    Scenario: One header is copied by name
      Given this policy XML:
        """
        <AssignMessage name="AM-copy-headers-1">
          <Copy source="request">
            <Headers>
              <Header name="user-agent"/>
            </Headers>
          </Copy>
          <AssignTo createNew="true" transport="http" type="request">MyCustomRequest</AssignTo>
        </AssignMessage>
        """
      And this policy XML:
        """
        <AssignMessage name="AM-Show-Agent">
          <Set>
            <Payload contentType="text/plain">[{MyCustomRequest.header.user-agent}][{MyCustomRequest.header.h1}]</Payload>
          </Set>
          <IgnoreUnresolvedVariables>true</IgnoreUnresolvedVariables>
          <AssignTo>response</AssignTo>
        </AssignMessage>
        """
      And a proxy "am" with base path "/am" that runs "AM-copy-headers-1" on the request and "AM-Show-Agent" on the response
      And the inline bundle is deployed to "test"
      And the request header "User-Agent" is "curl/8.5"
      And the request header "h1" is "one"
      When I send GET /am
      Then the response body is "[curl/8.5][]"

    # Apigee: reference/policies/assign-message-policy#example-2_11
    Scenario: An empty Headers copies all headers
      Given this policy XML:
        """
        <AssignMessage name="AM-copy-headers-2">
          <Copy source="request">
            <Headers/>
          </Copy>
          <AssignTo createNew="true" transport="http" type="request">MyCustomRequest</AssignTo>
        </AssignMessage>
        """
      And a proxy "am" with base path "/am" that runs "AM-copy-headers-2" on the request and "AM-Show" on the response
      And the inline bundle is deployed to "test"
      When I send GET /am with headers:
        | name | value |
        | h1   | one   |
        | h2   | two   |
        | h3   | three |
      Then the response body contains "headers=[one][two][three]"

    # Apigee: reference/policies/assign-message-policy#example-3_7
    Scenario: The second value of a header is copied by index
      Given this policy XML:
        """
        <AssignMessage name="AM-copy-headers-3">
          <Copy source="request">
            <Headers>
              <Header name="h1"/>
              <Header name="h2"/>
              <Header name="h3.2"/>
            </Headers>
          </Copy>
          <AssignTo createNew="true" transport="http" type="request">MyCustomRequest</AssignTo>
        </AssignMessage>
        """
      And a proxy "am" with base path "/am" that runs "AM-copy-headers-3" on the request and "AM-Show" on the response
      And the inline bundle is deployed to "test"
      When I send GET /am with headers:
        | name | value  |
        | h1   | one    |
        | h2   | two    |
        | h3   | first  |
        | h3   | second |
        | h3   | third  |
      Then the response body contains "headers=[one][two][second]"

    # Apigee: reference/policies/assign-message-policy#example-3_7
    Scenario: An indexed header with only one value is not copied
      Given this policy XML:
        """
        <AssignMessage name="AM-copy-headers-3">
          <Copy source="request">
            <Headers>
              <Header name="h1"/>
              <Header name="h2"/>
              <Header name="h3.2"/>
            </Headers>
          </Copy>
          <AssignTo createNew="true" transport="http" type="request">MyCustomRequest</AssignTo>
        </AssignMessage>
        """
      And a proxy "am" with base path "/am" that runs "AM-copy-headers-3" on the request and "AM-Show" on the response
      And the inline bundle is deployed to "test"
      When I send GET /am with headers:
        | name | value |
        | h1   | one   |
        | h2   | two   |
        | h3   | only  |
      Then the response body contains "headers=[one][two][]"

    # Apigee: reference/policies/assign-message-policy#copy-headers
    Scenario: A header whose entry says false is not copied
      Given this policy XML:
        """
        <AssignMessage name="AM-copy-headers-flag">
          <Copy source="request">
            <Headers>
              <Header name="h1">true</Header>
              <Header name="h2">false</Header>
            </Headers>
          </Copy>
          <AssignTo createNew="true" transport="http" type="request">MyCustomRequest</AssignTo>
        </AssignMessage>
        """
      And a proxy "am" with base path "/am" that runs "AM-copy-headers-flag" on the request and "AM-Show" on the response
      And the inline bundle is deployed to "test"
      When I send GET /am with headers:
        | name | value |
        | h1   | one   |
        | h2   | two   |
      Then the response body contains "headers=[one][][]"

    # Apigee: reference/policies/assign-message-policy#copy-headers
    Scenario: Headers are copied from a request to a response
      Given this policy XML:
        """
        <AssignMessage name="AM-copy-to-response">
          <Copy source="request">
            <Headers>
              <Header name="h1"/>
            </Headers>
          </Copy>
          <AssignTo>response</AssignTo>
        </AssignMessage>
        """
      And a proxy "am" with base path "/am" that runs "" on the request and "AM-copy-to-response" on the response
      And the inline bundle is deployed to "test"
      And the request header "h1" is "one"
      When I send GET /am
      Then the response header "h1" is "one"

  Rule: Copy/Path, Payload, QueryParams, StatusCode, Verb and Version

    # Apigee: reference/policies/assign-message-policy#example-1_15
    Scenario: Path true copies the path to the new request
      Given this policy XML:
        """
        <AssignMessage name="copy-path-1">
          <Copy source="request">
            <Path>true</Path>
          </Copy>
          <AssignTo createNew="true" transport="http" type="request">MyCustomRequest</AssignTo>
        </AssignMessage>
        """
      And a proxy "am" with base path "/am" that runs "copy-path-1" on the request and "AM-Show" on the response
      And the inline bundle is deployed to "test"
      When I send POST /am/orders/7?qp1=a
      Then the response body contains "path=[/am/orders/7] query=[][][]"

    # Apigee: reference/policies/assign-message-policy#copy-path
    # Apigee: reference/policies/assign-message-policy#copy-verb
    # Apigee: reference/policies/assign-message-policy#copy-queryparams
    # Apigee: reference/policies/assign-message-policy#copy-version
    Scenario: The path, the verb, the query parameters and the version are not copied to a response
      Given this policy XML:
        """
        <AssignMessage name="AM-copy-request-parts">
          <Copy source="request">
            <Path>true</Path>
            <Verb>true</Verb>
            <QueryParams/>
            <Version>true</Version>
          </Copy>
          <AssignTo>response</AssignTo>
        </AssignMessage>
        """
      And this policy XML:
        """
        <AssignMessage name="AM-Show-Response">
          <Set>
            <Headers>
              <Header name="X-Seen">[{response.path}][{response.verb}][{response.queryparam.qp1}][{response.version}]</Header>
            </Headers>
          </Set>
          <IgnoreUnresolvedVariables>true</IgnoreUnresolvedVariables>
        </AssignMessage>
        """
      And a proxy "am" with base path "/am" that runs "" on the request and "AM-copy-request-parts, AM-Show-Response" on the response
      And the inline bundle is deployed to "test"
      When I send GET /am?qp1=a
      Then the response status is 200
      And the response header "X-Seen" is "[][][][]"

    # Apigee: reference/policies/assign-message-policy#example-1_16
    Scenario: Payload true copies the request payload to the response
      Given this policy XML:
        """
        <AssignMessage name="AM-copy-payload-1">
          <Copy source="request">
            <Payload>true</Payload>
          </Copy>
          <AssignTo>response</AssignTo>
        </AssignMessage>
        """
      And a proxy "am" with base path "/am" that runs "" on the request and "AM-copy-payload-1" on the response
      And the inline bundle is deployed to "test"
      And the backend responds with the body:
        """
        from the target
        """
      When I send POST /am with body:
        """
        from the client
        """
      Then the response body is "from the client"

    # Apigee: reference/policies/assign-message-policy#example-1_12
    # Apigee: reference/policies/assign-message-policy#copy-payload
    Scenario: Parts that are not named, or are named false, are not copied
      Given this policy XML:
        """
        <AssignMessage name="AM-copy-some">
          <Copy source="request">
            <Path>true</Path>
            <Payload>false</Payload>
            <Verb>false</Verb>
          </Copy>
          <AssignTo createNew="true" transport="http" type="request">MyCustomRequest</AssignTo>
        </AssignMessage>
        """
      And a proxy "am" with base path "/am" that runs "AM-copy-some" on the request and "AM-Show" on the response
      And the inline bundle is deployed to "test"
      And the request header "h1" is "one"
      When I send PUT /am/x?qp1=a with body:
        """
        from the client
        """
      Then the response body contains "path=[/am/x] query=[][][] headers=[][][] type=[] body=[]"

    # Apigee: reference/policies/assign-message-policy#example-1_17
    Scenario: One query parameter is copied by name
      Given this policy XML:
        """
        <AssignMessage name="copy-queryparams-1">
          <Copy source="request">
            <QueryParams>
              <QueryParam name="qp1"/>
            </QueryParams>
          </Copy>
          <AssignTo createNew="true" transport="http" type="request">MyCustomRequest</AssignTo>
        </AssignMessage>
        """
      And a proxy "am" with base path "/am" that runs "copy-queryparams-1" on the request and "AM-Show" on the response
      And the inline bundle is deployed to "test"
      When I send GET /am?qp1=a&qp2=b
      Then the response body contains "query=[a][][]"

    # Apigee: reference/policies/assign-message-policy#example-2_12
    Scenario: An empty QueryParams copies all query parameters
      Given this policy XML:
        """
        <AssignMessage name="copy-queryparams-2">
          <Copy source="request">
            <QueryParams/>
          </Copy>
          <AssignTo createNew="true" transport="http" type="request">MyCustomRequest</AssignTo>
        </AssignMessage>
        """
      And a proxy "am" with base path "/am" that runs "copy-queryparams-2" on the request and "AM-Show" on the response
      And the inline bundle is deployed to "test"
      When I send GET /am?qp1=a&qp2=b&qp3=c
      Then the response body contains "query=[a][b][c]"

    # Apigee: reference/policies/assign-message-policy#example-3_8
    Scenario: The second value of a query parameter is copied by index
      Given this policy XML:
        """
        <AssignMessage name="copy-queryparams-3">
          <Copy source="request">
            <QueryParams>
              <QueryParam name="qp1"/>
              <QueryParam name="qp2"/>
              <QueryParam name="qp3.2"/>
            </QueryParams>
          </Copy>
          <AssignTo createNew="true" transport="http" type="request">MyCustomRequest</AssignTo>
        </AssignMessage>
        """
      And a proxy "am" with base path "/am" that runs "copy-queryparams-3" on the request and "AM-Show" on the response
      And the inline bundle is deployed to "test"
      When I send GET /am?qp1=a&qp2=b&qp3=first&qp3=second
      Then the response body contains "query=[a][b][second]"

    # Apigee: reference/policies/assign-message-policy#example-3_8
    Scenario: An indexed query parameter with only one value is not copied
      Given this policy XML:
        """
        <AssignMessage name="copy-queryparams-3">
          <Copy source="request">
            <QueryParams>
              <QueryParam name="qp1"/>
              <QueryParam name="qp2"/>
              <QueryParam name="qp3.2"/>
            </QueryParams>
          </Copy>
          <AssignTo createNew="true" transport="http" type="request">MyCustomRequest</AssignTo>
        </AssignMessage>
        """
      And a proxy "am" with base path "/am" that runs "copy-queryparams-3" on the request and "AM-Show" on the response
      And the inline bundle is deployed to "test"
      When I send GET /am?qp1=a&qp2=b&qp3=only
      Then the response body contains "query=[a][b][]"

    # Apigee: reference/policies/assign-message-policy#example-1_18
    Scenario: StatusCode true copies the status code to a new response
      Given this policy XML:
        """
        <AssignMessage name="copy-statuscode-1">
          <Copy source="response">
            <StatusCode>true</StatusCode>
          </Copy>
          <AssignTo createNew="true" transport="http" type="response">MyCustomResponse</AssignTo>
        </AssignMessage>
        """
      And this policy XML:
        """
        <AssignMessage name="AM-Show-Status">
          <Set>
            <Headers>
              <Header name="X-Copied-Status">{MyCustomResponse.status.code}</Header>
            </Headers>
          </Set>
        </AssignMessage>
        """
      And a proxy "am" with base path "/am" that runs "" on the request and "copy-statuscode-1, AM-Show-Status" on the response
      And the inline bundle is deployed to "test"
      And the backend responds with status 201
      When I send GET /am
      Then the response status is 201
      And the response header "X-Copied-Status" is "201"

    # Apigee: reference/policies/assign-message-policy#copy-statuscode
    Scenario: The status code is not copied to a request
      Given this policy XML:
        """
        <AssignMessage name="AM-copy-status-to-request">
          <Copy source="response">
            <StatusCode>true</StatusCode>
          </Copy>
          <AssignTo createNew="true" transport="http" type="request">MyCustomRequest</AssignTo>
        </AssignMessage>
        """
      And this policy XML:
        """
        <AssignMessage name="AM-Show-Status">
          <Set>
            <Headers>
              <Header name="X-Copied-Status">[{MyCustomRequest.status.code}]</Header>
            </Headers>
          </Set>
          <IgnoreUnresolvedVariables>true</IgnoreUnresolvedVariables>
        </AssignMessage>
        """
      And a proxy "am" with base path "/am" that runs "" on the request and "AM-copy-status-to-request, AM-Show-Status" on the response
      And the inline bundle is deployed to "test"
      And the backend responds with status 201
      When I send GET /am
      Then the response header "X-Copied-Status" is "[]"

    # Apigee: reference/policies/assign-message-policy#example-1_19
    Scenario: Verb true copies the verb to the new request
      Given this policy XML:
        """
        <AssignMessage name="copy-verb-1">
          <Copy source="request">
            <Verb>true</Verb>
          </Copy>
          <AssignTo createNew="true" transport="http" type="request">MyCustomRequest</AssignTo>
        </AssignMessage>
        """
      And a proxy "am" with base path "/am" that runs "copy-verb-1" on the request and "AM-Show" on the response
      And the inline bundle is deployed to "test"
      When I send DELETE /am
      Then the response body contains "verb=[DELETE]"

    # Apigee: reference/policies/assign-message-policy#example-1_20
    Scenario: Version true copies the HTTP version to the new request
      Given this policy XML:
        """
        <AssignMessage name="AM-set-version">
          <Set>
            <Version>1.0</Version>
          </Set>
        </AssignMessage>
        """
      And this policy XML:
        """
        <AssignMessage name="copy-version-1">
          <Copy source="request">
            <Version>true</Version>
          </Copy>
          <AssignTo createNew="true" transport="http" type="request">MyCustomRequest</AssignTo>
        </AssignMessage>
        """
      And this policy XML:
        """
        <AssignMessage name="AM-Show-Version">
          <Set>
            <Headers>
              <Header name="X-Copied-Version">{MyCustomRequest.version}</Header>
            </Headers>
          </Set>
        </AssignMessage>
        """
      And a proxy "am" with base path "/am" that runs "AM-set-version, copy-version-1" on the request and "AM-Show-Version" on the response
      And the inline bundle is deployed to "test"
      When I send GET /am
      Then the response header "X-Copied-Version" is "1.0"

    @assumed
    # Assumed: <ReasonPhrase> is in Apigee's policy schema but not on the page; it is taken to copy the reason phrase between responses, like <StatusCode>
    Scenario: ReasonPhrase true copies the reason phrase to a new response
      Given this policy XML:
        """
        <AssignMessage name="AM-set-reason">
          <Set>
            <ReasonPhrase>Fine By Me</ReasonPhrase>
          </Set>
        </AssignMessage>
        """
      And this policy XML:
        """
        <AssignMessage name="AM-copy-reason">
          <Copy source="response">
            <ReasonPhrase>true</ReasonPhrase>
          </Copy>
          <AssignTo createNew="true" transport="http" type="response">MyCustomResponse</AssignTo>
        </AssignMessage>
        """
      And this policy XML:
        """
        <AssignMessage name="AM-Show-Reason">
          <Set>
            <Headers>
              <Header name="X-Copied-Reason">{MyCustomResponse.reason.phrase}</Header>
            </Headers>
          </Set>
        </AssignMessage>
        """
      And a proxy "am" with base path "/am" that runs "" on the request and "AM-set-reason, AM-copy-reason, AM-Show-Reason" on the response
      And the inline bundle is deployed to "test"
      When I send GET /am
      Then the response header "X-Copied-Reason" is "Fine By Me"
