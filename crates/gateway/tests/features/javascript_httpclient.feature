Feature: JavaScript callouts with httpClient
  Every expected value is taken from "Making JavaScript callouts with
  httpClient" on the JavaScript object model page. The proxy has no
  target, so the only calls the backend sees are the script's.

  Background:
    Given this proxy endpoint XML:
      """
      <ProxyEndpoint name="default">
        <PreFlow name="PreFlow">
          <Request>
            <Step>
              <Name>JS-Callout</Name>
            </Step>
          </Request>
          <Response>
            <Step>
              <Name>AM-Reply</Name>
            </Step>
          </Response>
        </PreFlow>
        <HTTPProxyConnection>
          <BasePath>/mashup</BasePath>
        </HTTPProxyConnection>
        <RouteRule name="noroute"/>
      </ProxyEndpoint>
      """
    And this policy XML:
      """
      <AssignMessage name="AM-Reply">
        <Set>
          <Payload contentType="text/plain">{out}</Payload>
          <StatusCode>200</StatusCode>
        </Set>
        <IgnoreUnresolvedVariables>true</IgnoreUnresolvedVariables>
        <AssignTo createNew="true" transport="http" type="response"/>
      </AssignMessage>
      """
    And this policy XML:
      """
      <Javascript name="JS-Callout" timeLimit="2000">
        <ResourceURL>jsc://callout.js</ResourceURL>
      </Javascript>
      """

  # Apigee: reference/javascript-object-model#about-httpclient
  # "Instantiate a Request object, assign to it a URL ... and call
  # httpClient.send with that request object."
  Scenario: The basic usage pattern sends a GET to the request's url
    Given the resource file "jsc/callout.js":
      """
      var myRequest = new Request();
      myRequest.url = "http://www.example.com";
      var exchangeObj = httpClient.send(myRequest);
      exchangeObj.waitForComplete();
      context.setVariable("out", "sent " + exchangeObj.isSuccess());
      """
    And the inline bundle is deployed to "test"
    When I send GET /mashup
    Then the response body is "sent true"
    And the gateway called the URL "http://www.example.com"
    And the backend received a GET request

  # Apigee: reference/javascript-object-model#httpclient-reference
  # httpClient.get(url) returns an exchange with isError(), isSuccess(),
  # isComplete(), waitForComplete(), getResponse() and getError();
  # getResponse() "has the identical methods and properties as the
  # context.proxyResponse object" (headers, status, content).
  Scenario: get(url) returns an exchange whose response is read after waitForComplete
    Given the resource file "jsc/callout.js":
      """
      var exchangeObj = httpClient.get("http://www.example.com/items");
      var before = exchangeObj.isComplete();
      exchangeObj.waitForComplete();
      var response = exchangeObj.getResponse();
      context.setVariable("out", [
        before, exchangeObj.isComplete(), exchangeObj.isSuccess(), exchangeObj.isError(),
        response.status.code, response.status.message, response.headers['X-Backend'],
        response.content.asJSON.items.length, String(exchangeObj.getError())
      ].join("|"));
      """
    And the inline bundle is deployed to "test"
    And the backend responds with the header "X-Backend" set to "mock"
    And the backend responds with the body:
      """
      {"items":[1,2,3]}
      """
    When I send GET /mashup
    Then the response body is "false|true|true|false|200|OK|mock|3|undefined"
    And the gateway called the URL "http://www.example.com/items"

  # Apigee: reference/javascript-object-model#httpclient-reference
  # The page's example: a Request with a URL, a verb and headers, and a
  # callback onComplete(response, error) given to httpClient.get.
  Scenario: The documented callback example sets a variable from the response
    Given the resource file "jsc/callout.js":
      """
      // Add the required the headers for making a specific API request
      var headers = {'X-SOME-HEADER' : 'some value' };
      // Make a GET API request along with headers
      var myRequest = new Request("http://www.example.com","GET",headers);

      // Define the callback function and process the response from the GET API request
      function onComplete(response,error) {
       // Check if the HTTP request was successful
          if (response) {
            context.setVariable('example.status', response.status);
           } else {
            context.setVariable('example.error', 'Woops: ' + error);
           }
          context.setVariable("out", context.getVariable('example.status') + " " + context.getVariable('example.error'));
      }

      // Specify the callback Function as an argument
      httpClient.get(myRequest, onComplete);
      """
    And the inline bundle is deployed to "test"
    When I send GET /mashup
    Then the response body is "200 null"
    And the backend received a request with header "X-SOME-HEADER" equal to "some value"

  # Apigee: reference/javascript-object-model#httpclient-reference
  # The same example when the server cannot be reached: the callback gets
  # no response and an error.
  Scenario: The documented callback example reports an error when the server cannot be reached
    Given the resource file "jsc/callout.js":
      """
      var myRequest = new Request("http://www.example.com","GET",{});
      function onComplete(response,error) {
          if (response) {
            context.setVariable('example.status', response.status);
           } else {
            context.setVariable('example.error', 'Woops: ' + error);
           }
          context.setVariable("out", String(context.getVariable('example.error')).substring(0, 5));
      }
      httpClient.get(myRequest, onComplete);
      """
    And the inline bundle is deployed to "test"
    And the backend is down
    When I send GET /mashup
    Then the response body is "Woops"

  # Apigee: reference/javascript-object-model#httpclient-reference
  # isError(): "Returns true if the httpClient was unable to connect to the
  # server ... If isError() returns true, then a call to getResponse()
  # returns the JavaScript undefined"; getError() "returns the error
  # message as a string".
  Scenario: An exchange that could not connect is an error with no response
    Given the resource file "jsc/callout.js":
      """
      var exchangeObj = httpClient.get("http://www.example.com");
      exchangeObj.waitForComplete();
      context.setVariable("out", [exchangeObj.isError(), exchangeObj.isSuccess(), exchangeObj.isComplete(),
        typeof exchangeObj.getResponse(), typeof exchangeObj.getError()].join("|"));
      """
    And the inline bundle is deployed to "test"
    And the backend is down
    When I send GET /mashup
    Then the response body is "true|false|true|undefined|string"

  # Apigee: reference/javascript-object-model#httpclient-reference
  # "HTTP status codes 4xx and 5xx result in isError() false, as the
  # connection completed and a valid response code was returned."
  Scenario: A 500 from the server is not an error of the exchange
    Given the resource file "jsc/callout.js":
      """
      var exchangeObj = httpClient.get("http://www.example.com");
      exchangeObj.waitForComplete();
      context.setVariable("out", exchangeObj.isError() + "|" + exchangeObj.getResponse().status.code);
      """
    And the inline bundle is deployed to "test"
    And the backend responds with status 500
    When I send GET /mashup
    Then the response body is "false|500"

  # Apigee: reference/javascript-object-model#making-javascript-callouts-with-httpclient
  # "make multiple, parallel, asynchronous HTTP requests".
  Scenario: Several requests run in parallel within the time limit
    Given the resource file "jsc/callout.js":
      """
      var done = [];
      function collect(name) {
        return function (response, error) {
          done.push(name + "=" + (response ? response.status.code : error));
          context.setVariable("out", done.sort().join(","));
        };
      }
      httpClient.get("http://one.example.com/a", collect("a"));
      httpClient.get("http://two.example.com/b", collect("b"));
      httpClient.get("http://three.example.com/c", collect("c"));
      """
    And the inline bundle is deployed to "test"
    And the backend takes 800 ms to respond
    When I send GET /mashup
    Then the response body is "a=200,b=200,c=200"
    And the backend received 3 requests

  # Apigee: reference/javascript-object-model#httpclient-reference
  # send() takes "a fully configured Request object containing the
  # properties of the HTTP request".
  @assumed
  # Assumed: the page shows a Request built from (url, verb, headers) only;
  # a fourth argument is the body, and the object's properties are url,
  # method, headers and body.
  Scenario: send posts the Request's verb, headers and body
    Given the resource file "jsc/callout.js":
      """
      var myRequest = new Request("http://www.example.com/orders", "POST",
        {'Content-Type': 'application/json'}, JSON.stringify({id: 7}));
      var exchange = httpClient.send(myRequest);
      exchange.waitForComplete();
      context.setVariable("out", myRequest.method + " " + exchange.getResponse().status.code);
      """
    And the inline bundle is deployed to "test"
    And the backend responds with status 201
    When I send GET /mashup
    Then the response body is "POST 201"
    And the backend received a POST request
    And the backend received a request with path "/orders"
    And the backend received a request with header "Content-Type" equal to "application/json"
    And the backend received a request with the body:
      """
      {"id":7}
      """

  # Apigee: reference/policies/javascript-policy#javascript-attributes
  # timeLimit is "the maximum time (in milliseconds) a script can execute".
  @assumed
  # Assumed: the time a script spends waiting for httpClient (in
  # waitForComplete or for its callbacks) counts towards timeLimit.
  Scenario: Waiting for a slow server past timeLimit fails the policy
    Given the resource file "jsc/callout.js":
      """
      var exchangeObj = httpClient.get("http://www.example.com");
      exchangeObj.waitForComplete();
      context.setVariable("out", "finished");
      """
    And this policy XML:
      """
      <Javascript name="JS-Callout" timeLimit="200">
        <ResourceURL>jsc://callout.js</ResourceURL>
      </Javascript>
      """
    And the inline bundle is deployed to "test"
    And the backend takes 1500 ms to respond
    When I send GET /mashup
    Then the response status is 500
    And the fault code is "steps.javascript.ScriptExecutionFailed"
    And the response body contains "Javascript runtime exceeded limit of 200ms"
