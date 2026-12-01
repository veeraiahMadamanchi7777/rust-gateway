Feature: AssignMessage <AssignTo> and custom messages
  <AssignTo> names the message the policy works on: the request, the
  response or a custom message, which `createNew` and `type` create.

  Background:
    Given this policy XML:
      """
      <AssignMessage name="AM-Show">
        <Set>
          <Payload contentType="text/plain">verb=[{MyRequestObject.verb}] status=[{MyRequestObject.status.code}] header=[{MyRequestObject.header.X-Mark}]</Payload>
        </Set>
        <IgnoreUnresolvedVariables>true</IgnoreUnresolvedVariables>
        <AssignTo>response</AssignTo>
      </AssignMessage>
      """

  # Apigee: reference/policies/assign-message-policy#assignto
  Scenario: Without AssignTo the policy acts on the request in the request flow and on the response in the response flow
    Given this policy XML:
      """
      <AssignMessage name="AM-mark">
        <Set>
          <Headers>
            <Header name="X-Mark">here</Header>
          </Headers>
        </Set>
      </AssignMessage>
      """
    And a proxy "am" with base path "/am" that runs "AM-mark" on the request and "AM-mark" on the response
    And the inline bundle is deployed to "test"
    When I send GET /am
    Then the backend received a request with header "X-Mark" equal to "here"
    And the response header "X-Mark" is "here"

  # Apigee: reference/policies/assign-message-policy#example-1_4
  Scenario: An AssignTo without text and createNew false acts on the message of the flow, whatever its type says
    Given this policy XML:
      """
      <AssignMessage name="assignto-1">
        <AssignTo createNew="false" transport="http" type="request"/> <!-- no-op -->
        <Set>
          <Headers>
            <Header name="X-Mark">here</Header>
          </Headers>
        </Set>
      </AssignMessage>
      """
    And a proxy "am" with base path "/am" that runs "assignto-1" on the request and "assignto-1" on the response
    And the inline bundle is deployed to "test"
    And the request header "X-Client" is "kept"
    When I send GET /am
    Then the backend received a request with header "X-Mark" equal to "here"
    And the backend received a request with header "X-Client" equal to "kept"
    And the response header "X-Mark" is "here"

  # Apigee: reference/policies/assign-message-policy#example-2_2
  Scenario: createNew true without a name replaces the request, and what it held is lost
    Given this policy XML:
      """
      <AssignMessage name="assignto-2">
        <AssignTo createNew="true" transport="http" type="request"/>
        <Set>
          <Headers>
            <Header name="X-Mark">new</Header>
          </Headers>
        </Set>
      </AssignMessage>
      """
    And a proxy "am" with base path "/am" that runs "assignto-2" on the request
    And the inline bundle is deployed to "test"
    And the request header "X-Client" is "lost"
    When I send POST /am?q=1 with body:
      """
      from the client
      """
    Then the response status is 200
    And the backend received a request with header "X-Mark" equal to "new"
    And the backend received a request without the header "X-Client"
    And the backend received a request without the query parameter "q"
    And the backend received a request with the body:
      """
      """

  # Apigee: reference/policies/assign-message-policy#assignto
  Scenario: createNew true with type response replaces the response
    Given this policy XML:
      """
      <AssignMessage name="AM-new-response">
        <AssignTo createNew="true" transport="http" type="response"/>
        <Set>
          <Payload contentType="text/plain">brand new</Payload>
        </Set>
      </AssignMessage>
      """
    And a proxy "am" with base path "/am" that runs "" on the request and "AM-new-response" on the response
    And the inline bundle is deployed to "test"
    And the backend responds with the header "X-Target" set to "lost"
    And the backend responds with status 201
    When I send GET /am
    Then the response status is 200
    And the response body is "brand new"
    And the response header "X-Target" is absent

  # Apigee: reference/policies/assign-message-policy#example-3_2
  # Apigee: reference/policies/assign-message-policy#customrequests
  Scenario: createNew true with a name creates a custom request and the flow goes on with the original
    Given this policy XML:
      """
      <AssignMessage name="assignto-2">
        <AssignTo createNew="true" transport="http" type="request">MyRequestObject</AssignTo>
        <Set>
          <Headers>
            <Header name="X-Mark">custom</Header>
          </Headers>
          <Verb>PUT</Verb>
        </Set>
      </AssignMessage>
      """
    And a proxy "am" with base path "/am" that runs "assignto-2" on the request and "AM-Show" on the response
    And the inline bundle is deployed to "test"
    And the request header "X-Client" is "kept"
    When I send GET /am
    Then the response body is "verb=[PUT] status=[] header=[custom]"
    And the backend received a GET request
    And the backend received a request with header "X-Client" equal to "kept"
    And the backend received a request without the header "X-Mark"

  # Apigee: reference/policies/assign-message-policy#assignto
  Scenario: createNew true without a type creates a request in the request flow
    Given this policy XML:
      """
      <AssignMessage name="AM-new-by-flow">
        <AssignTo createNew="true">MyRequestObject</AssignTo>
        <Set>
          <Headers>
            <Header name="X-Mark">made</Header>
          </Headers>
          <StatusCode>404</StatusCode>
        </Set>
      </AssignMessage>
      """
    And a proxy "am" with base path "/am" that runs "AM-new-by-flow" on the request and "AM-Show" on the response
    And the inline bundle is deployed to "test"
    When I send GET /am
    Then the response body contains "status=[] header=[made]"

  # Apigee: reference/policies/assign-message-policy#assignto
  # Apigee: reference/policies/assign-message-policy#set-statuscode
  Scenario: createNew true without a type creates a response in the response flow
    Given this policy XML:
      """
      <AssignMessage name="AM-new-by-flow">
        <AssignTo createNew="true">MyRequestObject</AssignTo>
        <Set>
          <Headers>
            <Header name="X-Mark">made</Header>
          </Headers>
          <Verb>PUT</Verb>
        </Set>
      </AssignMessage>
      """
    And a proxy "am" with base path "/am" that runs "" on the request and "AM-new-by-flow, AM-Show" on the response
    And the inline bundle is deployed to "test"
    When I send GET /am
    Then the response body is "verb=[] status=[200] header=[made]"

  # Apigee: reference/policies/assign-message-policy#assignto
  Scenario: createNew false continues with a custom message that exists
    Given this policy XML:
      """
      <AssignMessage name="AM-create">
        <AssignTo createNew="true" type="request">MyRequestObject</AssignTo>
        <Set>
          <Verb>PUT</Verb>
        </Set>
      </AssignMessage>
      """
    And this policy XML:
      """
      <AssignMessage name="AM-change">
        <AssignTo createNew="false">MyRequestObject</AssignTo>
        <Set>
          <Headers>
            <Header name="X-Mark">changed</Header>
          </Headers>
        </Set>
      </AssignMessage>
      """
    And a proxy "am" with base path "/am" that runs "AM-create, AM-change" on the request and "AM-Show" on the response
    And the inline bundle is deployed to "test"
    When I send GET /am
    Then the response body is "verb=[PUT] status=[] header=[changed]"

  # Apigee: reference/policies/assign-message-policy#assignto
  @assumed
  # Assumed: the page says "the policy throws an error" without naming the fault; UnresolvedVariable is taken for a name that does not resolve
  Scenario: createNew false with a name that cannot be resolved is an error
    Given this policy XML:
      """
      <AssignMessage name="AM-missing-target">
        <AssignTo createNew="false">notThere</AssignTo>
        <Set>
          <Verb>GET</Verb>
        </Set>
      </AssignMessage>
      """
    And a proxy "am" with base path "/am" that runs "AM-missing-target" on the request
    And the inline bundle is deployed to "test"
    When I send GET /am
    Then the response status is 500
    And the fault code is "steps.assignmessage.UnresolvedVariable"

  # Apigee: reference/policies/assign-message-policy#assignto
  @assumed
  # Assumed: the page says "the policy throws an error" without naming the fault; VariableOfNonMsgType is taken for a name that resolves to something that is not a message
  Scenario: createNew false with a name that is not a message is an error
    Given this policy XML:
      """
      <AssignMessage name="AM-text">
        <AssignVariable>
          <Name>plainText</Name>
          <Value>just a string</Value>
        </AssignVariable>
      </AssignMessage>
      """
    And this policy XML:
      """
      <AssignMessage name="AM-not-a-message">
        <AssignTo createNew="false">plainText</AssignTo>
        <Set>
          <Verb>GET</Verb>
        </Set>
      </AssignMessage>
      """
    And a proxy "am" with base path "/am" that runs "AM-text, AM-not-a-message" on the request
    And the inline bundle is deployed to "test"
    When I send GET /am
    Then the response status is 500
    And the fault code is "steps.assignmessage.VariableOfNonMsgType"

  # Apigee: reference/policies/assign-message-policy#assignto
  Scenario: Without createNew a name that resolves to a message is used as it is
    Given this policy XML:
      """
      <AssignMessage name="AM-create">
        <AssignTo createNew="true" type="request">MyRequestObject</AssignTo>
        <Set>
          <Verb>PUT</Verb>
        </Set>
      </AssignMessage>
      """
    And this policy XML:
      """
      <AssignMessage name="AM-change">
        <AssignTo type="response">MyRequestObject</AssignTo>
        <Set>
          <Headers>
            <Header name="X-Mark">changed</Header>
          </Headers>
        </Set>
      </AssignMessage>
      """
    And a proxy "am" with base path "/am" that runs "AM-create, AM-change" on the request and "AM-Show" on the response
    And the inline bundle is deployed to "test"
    When I send GET /am
    Then the response body is "verb=[PUT] status=[] header=[changed]"

  # Apigee: reference/policies/assign-message-policy#assignto
  Scenario: Without createNew a name that cannot be resolved is created with the given type
    Given this policy XML:
      """
      <AssignMessage name="AM-implicit">
        <AssignTo type="response">MyRequestObject</AssignTo>
        <Set>
          <Headers>
            <Header name="X-Mark">implicit</Header>
          </Headers>
        </Set>
      </AssignMessage>
      """
    And a proxy "am" with base path "/am" that runs "AM-implicit" on the request and "AM-Show" on the response
    And the inline bundle is deployed to "test"
    When I send GET /am
    Then the response body is "verb=[] status=[200] header=[implicit]"

  # Apigee: reference/policies/assign-message-policy#assignto
  Scenario: Without createNew a name that is not a message is replaced by a new message
    Given this policy XML:
      """
      <AssignMessage name="AM-text">
        <AssignVariable>
          <Name>MyRequestObject</Name>
          <Value>just a string</Value>
        </AssignVariable>
      </AssignMessage>
      """
    And this policy XML:
      """
      <AssignMessage name="AM-implicit">
        <AssignTo type="response">MyRequestObject</AssignTo>
        <Set>
          <Headers>
            <Header name="X-Mark">implicit</Header>
          </Headers>
        </Set>
      </AssignMessage>
      """
    And a proxy "am" with base path "/am" that runs "AM-text, AM-implicit" on the request and "AM-Show" on the response
    And the inline bundle is deployed to "test"
    When I send GET /am
    Then the response body is "verb=[] status=[200] header=[implicit]"

  Rule: Custom request messages

    # Apigee: reference/policies/assign-message-policy#example-1_37
    Scenario: A custom request takes a header from the request, a query parameter and a verb
      Given this policy XML:
        """
        <AssignMessage name="AssignMessage-3">
          <AssignTo createNew="true" type="request">MyCustomRequest</AssignTo>
          <Copy>
            <Headers>
              <Header name="user-agent"/>
            </Headers>
          </Copy>
          <Set>
            <QueryParams>
              <QueryParam name="address">{request.queryparam.addy}</QueryParam>
            </QueryParams>
            <Verb>GET</Verb>
          </Set>
          <IgnoreUnresolvedVariables>false</IgnoreUnresolvedVariables>
        </AssignMessage>
        """
      And this policy XML:
        """
        <AssignMessage name="AM-Show-Custom">
          <Set>
            <Payload contentType="text/plain">{MyCustomRequest.verb} {MyCustomRequest.queryparam.address} {MyCustomRequest.header.user-agent}</Payload>
          </Set>
          <AssignTo>response</AssignTo>
        </AssignMessage>
        """
      And a proxy "am" with base path "/am" that runs "AssignMessage-3" on the request and "AM-Show-Custom" on the response
      And the inline bundle is deployed to "test"
      And the request header "User-Agent" is "curl/8.5"
      When I send POST /am?addy=main-street
      Then the response body is "GET main-street curl/8.5"
      And the backend received a POST request

    # Apigee: reference/policies/assign-message-policy#example-1_37
    Scenario: The custom request sample enters the fault state when its variable does not exist
      Given this policy XML:
        """
        <AssignMessage name="AssignMessage-3">
          <AssignTo createNew="true" type="request">MyCustomRequest</AssignTo>
          <Copy>
            <Headers>
              <Header name="user-agent"/>
            </Headers>
          </Copy>
          <Set>
            <QueryParams>
              <QueryParam name="address">{request.queryparam.addy}</QueryParam>
            </QueryParams>
            <Verb>GET</Verb>
          </Set>
          <IgnoreUnresolvedVariables>false</IgnoreUnresolvedVariables>
        </AssignMessage>
        """
      And a proxy "am" with base path "/am" that runs "AssignMessage-3" on the request
      And the inline bundle is deployed to "test"
      When I send GET /am
      Then the response status is 500
      And the fault code is "steps.assignmessage.UnresolvedVariable"

    # Apigee: reference/policies/assign-message-policy#example-2_22
    # Apigee: reference/policies/assign-message-policy#customrequests
    Scenario: A custom request with a verb and a payload is sent by a ServiceCallout
      Given this policy XML:
        """
        <AssignMessage name="AssignMessage-2">
          <AssignTo createNew="true" type="request">partner.request</AssignTo>
          <Set>
            <Verb>POST</Verb>
            <Payload contentType="text/xml">
              <request><operation>105</operation></request>
            </Payload>
          </Set>
        </AssignMessage>
        """
      And this policy XML:
        """
        <ServiceCallout name="SC-Partner">
          <Request variable="partner.request"/>
          <Response>partnerResponse</Response>
          <HTTPTargetConnection>
            <URL>https://partner.example.com/operations</URL>
          </HTTPTargetConnection>
        </ServiceCallout>
        """
      And a proxy "am" with base path "/am" that runs "" on the request and "AssignMessage-2, SC-Partner" on the response
      And the inline bundle is deployed to "test"
      When I send GET /am
      Then the response status is 200
      And the gateway called the URL "https://partner.example.com/operations"
      And the backend received a POST request
      And the backend received a request with header "Content-Type" equal to "text/xml"
      And the backend received a request with the body:
        """
        <request><operation>105</operation></request>
        """

    # Apigee: reference/policies/assign-message-policy#customrequests
    Scenario: A header of a named custom response is put into the request
      Given this policy XML:
        """
        <AssignMessage name="AM-Callout-Response">
          <AssignTo createNew="true" type="response">MyCalloutResponse</AssignTo>
          <Set>
            <Headers>
              <Header name="approval-id">A-17</Header>
            </Headers>
          </Set>
        </AssignMessage>
        """
      And this policy XML:
        """
        <AssignMessage name="AM-Copy-Custom-Header">
          <AssignTo>request</AssignTo>
          <Set>
            <Headers>
              <Header name="injected-approval-id">{MyCalloutResponse.header.approval-id}</Header>
            </Headers>
          </Set>
        </AssignMessage>
        """
      And a proxy "am" with base path "/am" that runs "AM-Callout-Response, AM-Copy-Custom-Header" on the request
      And the inline bundle is deployed to "test"
      When I send GET /am
      Then the backend received a request with header "injected-approval-id" equal to "A-17"
