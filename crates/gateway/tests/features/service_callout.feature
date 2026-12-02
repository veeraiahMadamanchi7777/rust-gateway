Feature: ServiceCallout calls another service from the flow
  Every expected value is taken from the ServiceCallout policy reference.
  Where a scenario looks at the callout request itself it uses a proxy with
  no target (`callout`), so the only call the backend sees is the callout.

  Background:
    Given this proxy endpoint XML:
      """
      <ProxyEndpoint name="default">
        <FaultRules>
          <FaultRule name="RequestVariableNotMessageType">
            <Step>
              <Name>AM-RequestVariableNotMessageType</Name>
            </Step>
            <Condition>(fault.name = "RequestVariableNotMessageType")</Condition>
          </FaultRule>
          <FaultRule name="failed-variable">
            <Step>
              <Name>AM-CalloutFailed</Name>
            </Step>
            <Condition>(request.header.x-use-fault-rule = "true") and (servicecallout.Service-Callout-1.failed = true)</Condition>
          </FaultRule>
        </FaultRules>
        <PreFlow name="PreFlow">
          <Request>
            <Step>
              <Name>AM-Prepare</Name>
            </Step>
            <Step>
              <Name>Service-Callout-1</Name>
            </Step>
          </Request>
          <Response>
            <Step>
              <Name>AM-Reply</Name>
            </Step>
          </Response>
        </PreFlow>
        <HTTPProxyConnection>
          <BasePath>/callout</BasePath>
        </HTTPProxyConnection>
        <RouteRule name="noroute"/>
      </ProxyEndpoint>
      """
    And this policy XML:
      """
      <AssignMessage name="AM-Prepare">
        <AssignVariable>
          <Name>data_str</Name>
          <Value>just a string</Value>
        </AssignVariable>
        <AssignVariable>
          <Name>request.myResourcePath</Name>
          <Value>forecast/today</Value>
        </AssignVariable>
      </AssignMessage>
      """
    And this policy XML:
      """
      <AssignMessage name="AM-Reply">
        <Set>
          <Headers>
            <Header name="X-Callout-Status">{calloutResponse.status.code}</Header>
            <Header name="X-Callout-Header">{calloutResponse.header.X-Backend}</Header>
            <Header name="X-Target-Url">{servicecallout.Service-Callout-1.target.url}</Header>
            <Header name="X-Request-Uri">{servicecallout.requesturi}</Header>
            <Header name="X-Request-Kept">{myRequest.header.X-Kept}</Header>
          </Headers>
          <Payload contentType="text/plain">{calloutResponse.content}</Payload>
          <StatusCode>200</StatusCode>
        </Set>
        <IgnoreUnresolvedVariables>true</IgnoreUnresolvedVariables>
        <AssignTo createNew="true" transport="http" type="response"/>
      </AssignMessage>
      """
    And this policy XML:
      """
      <AssignMessage name="AM-RequestVariableNotMessageType">
        <Set>
          <Payload contentType="text/plain">handled: {fault.name}</Payload>
          <StatusCode>400</StatusCode>
        </Set>
      </AssignMessage>
      """
    And this policy XML:
      """
      <AssignMessage name="AM-CalloutFailed">
        <Set>
          <Payload contentType="text/plain">the callout failed</Payload>
          <StatusCode>502</StatusCode>
        </Set>
      </AssignMessage>
      """

  Rule: The request message

    # Apigee: reference/policies/service-callout-policy#request-element
    Scenario: A request built inline carries the headers, verb and payload that Set names
      Given this policy XML:
        """
        <ServiceCallout name="Service-Callout-1">
          <Request>
            <Set>
              <Headers>
                <Header name="Accept">application/json</Header>
              </Headers>
              <Verb>POST</Verb>
              <Payload contentType="application/json">{"message":"my test message"}</Payload>
            </Set>
            <IgnoreUnresolvedVariables>false</IgnoreUnresolvedVariables>
          </Request>
          <Response>calloutResponse</Response>
          <HTTPTargetConnection>
            <URL>http://example.com</URL>
          </HTTPTargetConnection>
        </ServiceCallout>
        """
      And the inline bundle is deployed to "test"
      When I send GET /callout
      Then the response status is 200
      And the backend received 1 request
      And the backend received a POST request
      And the backend received a request with header "Accept" equal to "application/json"
      And the backend received a request with header "Content-Type" equal to "application/json"
      And the backend received a request with the body:
        """
        {"message":"my test message"}
        """

    # Apigee: reference/policies/service-callout-policy#samples
    # "Google geocoding / define request", first sample.
    Scenario: The documented geocoding sample sets three query parameters from the client's request
      Given this policy XML:
        """
        <ServiceCallout name="ServiceCallout-GeocodingRequest1">
            <DisplayName>Inline request message</DisplayName>
            <Request variable="authenticationRequest">
              <Set>
                <QueryParams>
                  <QueryParam name="address">{request.queryparam.postalcode}</QueryParam>
                  <QueryParam name="region">{request.queryparam.country}</QueryParam>
                  <QueryParam name="sensor">false</QueryParam>
                </QueryParams>
              </Set>
            </Request>
            <Response>GeocodingResponse</Response>
            <Timeout>30000</Timeout>
            <HTTPTargetConnection>
              <URL>https://maps.googleapis.com/maps/api/geocode/json</URL>
            </HTTPTargetConnection>
        </ServiceCallout>
        """
      And this policy XML:
        """
        <AssignMessage name="AM-Geo">
          <Set>
            <Headers>
              <Header name="X-Geo">{GeocodingResponse.content}</Header>
            </Headers>
          </Set>
        </AssignMessage>
        """
      And a proxy "geo" with base path "/geo" that runs "ServiceCallout-GeocodingRequest1, AM-Geo" on the request
      And the inline bundle is deployed to "test"
      And the backend responds with the body:
        """
        {"status":"OK"}
        """
      When I send GET /geo?postalcode=94043&country=US
      Then the response status is 200
      And the gateway called the URL "https://maps.googleapis.com/maps/api/geocode/json?address=94043&region=US&sensor=false"
      And the backend received a request with header "X-Geo" equal to '{"status":"OK"}'

    # Apigee: reference/policies/service-callout-policy#samples
    # "Google geocoding / define request", second sample: the request is
    # formed before the ServiceCallout policy and kept (clearPayload false).
    Scenario: The documented geocoding sample sends a request message an earlier policy made
      Given this policy XML:
        """
        <AssignMessage name="AM-GeocodingRequest">
          <AssignTo createNew="true" type="request">GeocodingRequest</AssignTo>
          <Set>
            <QueryParams>
              <QueryParam name="address">94043</QueryParam>
            </QueryParams>
            <Verb>GET</Verb>
          </Set>
        </AssignMessage>
        """
      And this policy XML:
        """
        <ServiceCallout name="ServiceCallout-GeocodingRequest2">
            <Request clearPayload="false" variable="GeocodingRequest"/>
            <Response>GeocodingResponse</Response>
            <Timeout>30000</Timeout>
            <HTTPTargetConnection>
              <URL>https://maps.googleapis.com/maps/api/geocode/json</URL>
            </HTTPTargetConnection>
        </ServiceCallout>
        """
      And this policy XML:
        """
        <AssignMessage name="AM-Geo">
          <Set>
            <Headers>
              <Header name="X-Geo-Status">{GeocodingResponse.status.code}</Header>
              <Header name="X-Geo-Asked">{GeocodingRequest.queryparam.address}</Header>
            </Headers>
          </Set>
        </AssignMessage>
        """
      And a proxy "geo" with base path "/geo" that runs "AM-GeocodingRequest, ServiceCallout-GeocodingRequest2, AM-Geo" on the request
      And the inline bundle is deployed to "test"
      When I send GET /geo
      Then the response status is 200
      And the gateway called the URL "https://maps.googleapis.com/maps/api/geocode/json?address=94043"
      And the backend received a request with header "X-Geo-Status" equal to "200"
      And the backend received a request with header "X-Geo-Asked" equal to "94043"

    # Apigee: reference/policies/service-callout-policy#request-element
    # "The syntax for the <Remove>, <Copy>, <Add>, and <Set> tags is the same
    # as for the AssignMessage policy."
    Scenario: Add and Copy work on the callout request as they do in AssignMessage
      Given this policy XML:
        """
        <ServiceCallout name="Service-Callout-1">
          <Request variable="myRequest">
            <Copy source="request">
              <Headers>
                <Header name="X-Trace"/>
              </Headers>
            </Copy>
            <Add>
              <QueryParams>
                <QueryParam name="page">2</QueryParam>
              </QueryParams>
            </Add>
          </Request>
          <Response>calloutResponse</Response>
          <HTTPTargetConnection>
            <URL>http://example.com/items</URL>
          </HTTPTargetConnection>
        </ServiceCallout>
        """
      And the inline bundle is deployed to "test"
      And the request header "X-Trace" is "abc-123"
      When I send GET /callout
      Then the response status is 200
      And the backend received a request with path "/items"
      And the backend received a request with header "X-Trace" equal to "abc-123"
      And the backend received a request with query parameter "page" equal to "2"

    # Apigee: reference/policies/service-callout-policy#request-attributes
    # clearPayload defaults to true: "the variable containing the request
    # message is cleared after the request is sent".
    Scenario: The request variable is cleared after the call unless clearPayload is false
      Given this policy XML:
        """
        <ServiceCallout name="Service-Callout-1">
          <Request variable="myRequest">
            <Set>
              <Headers>
                <Header name="X-Kept">kept</Header>
              </Headers>
            </Set>
          </Request>
          <Response>calloutResponse</Response>
          <HTTPTargetConnection>
            <URL>http://example.com</URL>
          </HTTPTargetConnection>
        </ServiceCallout>
        """
      And the inline bundle is deployed to "test"
      When I send GET /callout
      Then the response status is 200
      And the backend received a request with header "X-Kept" equal to "kept"
      And the response header "X-Request-Kept" is ""

    # Apigee: reference/policies/service-callout-policy#request-attributes
    Scenario: With clearPayload false the request message is still there after the call
      Given this policy XML:
        """
        <ServiceCallout name="Service-Callout-1">
          <Request clearPayload="false" variable="myRequest">
            <Set>
              <Headers>
                <Header name="X-Kept">kept</Header>
              </Headers>
            </Set>
          </Request>
          <Response>calloutResponse</Response>
          <HTTPTargetConnection>
            <URL>http://example.com</URL>
          </HTTPTargetConnection>
        </ServiceCallout>
        """
      And the inline bundle is deployed to "test"
      When I send GET /callout
      Then the response header "X-Request-Kept" is "kept"

    # Apigee: reference/policies/service-callout-policy#request-ignoreunresolvedvariables-element
    # Default false. The fault for an unresolved variable is the page's
    # ExecutionFailed: "The policy is asked to handle input that is malformed
    # or otherwise invalid."
    Scenario: An unresolved variable in the request fails the policy by default
      Given this policy XML:
        """
        <ServiceCallout name="Service-Callout-1">
          <Request>
            <Set>
              <Headers>
                <Header name="X-User">{no.such.variable}</Header>
              </Headers>
            </Set>
          </Request>
          <Response>calloutResponse</Response>
          <HTTPTargetConnection>
            <URL>http://example.com</URL>
          </HTTPTargetConnection>
        </ServiceCallout>
        """
      And the inline bundle is deployed to "test"
      When I send GET /callout
      Then the response status is 500
      And the fault code is "steps.servicecallout.ExecutionFailed"
      And the backend received 0 requests

    # Apigee: reference/policies/service-callout-policy#request-ignoreunresolvedvariables-element
    Scenario: With IgnoreUnresolvedVariables true an unresolved variable is sent as empty
      Given this policy XML:
        """
        <ServiceCallout name="Service-Callout-1">
          <Request clearPayload="true" variable="myRequest">
            <IgnoreUnresolvedVariables>true</IgnoreUnresolvedVariables>
            <Set>
              <Headers>
                <Header name="X-User">{no.such.variable}</Header>
              </Headers>
            </Set>
          </Request>
          <Response>calloutResponse</Response>
          <HTTPTargetConnection>
            <URL>http://example.com</URL>
          </HTTPTargetConnection>
        </ServiceCallout>
        """
      And the inline bundle is deployed to "test"
      When I send GET /callout
      Then the response status is 200
      And the backend received a request with header "X-User" equal to ""

  Rule: The response, and leaving it out

    # Apigee: reference/policies/service-callout-policy#response-element
    # Apigee: reference/policies/service-callout-policy#flow-variables
    Scenario: The response message is kept in the variable Response names
      Given this policy XML:
        """
        <ServiceCallout name="Service-Callout-1">
          <Response>calloutResponse</Response>
          <HTTPTargetConnection>
            <URL>http://example.com</URL>
          </HTTPTargetConnection>
        </ServiceCallout>
        """
      And the inline bundle is deployed to "test"
      And the backend responds with the header "X-Backend" set to "mock"
      And the backend responds with the body:
        """
        hello from the service
        """
      When I send GET /callout
      Then the response status is 200
      And the response body is "hello from the service"
      And the response header "X-Callout-Status" is "200"
      And the response header "X-Callout-Header" is "mock"

    # Apigee: reference/policies/service-callout-policy#response-element
    # "If this element is omitted, the API proxy does not wait for a
    # response; API Proxy flow execution continues with any subsequent flow
    # steps ... there is no way for the proxy flow to detect a failure in
    # the remote call."
    Scenario: Without Response the call is still made and the flow goes on
      Given this policy XML:
        """
        <ServiceCallout name="Service-Callout-1">
          <Request>
            <Set>
              <Verb>POST</Verb>
              <Payload contentType="text/plain">log this</Payload>
            </Set>
          </Request>
          <HTTPTargetConnection>
            <URL>http://logs.example.com/collect</URL>
          </HTTPTargetConnection>
        </ServiceCallout>
        """
      And the inline bundle is deployed to "test"
      When I send GET /callout
      Then the response status is 200
      And the backend eventually receives 1 request
      And the backend received a request with path "/collect"

    # Apigee: reference/policies/service-callout-policy#response-element
    Scenario: Without Response the flow does not wait for a slow service
      Given this policy XML:
        """
        <ServiceCallout name="Service-Callout-1">
          <Timeout>300</Timeout>
          <HTTPTargetConnection>
            <URL>http://logs.example.com/collect</URL>
          </HTTPTargetConnection>
        </ServiceCallout>
        """
      And the inline bundle is deployed to "test"
      And the backend takes 2000 ms to respond
      When I send GET /callout
      Then the response status is 200

    # Apigee: reference/policies/service-callout-policy#response-element
    Scenario: Without Response a failing service is not noticed by the flow
      Given this policy XML:
        """
        <ServiceCallout name="Service-Callout-1">
          <HTTPTargetConnection>
            <URL>http://logs.example.com/collect</URL>
          </HTTPTargetConnection>
        </ServiceCallout>
        """
      And the inline bundle is deployed to "test"
      And the backend responds with status 503
      When I send GET /callout
      Then the response status is 200

    # Apigee: reference/policies/service-callout-policy#response-element
    Scenario: Without Response an unreachable service is not noticed by the flow
      Given this policy XML:
        """
        <ServiceCallout name="Service-Callout-1">
          <HTTPTargetConnection>
            <URL>http://logs.example.com/collect</URL>
          </HTTPTargetConnection>
        </ServiceCallout>
        """
      And the inline bundle is deployed to "test"
      And the backend is down
      When I send GET /callout
      Then the response status is 200

  Rule: Timeout

    # Apigee: reference/policies/service-callout-policy#timeout-element
    # "If the ServiceCallout hits a timeout, an HTTP 500 is returned, the
    # policy fails, and the API proxy goes into an error state".
    Scenario: A service slower than Timeout fails the policy with a 500
      Given this policy XML:
        """
        <ServiceCallout name="Service-Callout-1">
          <Response>calloutResponse</Response>
          <Timeout>100</Timeout>
          <HTTPTargetConnection>
            <URL>http://example.com</URL>
          </HTTPTargetConnection>
        </ServiceCallout>
        """
      And the inline bundle is deployed to "test"
      And the backend takes 600 ms to respond
      When I send GET /callout
      Then the response status is 500
      And the fault code is "steps.servicecallout.ExecutionFailed"

  Rule: The connection

    # Apigee: reference/policies/service-callout-policy#samples
    # "URL as a variable".
    Scenario: A variable in the URL is filled in for each call
      Given this policy XML:
        """
        <ServiceCallout name="Service-Callout-1">
          <Response>calloutResponse</Response>
          <HTTPTargetConnection>
              <URL>http://example.com/{request.myResourcePath}</URL>
          </HTTPTargetConnection>
        </ServiceCallout>
        """
      And the inline bundle is deployed to "test"
      When I send GET /callout
      Then the response status is 200
      And the gateway called the URL "http://example.com/forecast/today"
      And the backend received a request with path "/forecast/today"

    # Apigee: reference/policies/service-callout-policy#flow-variables
    # servicecallout.requesturi: "The URI is the TargetEndpoint URL without
    # the protocol and domain specification."
    # servicecallout.{policy-name}.target.url: "The target URL".
    Scenario: The target URL and the request URI of the callout are flow variables
      Given this policy XML:
        """
        <ServiceCallout name="Service-Callout-1">
          <Request>
            <Set>
              <QueryParams>
                <QueryParam name="w">12797282</QueryParam>
              </QueryParams>
            </Set>
          </Request>
          <Response>calloutResponse</Response>
          <HTTPTargetConnection>
            <URL>http://mocktarget.apigee.net/forecastrss</URL>
          </HTTPTargetConnection>
        </ServiceCallout>
        """
      And the inline bundle is deployed to "test"
      When I send GET /callout
      Then the response header "X-Target-Url" is "http://mocktarget.apigee.net/forecastrss?w=12797282"
      And the response header "X-Request-Uri" is "/forecastrss?w=12797282"

    # Apigee: reference/policies/service-callout-policy#samples
    # "Call target servers".
    Scenario: The documented load balancer sample spreads calls over two target servers
      Given this policy XML:
        """
        <ServiceCallout async="false" continueOnError="false" enabled="true" name="service-callout">
            <DisplayName>service-callout</DisplayName>
            <Properties/>
            <Request clearPayload="true" variable="myRequest">
                <IgnoreUnresolvedVariables>false</IgnoreUnresolvedVariables>
            </Request>
            <Response>myResponse</Response>
            <HTTPTargetConnection>
                <LoadBalancer>
                    <Algorithm>RoundRobin</Algorithm>
                    <Server name="httpbin"/>
                    <Server name="yahoo"/>
                </LoadBalancer>
                <Path>/get</Path>
            </HTTPTargetConnection>
        </ServiceCallout>
        """
      And this proxy endpoint XML:
        """
        <ProxyEndpoint name="default">
          <PreFlow name="PreFlow">
            <Request>
              <Step>
                <Name>service-callout</Name>
              </Step>
            </Request>
          </PreFlow>
          <HTTPProxyConnection>
            <BasePath>/balanced</BasePath>
          </HTTPProxyConnection>
          <RouteRule name="noroute"/>
        </ProxyEndpoint>
        """
      And the inline bundle is deployed to "test"
      When I call the management API POST /environments/test/targetservers with body:
        """
        {"name": "yahoo", "host": "yahoo.example.com", "port": 8080, "isEnabled": true}
        """
      And I call the management API POST /environments/test/targetservers with body:
        """
        {"name": "httpbin", "host": "httpbin.example.org", "port": 80, "isEnabled": true}
        """
      And I send GET /balanced 2 times
      Then the response statuses were "200, 200"
      And the backend received 2 requests
      And the gateway called the URL "http://httpbin.example.org:80/get"
      And the gateway called the URL "http://yahoo.example.com:8080/get"

    # Apigee: api-platform/deploy/load-balancing-across-backend-servers#least-connections
    # The page sends a request to the server with the fewest open connections and
    # does not say which one wins a tie; the target endpoint takes the first listed.
    @assumed
    Scenario: LeastConnections in a ServiceCallout sends calls to the first listed server on a tie
      Given this policy XML:
        """
        <ServiceCallout name="service-callout">
            <Request variable="myRequest"/>
            <Response>myResponse</Response>
            <HTTPTargetConnection>
                <LoadBalancer>
                    <Algorithm>LeastConnections</Algorithm>
                    <Server name="httpbin"/>
                    <Server name="yahoo"/>
                </LoadBalancer>
                <Path>/get</Path>
            </HTTPTargetConnection>
        </ServiceCallout>
        """
      And this proxy endpoint XML:
        """
        <ProxyEndpoint name="default">
          <PreFlow name="PreFlow">
            <Request>
              <Step>
                <Name>service-callout</Name>
              </Step>
            </Request>
          </PreFlow>
          <HTTPProxyConnection>
            <BasePath>/balanced</BasePath>
          </HTTPProxyConnection>
          <RouteRule name="noroute"/>
        </ProxyEndpoint>
        """
      And the inline bundle is deployed to "test"
      When I call the management API POST /environments/test/targetservers with body:
        """
        {"name": "yahoo", "host": "yahoo.example.com", "port": 8080, "isEnabled": true}
        """
      And I call the management API POST /environments/test/targetservers with body:
        """
        {"name": "httpbin", "host": "httpbin.example.org", "port": 80, "isEnabled": true}
        """
      And I send GET /balanced 3 times
      Then the response statuses were "200, 200, 200"
      And the gateway called the URL "http://httpbin.example.org:80/get" 3 times

    # Apigee: reference/policies/service-callout-policy#samples
    # "Local call to an internal proxy".
    Scenario: The documented local connection calls a proxy of the same environment by name
      Given the Apigee bundle "compat/data-manager" is deployed to "test"
      And the backend responds with the body:
        """
        data from the manager
        """
      And this policy XML:
        """
        <ServiceCallout name="Service-Callout-1">
          <Request>
            <Set>
              <Path>/records/7</Path>
            </Set>
          </Request>
          <Response>calloutResponse</Response>
          <LocalTargetConnection>
              <APIProxy>data-manager</APIProxy>
              <ProxyEndpoint>default</ProxyEndpoint>
          </LocalTargetConnection>
        </ServiceCallout>
        """
      And the inline bundle is deployed to "test"
      When I send GET /callout
      Then the response status is 200
      And the response body is "data from the manager"
      And the gateway called the URL "https://datastore.internal.example.com/v1/records/7"

    # Apigee: reference/policies/service-callout-policy#localtargetconnection-path-element
    Scenario: A local connection can name the proxy by its path
      Given the Apigee bundle "compat/data-manager" is deployed to "test"
      And the backend responds with the body:
        """
        data from the manager
        """
      And this policy XML:
        """
        <ServiceCallout name="Service-Callout-1">
          <Response>calloutResponse</Response>
          <LocalTargetConnection>
             <Path>/data-manager</Path>
          </LocalTargetConnection>
        </ServiceCallout>
        """
      And the inline bundle is deployed to "test"
      When I send GET /callout
      Then the response status is 200
      And the response body is "data from the manager"
      And the backend received 1 request

  Rule: Runtime errors

    # Apigee: reference/policies/service-callout-policy#runtime-errors
    # ExecutionFailed, 500: "The backend target service returns an error
    # status (by default, 4xx or 5xx)."
    Scenario: A 404 from the service raises ExecutionFailed
      Given this policy XML:
        """
        <ServiceCallout name="Service-Callout-1">
          <Response>calloutResponse</Response>
          <HTTPTargetConnection>
            <URL>http://example.com</URL>
          </HTTPTargetConnection>
        </ServiceCallout>
        """
      And the inline bundle is deployed to "test"
      And the backend responds with status 404
      When I send GET /callout
      Then the response status is 500
      And the fault code is "steps.servicecallout.ExecutionFailed"

    # Apigee: reference/policies/service-callout-policy#runtime-errors
    # ExecutionFailed, 500: "The backend target service returns an error
    # status (by default, 4xx or 5xx)."
    Scenario: A 503 from the service raises ExecutionFailed
      Given this policy XML:
        """
        <ServiceCallout name="Service-Callout-1">
          <Response>calloutResponse</Response>
          <HTTPTargetConnection>
            <URL>http://example.com</URL>
          </HTTPTargetConnection>
        </ServiceCallout>
        """
      And the inline bundle is deployed to "test"
      And the backend responds with status 503
      When I send GET /callout
      Then the response status is 500
      And the fault code is "steps.servicecallout.ExecutionFailed"

    # Apigee: reference/policies/service-callout-policy#response-element
    # "If the remote call fails for any reason, the policy returns an error."
    Scenario: A service that cannot be reached raises ExecutionFailed
      Given this policy XML:
        """
        <ServiceCallout name="Service-Callout-1">
          <Response>calloutResponse</Response>
          <HTTPTargetConnection>
            <URL>http://example.com</URL>
          </HTTPTargetConnection>
        </ServiceCallout>
        """
      And the inline bundle is deployed to "test"
      And the backend is down
      When I send GET /callout
      Then the response status is 500
      And the fault code is "steps.servicecallout.ExecutionFailed"

    # Apigee: reference/policies/service-callout-policy#runtime-errors
    # Apigee: reference/policies/service-callout-policy#example-error-response
    Scenario: A request variable that holds a string raises RequestVariableNotMessageType
      Given this policy XML:
        """
        <ServiceCallout name="Service-Callout-1">
          <Request variable="data_str"/>
          <Response>calloutResponse</Response>
          <HTTPTargetConnection>
            <URL>http://example.com</URL>
          </HTTPTargetConnection>
        </ServiceCallout>
        """
      And the inline bundle is deployed to "test"
      When I send GET /callout
      Then the response status is 400
      And the response body is "handled: RequestVariableNotMessageType"
      And the backend received 0 requests

    # Apigee: reference/policies/service-callout-policy#runtime-errors
    # Apigee: reference/policies/service-callout-policy#example-error-response
    Scenario: The default error response for RequestVariableNotMessageType is the documented one
      Given this policy XML:
        """
        <ServiceCallout name="ServiceCalloutGetMockResponse">
          <Request variable="data_str"/>
          <Response>calloutResponse</Response>
          <HTTPTargetConnection>
            <URL>http://example.com</URL>
          </HTTPTargetConnection>
        </ServiceCallout>
        """
      And a proxy "mock" with base path "/mock" that runs "AM-Prepare, ServiceCalloutGetMockResponse" on the request
      And the inline bundle is deployed to "test"
      When I send GET /mock
      Then the response status is 500
      And the fault code is "steps.servicecallout.RequestVariableNotMessageType"
      And the fault string is "ServiceCallout[ServiceCalloutGetMockResponse]: request variable data_str value is not of type Message"

    # Apigee: reference/policies/service-callout-policy#runtime-errors
    # "The Request variable specified in the policy is not of type
    # RequestMessage. For example, if it's a Response type".
    Scenario: A request variable that holds a response message raises RequestVariableNotRequestMessageType
      Given this policy XML:
        """
        <AssignMessage name="AM-MakeResponse">
          <AssignTo createNew="true" type="response">notARequest</AssignTo>
          <Set>
            <StatusCode>200</StatusCode>
            <Payload contentType="text/plain">a response</Payload>
          </Set>
        </AssignMessage>
        """
      And this policy XML:
        """
        <ServiceCallout name="SC-WrongType">
          <Request variable="notARequest"/>
          <Response>calloutResponse</Response>
          <HTTPTargetConnection>
            <URL>http://example.com</URL>
          </HTTPTargetConnection>
        </ServiceCallout>
        """
      And a proxy "wrong" with base path "/wrong" that runs "AM-MakeResponse, SC-WrongType" on the request
      And the inline bundle is deployed to "test"
      When I send GET /wrong
      Then the response status is 500
      And the fault code is "steps.servicecallout.RequestVariableNotRequestMessageType"
      And the backend received 0 requests

    # Apigee: reference/policies/service-callout-policy#fault-variables
    # servicecallout.{policy_name}.failed is true when the policy fails.
    Scenario: servicecallout.<policy>.failed is true in the fault rules after a failure
      Given this policy XML:
        """
        <ServiceCallout name="Service-Callout-1">
          <Response>calloutResponse</Response>
          <HTTPTargetConnection>
            <URL>http://example.com</URL>
          </HTTPTargetConnection>
        </ServiceCallout>
        """
      And the inline bundle is deployed to "test"
      And the backend responds with status 500
      And the request header "x-use-fault-rule" is "true"
      When I send GET /callout
      Then the response status is 502
      And the response body is "the callout failed"

  Rule: Deployment errors

    # Apigee: reference/policies/service-callout-policy#deployment-errors
    Scenario: URLMissing: an HTTPTargetConnection with no URL is refused
      Given this policy XML:
        """
        <ServiceCallout name="Service-Callout-1">
          <Response>calloutResponse</Response>
          <HTTPTargetConnection>
            <URL></URL>
          </HTTPTargetConnection>
        </ServiceCallout>
        """
      When I deploy the inline bundle to "test"
      Then the deployment is refused
      And the deployment error mentions "URLMissing"

    # Apigee: reference/policies/service-callout-policy#deployment-errors
    Scenario: ConnectionInfoMissing: a policy with neither connection element is refused
      Given this policy XML:
        """
        <ServiceCallout name="Service-Callout-1">
          <Response>calloutResponse</Response>
        </ServiceCallout>
        """
      When I deploy the inline bundle to "test"
      Then the deployment is refused
      And the deployment error mentions "ConnectionInfoMissing"

    # Apigee: reference/policies/service-callout-policy#deployment-errors
    Scenario: InvalidTimeoutValue: a Timeout of 0 is refused
      Given this policy XML:
        """
        <ServiceCallout name="Service-Callout-1">
          <Response>calloutResponse</Response>
          <Timeout>0</Timeout>
          <HTTPTargetConnection>
            <URL>http://example.com</URL>
          </HTTPTargetConnection>
        </ServiceCallout>
        """
      When I deploy the inline bundle to "test"
      Then the deployment is refused
      And the deployment error mentions "InvalidTimeoutValue"

    # Apigee: reference/policies/service-callout-policy#deployment-errors
    Scenario: InvalidTimeoutValue: a Timeout of -5 is refused
      Given this policy XML:
        """
        <ServiceCallout name="Service-Callout-1">
          <Response>calloutResponse</Response>
          <Timeout>-5</Timeout>
          <HTTPTargetConnection>
            <URL>http://example.com</URL>
          </HTTPTargetConnection>
        </ServiceCallout>
        """
      When I deploy the inline bundle to "test"
      Then the deployment is refused
      And the deployment error mentions "InvalidTimeoutValue"

  Rule: What migrate-check says about a ServiceCallout

    @gateway-only
    Scenario: Google authentication is not supported and the policy is refused by name
      Given this policy XML:
        """
        <ServiceCallout name="ServiceCallout-sm">
          <Response>SecretManagerResponse</Response>
          <Timeout>30000</Timeout>
          <HTTPTargetConnection>
            <Authentication>
              <GoogleAccessToken>
                <Scopes>
                  <Scope>https://www.googleapis.com/auth/cloud-platform</Scope>
                </Scopes>
              </GoogleAccessToken>
            </Authentication>
            <URL>
              https://secretmanager.googleapis.com/v1/projects/project-id/secrets/secret-id
            </URL>
          </HTTPTargetConnection>
        </ServiceCallout>
        """
      When I run migrate-check on the inline bundle
      Then the migration report lists "ServiceCallout-sm" as "unsupported"
      And the migration report mentions "Authentication"

    @gateway-only
    Scenario: SSLInfo is supported in full, two-way TLS through key and trust stores included
      Given this policy XML:
        """
        <ServiceCallout name="SC-OneWay">
          <Response>calloutResponse</Response>
          <HTTPTargetConnection>
            <URL>https://example.com</URL>
            <SSLInfo>
              <Enabled>true</Enabled>
            </SSLInfo>
          </HTTPTargetConnection>
        </ServiceCallout>
        """
      And this policy XML:
        """
        <ServiceCallout name="SC-TwoWay">
          <Response>calloutResponse</Response>
          <HTTPTargetConnection>
              <URL>https://example.com</URL>
              <SSLInfo>
                  <Enabled>true</Enabled>
                  <ClientAuthEnabled>true</ClientAuthEnabled>
                  <KeyStore>ref://mykeystoreref</KeyStore>
                  <KeyAlias>myKey</KeyAlias>
                  <TrustStore>myTruststore</TrustStore>
                  <Ciphers/>
                  <Protocols/>
              </SSLInfo>
          </HTTPTargetConnection>
        </ServiceCallout>
        """
      When I run migrate-check on the inline bundle
      Then the migration report lists "SC-OneWay" as "supported"
      And the migration report lists "SC-TwoWay" as "supported"

    @gateway-only
    Scenario: The documented load balancer and local connection samples are supported in full
      Given this policy XML:
        """
        <ServiceCallout async="false" continueOnError="false" enabled="true" name="service-callout">
            <DisplayName>service-callout</DisplayName>
            <Properties/>
            <Request clearPayload="true" variable="myRequest">
                <IgnoreUnresolvedVariables>false</IgnoreUnresolvedVariables>
            </Request>
            <Response>myResponse</Response>
            <HTTPTargetConnection>
                <LoadBalancer>
                    <Algorithm>RoundRobin</Algorithm>
                    <Server name="httpbin"/>
                    <Server name="yahoo"/>
                </LoadBalancer>
                <Path>/get</Path>
            </HTTPTargetConnection>
        </ServiceCallout>
        """
      And this policy XML:
        """
        <ServiceCallout name="SC-Local">
          <Response>calloutResponse</Response>
          <LocalTargetConnection>
              <APIProxy>data-manager</APIProxy>
              <ProxyEndpoint>default</ProxyEndpoint>
          </LocalTargetConnection>
        </ServiceCallout>
        """
      When I run migrate-check on the inline bundle
      Then the migration report lists "service-callout" as "supported"
      And the migration report lists "SC-Local" as "supported"
