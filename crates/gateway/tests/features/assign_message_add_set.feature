Feature: AssignMessage <Add> and <Set>
  <Add> adds headers and parameters, keeping what the message has; <Set>
  overwrites them. Query parameters, form parameters, the verb, the path and
  the version belong to a request; the status code belongs to a response.

  Rule: Add

    # Apigee: reference/policies/assign-message-policy#example-2
    # Apigee: reference/policies/assign-message-policy#example-1_2
    Scenario: Add/Headers adds a header to the request sent to the target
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
      Then the backend received a request with header "partner-id" equal to "p-42"

    # Apigee: reference/policies/assign-message-policy#set
    # Apigee: reference/policies/assign-message-policy#add-headers
    Scenario: Add gives a header that exists one more value
      Given this policy XML:
        """
        <AssignMessage name="AM-add-value">
          <Add>
            <Headers>
              <Header name="X-Tag">second</Header>
            </Headers>
          </Add>
        </AssignMessage>
        """
      And a proxy "am" with base path "/am" that runs "AM-add-value" on the request and "AM-add-value" on the response
      And the inline bundle is deployed to "test"
      And the request header "X-Tag" is "first"
      And the backend responds with the header "X-Tag" set to "from-target"
      When I send GET /am
      Then the backend received a request with header "X-Tag" having the values "first, second"
      And the response header "X-Tag" has the values "from-target, second"

    # Apigee: reference/policies/assign-message-policy#example-3
    # Apigee: reference/policies/assign-message-policy#example-1_3
    Scenario: Add/QueryParams adds a query parameter to the request
      Given this policy XML:
        """
        <AssignMessage name="AM-add-queryparams-1">
          <Add>
            <QueryParams>
              <QueryParam name="myParam">42</QueryParam>
            </QueryParams>
          </Add>
          <AssignTo>request</AssignTo>
        </AssignMessage>
        """
      And a proxy "am" with base path "/am" that runs "AM-add-queryparams-1" on the request
      And the inline bundle is deployed to "test"
      When I send GET /am/get
      Then the backend received a request with path "/get"
      And the backend received a request with query parameter "myParam" equal to "42"

    # Apigee: reference/policies/assign-message-policy#add-queryparams
    # Apigee: reference/policies/assign-message-policy#add-formparams
    # Apigee: reference/policies/assign-message-policy#assignto
    Scenario: Add/QueryParams and Add/FormParams have no effect on a response
      Given this policy XML:
        """
        <AssignMessage name="AM-add-to-response">
          <Add>
            <QueryParams>
              <QueryParam name="myParam">42</QueryParam>
            </QueryParams>
            <FormParams>
              <FormParam name="answer">42</FormParam>
            </FormParams>
          </Add>
          <AssignTo>response</AssignTo>
        </AssignMessage>
        """
      And this policy XML:
        """
        <AssignMessage name="AM-Show">
          <Set>
            <Headers>
              <Header name="X-Query">[{response.queryparam.myParam}]</Header>
            </Headers>
          </Set>
          <IgnoreUnresolvedVariables>true</IgnoreUnresolvedVariables>
        </AssignMessage>
        """
      And a proxy "am" with base path "/am" that runs "" on the request and "AM-add-to-response, AM-Show" on the response
      And the inline bundle is deployed to "test"
      And the backend responds with the header "Content-Type" set to "text/plain"
      And the backend responds with the body:
        """
        from the target
        """
      When I send GET /am
      Then the response body is "from the target"
      And the response header "Content-Type" is "text/plain"
      And the response header "X-Query" is "[]"

    # Apigee: reference/policies/assign-message-policy#add-queryparams
    # Apigee: reference/policies/assign-message-policy#default-policy
    Scenario: Empty groups under Add add nothing
      Given this policy XML:
        """
        <AssignMessage name="AM-add-nothing">
          <Add>
            <Headers/>
            <QueryParams/>
            <FormParams/>
          </Add>
        </AssignMessage>
        """
      And a proxy "am" with base path "/am" that runs "AM-add-nothing" on the request
      And the inline bundle is deployed to "test"
      And the request header "Content-Type" is "application/json"
      When I send POST /am?q=1 with body:
        """
        {"kept":true}
        """
      Then the backend received a request with query parameter "q" equal to "1"
      And the backend received a request with header "Content-Type" equal to "application/json"
      And the backend received a request with the body:
        """
        {"kept":true}
        """

    # Apigee: reference/policies/assign-message-policy#example-1_1
    # Apigee: reference/policies/assign-message-policy#add-formparams
    Scenario: Add/FormParams adds a form parameter and marks the request as a form
      Given this policy XML:
        """
        <AssignMessage name="AM-add-formparams-1">
          <Add>
            <FormParams>
              <FormParam name="answer">42</FormParam>
            </FormParams>
          </Add>
          <AssignTo>request</AssignTo>
        </AssignMessage>
        """
      And a proxy "am" with base path "/am" that runs "AM-add-formparams-1" on the request
      And the inline bundle is deployed to "test"
      And the request header "Content-Type" is "application/x-www-form-urlencoded"
      When I send POST /am with body:
        """
        """
      Then the backend received a POST request
      And the backend received a request with header "Content-Type" equal to "application/x-www-form-urlencoded"
      And the backend received a request with the body:
        """
        answer=42
        """

    # Apigee: reference/policies/assign-message-policy#example-2_1
    Scenario: A query parameter is swapped to a form parameter
      Given this policy XML:
        """
        <AssignMessage name="AM-Swap-QueryParam-to-FormParams">
          <Add>
            <FormParam name="name">{request.queryparam.name}</FormParam>
          </Add>
          <Remove>
            <QueryParam name="name"/>
          </Remove>
        </AssignMessage>
        """
      And a proxy "am" with base path "/am" that runs "AM-Swap-QueryParam-to-FormParams" on the request
      And the inline bundle is deployed to "test"
      And the request header "Content-Type" is "application/x-www-form-urlencoded"
      When I send POST /am?name=nick&other=1 with body:
        """
        """
      Then the backend received a request without the query parameter "name"
      And the backend received a request with query parameter "other" equal to "1"
      And the backend received a request with the body:
        """
        name=nick
        """

    # Apigee: reference/policies/assign-message-policy#example-1
    # Apigee: reference/policies/assign-message-policy#example-3_1
    Scenario: Three query parameters become form parameters and the query string is removed
      Given this policy XML:
        """
        <AssignMessage name="AM-add-formparams-3">
          <Add>
            <FormParams>
              <FormParam name="username">{request.queryparam.name}</FormParam>
              <FormParam name="zip_code">{request.queryparam.zipCode}</FormParam>
              <FormParam name="default_language">{request.queryparam.lang}</FormParam>
            </FormParams>
          </Add>
          <Remove>
            <QueryParams/>
          </Remove>
          <AssignTo>request</AssignTo>
        </AssignMessage>
        """
      And a proxy "am" with base path "/am" that runs "AM-add-formparams-3" on the request
      And the inline bundle is deployed to "test"
      And the request header "Content-Type" is "application/x-www-form-urlencoded"
      When I send POST /am?name=nick&zipCode=90210&lang=en with body:
        """
        """
      Then the backend received a request without the query parameter "name"
      And the backend received a request without the query parameter "zipCode"
      And the backend received a request without the query parameter "lang"
      And the backend received a request with the body:
        """
        username=nick&zip_code=90210&default_language=en
        """

    # Apigee: reference/policies/assign-message-policy#add
    Scenario: Add keeps the form parameters the request has
      Given this policy XML:
        """
        <AssignMessage name="AM-add-form-more">
          <Add>
            <FormParams>
              <FormParam name="answer">42</FormParam>
            </FormParams>
          </Add>
        </AssignMessage>
        """
      And a proxy "am" with base path "/am" that runs "AM-add-form-more" on the request
      And the inline bundle is deployed to "test"
      And the request header "Content-Type" is "application/x-www-form-urlencoded"
      When I send POST /am with body:
        """
        answer=41&other=x
        """
      Then the backend received a request with the body:
        """
        answer=41&other=x&answer=42
        """

  Rule: Set

    # Apigee: reference/policies/assign-message-policy#example-1_27
    Scenario: Set/Headers sets a header on the request
      Given this policy XML:
        """
        <AssignMessage name="AM-developer">
          <AssignVariable>
            <Name>verifyapikey.VAK-1.developer.id</Name>
            <Value>dev-7</Value>
          </AssignVariable>
        </AssignMessage>
        """
      And this policy XML:
        """
        <AssignMessage name="AM-Set-Header">
          <Set>
            <Headers>
                <Header name="authenticated-developer">{verifyapikey.VAK-1.developer.id}</Header>
            </Headers>
          </Set>
          <AssignTo>request</AssignTo>
        </AssignMessage>
        """
      And a proxy "am" with base path "/am" that runs "AM-developer, AM-Set-Header" on the request
      And the inline bundle is deployed to "test"
      When I send GET /am
      Then the backend received a request with header "authenticated-developer" equal to "dev-7"

    # Apigee: reference/policies/assign-message-policy#set
    # Apigee: reference/policies/assign-message-policy#set-headers
    Scenario: Set overwrites every value of a header that exists
      Given this policy XML:
        """
        <AssignMessage name="AM-set-value">
          <Set>
            <Headers>
              <Header name="X-Tag">only</Header>
            </Headers>
          </Set>
        </AssignMessage>
        """
      And a proxy "am" with base path "/am" that runs "AM-set-value" on the request
      And the inline bundle is deployed to "test"
      When I send GET /am with headers:
        | name  | value  |
        | X-Tag | first  |
        | X-Tag | second |
      Then the backend received a request with header "X-Tag" having the values "only"

    # Apigee: reference/policies/assign-message-policy#example-1_31
    Scenario: Set/Headers sets a header on the response from a variable
      Given this policy XML:
        """
        <AssignMessage name="AM-quota">
          <AssignVariable>
            <Name>ratelimit.Quota-1.available.count</Name>
            <Value>17</Value>
          </AssignVariable>
        </AssignMessage>
        """
      And this policy XML:
        """
        <AssignMessage name="AM-Set-RateLimit-Header">
          <Set>
            <Headers>
              <Header name="X-RateLimit-Remaining">{ratelimit.Quota-1.available.count}</Header>
            </Headers>
          </Set>
          <AssignTo>response</AssignTo>
        </AssignMessage>
        """
      And a proxy "am" with base path "/am" that runs "AM-quota" on the request and "AM-Set-RateLimit-Header" on the response
      And the inline bundle is deployed to "test"
      When I send GET /am
      Then the response header "X-RateLimit-Remaining" is "17"

    # Apigee: reference/policies/assign-message-policy#set-headers
    # Apigee: reference/policies/assign-message-policy#set-queryparams
    # Apigee: reference/policies/assign-message-policy#set-formparams
    Scenario: Empty groups under Set set nothing
      Given this policy XML:
        """
        <AssignMessage name="AM-set-nothing">
          <Set>
            <Headers/>
            <QueryParams/>
            <FormParams/>
          </Set>
        </AssignMessage>
        """
      And a proxy "am" with base path "/am" that runs "AM-set-nothing" on the request
      And the inline bundle is deployed to "test"
      And the request header "Content-Type" is "application/json"
      When I send POST /am?q=1 with body:
        """
        {"kept":true}
        """
      Then the backend received a request with query parameter "q" equal to "1"
      And the backend received a request with header "Content-Type" equal to "application/json"
      And the backend received a request with the body:
        """
        {"kept":true}
        """

    # Apigee: reference/policies/assign-message-policy#example-2_17
    Scenario: Set/Payload overwrites the response payload and its Content-Type
      Given this policy XML:
        """
        <AssignMessage name="AM-Overwrite-Payload">
          <Set>
            <Payload contentType="application/json">{ "status" : 42 }</Payload>
          </Set>
          <AssignTo>response</AssignTo>
        </AssignMessage>
        """
      And a proxy "am" with base path "/am" that runs "" on the request and "AM-Overwrite-Payload" on the response
      And the inline bundle is deployed to "test"
      And the backend responds with the header "Content-Type" set to "text/plain"
      And the backend responds with the body:
        """
        from the target
        """
      When I send GET /am
      Then the response body is '{ "status" : 42 }'
      And the response header "Content-Type" is "application/json"

    # Apigee: reference/policies/assign-message-policy#example-1_32
    Scenario: Set/Payload sets a plain text payload
      Given this policy XML:
        """
        <AssignMessage name="AM-set-payload-1">
          <Set>
            <Payload contentType="text/plain">42</Payload>
          </Set>
        </AssignMessage>
        """
      And a proxy "am" with base path "/am" that runs "" on the request and "AM-set-payload-1" on the response
      And the inline bundle is deployed to "test"
      When I send GET /am
      Then the response body is "42"
      And the response header "Content-Type" is "text/plain"

    # Apigee: reference/policies/assign-message-policy#example-1_30
    # Apigee: reference/policies/assign-message-policy#set-formparams
    Scenario: Set/FormParams sets a form parameter on a new custom request
      Given this policy XML:
        """
        <AssignMessage name="AM-set-formparams-1">
          <Set>
            <FormParams>
              <FormParam name="myparam">{request.header.myparam}</FormParam>
            </FormParams>
          </Set>
          <AssignTo createNew="true" transport="http" type="request">MyCustomRequest</AssignTo>
        </AssignMessage>
        """
      And this policy XML:
        """
        <AssignMessage name="AM-Show">
          <Set>
            <Payload contentType="text/plain">{MyCustomRequest.content}|{MyCustomRequest.header.Content-Type}</Payload>
          </Set>
        </AssignMessage>
        """
      And a proxy "am" with base path "/am" that runs "AM-set-formparams-1" on the request and "AM-Show" on the response
      And the inline bundle is deployed to "test"
      And the request header "myparam" is "abc"
      When I send GET /am
      Then the response body is "myparam=abc|application/x-www-form-urlencoded"

    # Apigee: reference/policies/assign-message-policy#set-formparams
    Scenario: Set/FormParams overwrites a form parameter of the request
      Given this policy XML:
        """
        <AssignMessage name="AM-set-form">
          <Set>
            <FormParams>
              <FormParam name="answer">42</FormParam>
            </FormParams>
          </Set>
        </AssignMessage>
        """
      And a proxy "am" with base path "/am" that runs "AM-set-form" on the request
      And the inline bundle is deployed to "test"
      And the request header "Content-Type" is "application/x-www-form-urlencoded"
      When I send POST /am with body:
        """
        answer=41&other=x
        """
      Then the backend received a request with the body:
        """
        other=x&answer=42
        """

    # Apigee: reference/policies/assign-message-policy#example-1_33
    Scenario: Set/QueryParams sets a query parameter from a header
      Given this policy XML:
        """
        <AssignMessage name="AM-set-queryparams-1">
          <Set>
            <QueryParams>
              <QueryParam name="address">{request.header.address}</QueryParam>
            </QueryParams>
          </Set>
        </AssignMessage>
        """
      And a proxy "am" with base path "/am" that runs "AM-set-queryparams-1" on the request
      And the inline bundle is deployed to "test"
      And the request header "address" is "main-street"
      When I send GET /am?address=old&keep=1
      Then the backend received a request with query parameter "address" equal to "main-street"
      And the backend received a request with query parameter "keep" equal to "1"

    # Apigee: reference/policies/assign-message-policy#set-queryparams
    # Apigee: reference/policies/assign-message-policy#set-formparams
    # Apigee: reference/policies/assign-message-policy#set-verb
    # Apigee: reference/policies/assign-message-policy#set-version
    Scenario: Query parameters, form parameters, the verb and the version are not set on a response
      Given this policy XML:
        """
        <AssignMessage name="AM-set-on-response">
          <Set>
            <QueryParams>
              <QueryParam name="address">x</QueryParam>
            </QueryParams>
            <FormParams>
              <FormParam name="answer">42</FormParam>
            </FormParams>
            <Verb>POST</Verb>
            <Version>1.0</Version>
          </Set>
          <AssignTo>response</AssignTo>
        </AssignMessage>
        """
      And this policy XML:
        """
        <AssignMessage name="AM-Show">
          <Set>
            <Headers>
              <Header name="X-Seen">[{response.queryparam.address}][{response.verb}][{response.version}]</Header>
            </Headers>
          </Set>
          <IgnoreUnresolvedVariables>true</IgnoreUnresolvedVariables>
        </AssignMessage>
        """
      And a proxy "am" with base path "/am" that runs "" on the request and "AM-set-on-response, AM-Show" on the response
      And the inline bundle is deployed to "test"
      And the backend responds with the body:
        """
        from the target
        """
      When I send GET /am
      Then the response body is "from the target"
      And the response header "X-Seen" is "[][][]"

    # Apigee: reference/policies/assign-message-policy#example-1_34
    Scenario: Set/StatusCode sets the status code of the response
      Given this policy XML:
        """
        <AssignMessage name="AM-set-statuscode-404">
          <Set>
            <StatusCode>404</StatusCode>
          </Set>
          <AssignTo>response</AssignTo>
        </AssignMessage>
        """
      And a proxy "am" with base path "/am" that runs "" on the request and "AM-set-statuscode-404" on the response
      And the inline bundle is deployed to "test"
      When I send GET /am
      Then the response status is 404

    # Apigee: reference/policies/assign-message-policy#example-2_19
    Scenario: Set/StatusCode is a message template
      Given this policy XML:
        """
        <AssignMessage name="AM-callout">
          <AssignVariable>
            <Name>calloutresponse.status.code</Name>
            <Value>202</Value>
          </AssignVariable>
        </AssignMessage>
        """
      And this policy XML:
        """
        <AssignMessage name="set-statuscode-2">
          <Set>
            <StatusCode>{calloutresponse.status.code}</StatusCode>
          </Set>
          <AssignTo>response</AssignTo>
        </AssignMessage>
        """
      And a proxy "am" with base path "/am" that runs "AM-callout" on the request and "set-statuscode-2" on the response
      And the inline bundle is deployed to "test"
      When I send GET /am
      Then the response status is 202

    # Apigee: reference/policies/assign-message-policy#set-statuscode
    Scenario: Set/StatusCode has no effect on a request
      Given this policy XML:
        """
        <AssignMessage name="AM-status-on-request">
          <Set>
            <StatusCode>404</StatusCode>
          </Set>
          <AssignTo>request</AssignTo>
        </AssignMessage>
        """
      And this policy XML:
        """
        <AssignMessage name="AM-Show">
          <Set>
            <Headers>
              <Header name="X-Seen">[{request.status.code}]</Header>
            </Headers>
          </Set>
          <IgnoreUnresolvedVariables>true</IgnoreUnresolvedVariables>
        </AssignMessage>
        """
      And a proxy "am" with base path "/am" that runs "AM-status-on-request" on the request and "AM-Show" on the response
      And the inline bundle is deployed to "test"
      When I send GET /am
      Then the response status is 200
      And the response header "X-Seen" is "[]"

    # Apigee: reference/policies/assign-message-policy#set-statuscode
    Scenario: A new response has the status code 200
      Given this policy XML:
        """
        <AssignMessage name="AM-new-response">
          <AssignTo createNew="true" transport="http" type="response">MyCustomResponse</AssignTo>
          <Set>
            <Headers>
              <Header name="X-Made">yes</Header>
            </Headers>
          </Set>
        </AssignMessage>
        """
      And this policy XML:
        """
        <AssignMessage name="AM-Show">
          <Set>
            <Payload contentType="text/plain">{MyCustomResponse.status.code}|{MyCustomResponse.header.X-Made}</Payload>
          </Set>
        </AssignMessage>
        """
      And a proxy "am" with base path "/am" that runs "AM-new-response" on the request and "AM-Show" on the response
      And the inline bundle is deployed to "test"
      When I send GET /am
      Then the response body is "200|yes"

    # Apigee: reference/policies/assign-message-policy#example-1_35
    Scenario: Set/Verb sets the verb of the request
      Given this policy XML:
        """
        <AssignMessage name="AM-set-verb-1">
          <Set>
            <Verb>POST</Verb>
          </Set>
          <AssignTo>request</AssignTo>
        </AssignMessage>
        """
      And a proxy "am" with base path "/am" that runs "AM-set-verb-1" on the request
      And the inline bundle is deployed to "test"
      When I send GET /am
      Then the backend received a POST request

    # Apigee: reference/policies/assign-message-policy#example-2_20
    Scenario: Set/Verb is a message template
      Given this policy XML:
        """
        <AssignMessage name="AM-my-variable">
          <AssignVariable>
            <Name>my_variable</Name>
            <Value>PUT</Value>
          </AssignVariable>
        </AssignMessage>
        """
      And this policy XML:
        """
        <AssignMessage name="AM-set-verb-to-dynamic-value">
          <Set>
            <Verb>{my_variable}</Verb>
          </Set>
          <AssignTo>request</AssignTo>
        </AssignMessage>
        """
      And a proxy "am" with base path "/am" that runs "AM-my-variable, AM-set-verb-to-dynamic-value" on the request
      And the inline bundle is deployed to "test"
      When I send GET /am
      Then the backend received a PUT request

    # Apigee: reference/policies/assign-message-policy#example-1_36
    Scenario: Set/Version sets the HTTP version of the request
      Given this policy XML:
        """
        <AssignMessage name="AM-set-version-1">
          <Set>
            <Version>1.1</Version>
          </Set>
         </AssignMessage>
        """
      And this policy XML:
        """
        <AssignMessage name="AM-Show">
          <Set>
            <Headers>
              <Header name="X-Version">{request.version}</Header>
            </Headers>
          </Set>
        </AssignMessage>
        """
      And a proxy "am" with base path "/am" that runs "AM-set-version-1" on the request and "AM-Show" on the response
      And the inline bundle is deployed to "test"
      When I send GET /am
      Then the response status is 200
      And the response header "X-Version" is "1.1"

    # Apigee: reference/policies/assign-message-policy#example-2_21
    Scenario: Set/Version is a message template
      Given this policy XML:
        """
        <AssignMessage name="AM-my-version">
          <AssignVariable>
            <Name>my_version</Name>
            <Value>1.0</Value>
          </AssignVariable>
        </AssignMessage>
        """
      And this policy XML:
        """
        <AssignMessage name="AM-set-version-2">
          <Set>
            <Version>{my_version}</Version>
          </Set>
          <AssignTo>request</AssignTo>
        </AssignMessage>
        """
      And this policy XML:
        """
        <AssignMessage name="AM-Show">
          <Set>
            <Headers>
              <Header name="X-Version">{request.version}</Header>
            </Headers>
          </Set>
        </AssignMessage>
        """
      And a proxy "am" with base path "/am" that runs "AM-my-version, AM-set-version-2" on the request and "AM-Show" on the response
      And the inline bundle is deployed to "test"
      When I send GET /am
      Then the response header "X-Version" is "1.0"

    @assumed
    # Assumed: the syntax lists <Path>PATH</Path> under <Set>, but its section only holds a note about target.url; it is taken to set the path of a request, as a message template
    Scenario: Set/Path sets the path of a custom request
      Given this policy XML:
        """
        <AssignMessage name="AM-set-path">
          <AssignTo createNew="true" transport="http" type="request">MyCustomRequest</AssignTo>
          <Set>
            <Path>/users/{request.queryparam.id}</Path>
          </Set>
        </AssignMessage>
        """
      And this policy XML:
        """
        <AssignMessage name="AM-Show">
          <Set>
            <Payload contentType="text/plain">{MyCustomRequest.path}</Payload>
          </Set>
        </AssignMessage>
        """
      And a proxy "am" with base path "/am" that runs "AM-set-path" on the request and "AM-Show" on the response
      And the inline bundle is deployed to "test"
      When I send GET /am?id=7
      Then the response body is "/users/7"

    @assumed
    # Assumed: <ReasonPhrase> is in Apigee's policy schema but not on the page; it is taken to set the reason phrase of a response, as a message template
    Scenario: Set/ReasonPhrase sets the reason phrase of the response
      Given this policy XML:
        """
        <AssignMessage name="AM-set-reason">
          <Set>
            <StatusCode>404</StatusCode>
            <ReasonPhrase>Nothing Here</ReasonPhrase>
          </Set>
          <AssignTo>response</AssignTo>
        </AssignMessage>
        """
      And this policy XML:
        """
        <AssignMessage name="AM-Show">
          <Set>
            <Headers>
              <Header name="X-Reason">{response.reason.phrase}</Header>
            </Headers>
          </Set>
        </AssignMessage>
        """
      And a proxy "am" with base path "/am" that runs "" on the request and "AM-set-reason, AM-Show" on the response
      And the inline bundle is deployed to "test"
      When I send GET /am
      Then the response status is 404
      And the response header "X-Reason" is "Nothing Here"

    # Apigee: reference/policies/assign-message-policy#set-path
    Scenario: The target URL is overridden with AssignVariable in the target endpoint
      Given this policy XML:
        """
        <AssignMessage name="AM-Override-Target-URL">
          <AssignVariable>
            <Name>target.url</Name>
            <Value>https://mocktarget.apigee.net/user?user=Dude</Value>
          </AssignVariable>
        </AssignMessage>
        """
      And a proxy "am" with base path "/am" that runs "" on the request
      And this target endpoint XML:
        """
        <TargetEndpoint name="default">
          <PreFlow name="PreFlow">
            <Request>
              <Step><Name>AM-Override-Target-URL</Name></Step>
            </Request>
          </PreFlow>
          <HTTPTargetConnection>
            <URL>http://backend.example.com</URL>
          </HTTPTargetConnection>
        </TargetEndpoint>
        """
      And the inline bundle is deployed to "test"
      When I send GET /am/ignored
      Then the response status is 200
      And the gateway called the URL "https://mocktarget.apigee.net/user?user=Dude"
