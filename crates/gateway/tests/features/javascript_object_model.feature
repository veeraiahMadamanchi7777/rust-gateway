Feature: The JavaScript object model: context, request, response, properties, print and crypto
  Every expected value is taken from the JavaScript object model page. A
  script's result is shown by `AM-Out`, which copies the variable `out`
  into the request header `X-Out` that the backend receives.

  Background:
    Given this policy XML:
      """
      <AssignMessage name="AM-Out">
        <Set>
          <Headers>
            <Header name="X-Out">{out}</Header>
          </Headers>
        </Set>
        <IgnoreUnresolvedVariables>true</IgnoreUnresolvedVariables>
      </AssignMessage>
      """

  Rule: context

    # Apigee: reference/javascript-object-model#the-context-object
    Scenario: The page's first example reads a form parameter into a variable in the proxy request flow
      Given this policy XML:
        """
        <Javascript name="JS-1" timeLimit="200">
          <Source>
        if (context.flow=="PROXY_REQ_FLOW") {
             var username = context.getVariable("request.formparam.user");
             context.setVariable("USER.name", username);
        }
        context.setVariable("out", context.getVariable("USER.name"));
          </Source>
        </Javascript>
        """
      And a proxy "js" with base path "/js" that runs "JS-1, AM-Out" on the request
      And the inline bundle is deployed to "test"
      And the request header "Content-Type" is "application/x-www-form-urlencoded"
      When I send POST /js with body:
        """
        user=Jenny
        """
      Then the backend received a request with header "X-Out" equal to "Jenny"

    # Apigee: reference/javascript-object-model#context-object-methods
    Scenario: getVariable, setVariable and removeVariable work on flow variables
      Given this policy XML:
        """
        <AssignMessage name="AM-Seed">
          <AssignVariable>
            <Name>seeded</Name>
            <Value>by a policy</Value>
          </AssignVariable>
          <AssignVariable>
            <Name>doomed</Name>
            <Value>still here</Value>
          </AssignVariable>
        </AssignMessage>
        """
      And this policy XML:
        """
        <Javascript name="JS-1" timeLimit="200">
          <Source>
        var before = context.getVariable("doomed");
        context.removeVariable("doomed");
        var after = context.getVariable("doomed");
        var missing = context.getVariable("never.set");
        context.setVariable("USER.name", "Will");
        context.setVariable("out", [context.getVariable("seeded"), before, String(after), String(missing),
          context.getVariable("USER.name"), context.getVariable("request.verb")].join("|"));
          </Source>
        </Javascript>
        """
      And a proxy "js" with base path "/js" that runs "AM-Seed, JS-1, AM-Out" on the request
      And the inline bundle is deployed to "test"
      When I send GET /js
      Then the backend received a request with header "X-Out" equal to "by a policy|still here|null|null|Will|GET"

    # Apigee: reference/javascript-object-model#context-object-methods
    # The page's setVariable example writes the target URL.
    Scenario: Setting target.url from a script sends the call there
      Given this policy XML:
        """
        <AssignMessage name="AM-User">
          <AssignVariable>
            <Name>USER.name</Name>
            <Value>Will</Value>
          </AssignVariable>
        </AssignMessage>
        """
      And this policy XML:
        """
        <Javascript name="JS-1" timeLimit="200">
          <Source>context.setVariable("target.url", "http://mocktarget.apigee.net/user?user="+context.getVariable("USER.name"));</Source>
        </Javascript>
        """
      And a proxy "js" with base path "/js" that runs "AM-User, JS-1" on the request
      And the inline bundle is deployed to "test"
      When I send GET /js
      Then the response status is 200
      And the gateway called the URL "http://mocktarget.apigee.net/user?user=Will"

    # Apigee: reference/javascript-object-model#context-object-properties
    # context.flow is PROXY_REQ_FLOW, TARGET_REQ_FLOW, TARGET_RESP_FLOW or
    # PROXY_RESP_FLOW. The two examples: a header "only on the targetRequest
    # Flow", the content "only on the proxyResponse Flow".
    Scenario: context.flow names each of the four flows, and the page's two examples act only in theirs
      Given the resource file "jsc/flow.js":
        """
        var seen = context.getVariable("flows.seen");
        context.setVariable("flows.seen", (seen ? seen + "," : "") + context.flow);
        if (context.flow=="TARGET_REQ_FLOW") {
             context.targetRequest.headers['TARGET-HEADER-X']='foo';
        }
        if (context.flow=="PROXY_RESP_FLOW") {
             context.proxyResponse.headers['X-Flows'] = context.getVariable("flows.seen");
             context.proxyResponse.content='bar';
        }
        """
      And this policy XML:
        """
        <Javascript name="JS-Flow" timeLimit="200">
          <ResourceURL>jsc://flow.js</ResourceURL>
        </Javascript>
        """
      And this proxy endpoint XML:
        """
        <ProxyEndpoint name="default">
          <PreFlow name="PreFlow">
            <Request><Step><Name>JS-Flow</Name></Step></Request>
            <Response><Step><Name>JS-Flow</Name></Step></Response>
          </PreFlow>
          <HTTPProxyConnection>
            <BasePath>/flows</BasePath>
          </HTTPProxyConnection>
          <RouteRule name="default">
            <TargetEndpoint>default</TargetEndpoint>
          </RouteRule>
        </ProxyEndpoint>
        """
      And this target endpoint XML:
        """
        <TargetEndpoint name="default">
          <PreFlow name="PreFlow">
            <Request><Step><Name>JS-Flow</Name></Step></Request>
            <Response><Step><Name>JS-Flow</Name></Step></Response>
          </PreFlow>
          <HTTPTargetConnection>
            <URL>http://backend.example.com</URL>
          </HTTPTargetConnection>
        </TargetEndpoint>
        """
      And the inline bundle is deployed to "test"
      When I send GET /flows
      Then the response status is 200
      And the response header "X-Flows" is "PROXY_REQ_FLOW,TARGET_REQ_FLOW,TARGET_RESP_FLOW,PROXY_RESP_FLOW"
      And the response body is "bar"
      And the backend received a request with header "TARGET-HEADER-X" equal to "foo"

    # Apigee: reference/javascript-object-model#context-object-properties
    # context.session: "A map of name/value pairs that can be used to pass
    # objects between two policies executing within the same message
    # context." Examples: context.session['key'] = 123 and reading it back.
    Scenario: A value put in context.session by one policy is read by a later policy of the same request
      Given this policy XML:
        """
        <Javascript name="JS-Set" timeLimit="200">
          <Source>
        context.session['key']  = 123;
        context.session['hello'] = { who: "world", tags: ["a", "b"] };
          </Source>
        </Javascript>
        """
      And this policy XML:
        """
        <Javascript name="JS-Get" timeLimit="200">
          <Source>
        var value = context.session['key']; // 123
        var hello = context.session['hello'];
        context.setVariable("out", (value + 1) + " " + hello.who + " " + hello.tags.length);
          </Source>
        </Javascript>
        """
      And a proxy "js" with base path "/js" that runs "JS-Set, JS-Get, AM-Out" on the request
      And the inline bundle is deployed to "test"
      When I send GET /js 2 times
      Then the backend received a request with header "X-Out" equal to "124 world 2"

    # Apigee: reference/javascript-object-model#context-object-properties
    # The session belongs to one message context (one request).
    Scenario: context.session starts empty for each request
      Given this policy XML:
        """
        <Javascript name="JS-Count" timeLimit="200">
          <Source>
        context.session.count = (context.session.count || 0) + 1;
        leaked = (typeof leaked === "undefined" ? 0 : leaked) + 1;
        context.setVariable("out", context.session.count + "/" + leaked);
          </Source>
        </Javascript>
        """
      And a proxy "js" with base path "/js" that runs "JS-Count, JS-Count, AM-Out" on the request
      And the inline bundle is deployed to "test"
      When I send GET /js 3 times
      Then the response statuses were "200, 200, 200"
      And the backend received a request with header "X-Out" equal to "2/1"

  Rule: properties and print

    # Apigee: reference/javascript-object-model#the-properties-object
    Scenario: The JS-1 example reads its two properties
      Given the resource file "jsc/my-code.js":
        """
          print(properties.firstname);  // prints Jenny
          print(properties.number);  // 8675309
          context.setVariable("out", properties.firstname + " " + properties.number);
        """
      And this policy XML:
        """
        <Javascript name='JS-1' >
          <Properties>
            <Property name="number">8675309</Property>
            <Property name="firstname">Jenny</Property>
          </Properties>
          <ResourceURL>jsc://my-code.js</ResourceURL>
        </Javascript>
        """
      And a proxy "js" with base path "/js" that runs "JS-1, AM-Out" on the request
      And the inline bundle is deployed to "test"
      When I send GET /js
      Then the backend received a request with header "X-Out" equal to "Jenny 8675309"

    # Apigee: reference/javascript-object-model#the-properties-object
    Scenario: The JS-2 example writes to the variable a property names, pretty-printed when a property says so
      Given the resource file "jsc/emit-results.js":
        """
        var result = { prop1: "something", prop2 : "something else" } ;
        if (properties.prettyPrint == "true") {
          context.setVariable(properties.output, JSON.stringify(result, null, 2));
        }
        else {
          context.setVariable(properties.output, JSON.stringify(result));
        }
        """
      And this policy XML:
        """
        <Javascript name='JS-2' >
          <Properties>
            <Property name="output">my_output_variable</Property>
            <Property name="prettyPrint">true</Property>
          </Properties>
          <ResourceURL>jsc://emit-results.js</ResourceURL>
        </Javascript>
        """
      And this policy XML:
        """
        <AssignMessage name="AM-Body">
          <Set>
            <Payload contentType="application/json">{my_output_variable}</Payload>
          </Set>
        </AssignMessage>
        """
      And a proxy "js" with base path "/js" that runs "JS-2, AM-Body" on the request
      And the inline bundle is deployed to "test"
      When I send POST /js
      Then the backend received a request with the body:
        """
        {
          "prop1": "something",
          "prop2": "something else"
        }
        """

    # Apigee: reference/javascript-object-model#the-properties-object
    # "Allows read access to the configuration properties on the policy".
    @assumed
    # Assumed: "read access" means a script's change to properties does not
    # reach later requests; the page does not say what an assignment does.
    Scenario: A change a script makes to properties does not reach the next request
      Given this policy XML:
        """
        <Javascript name='JS-1' >
          <Properties>
            <Property name="firstname">Jenny</Property>
          </Properties>
          <Source>
        context.setVariable("out", properties.firstname);
        properties.firstname = "changed";
          </Source>
        </Javascript>
        """
      And a proxy "js" with base path "/js" that runs "JS-1, AM-Out" on the request
      And the inline bundle is deployed to "test"
      When I send GET /js 2 times
      Then the backend received a request with header "X-Out" equal to "Jenny"

    # Apigee: reference/javascript-object-model#debug-with-javascript-print-statements
    # The page's debug example; its output goes to the Debug tool.
    @assumed
    # Assumed: there is no Debug tool here. print() output is kept, a line
    # per call with the arguments joined by a space, in the flow variable
    # javascript.<policy>.print.
    Scenario: The debug example prints as it goes and still sets its variable
      Given the resource file "jsc/debug.js":
        """
        if (context.flow=="PROXY_REQ_FLOW") {
             print("In proxy request flow");
             var username = context.getVariable("request.queryparam.user");
             print("Got query param: " + username);
             context.setVariable("USER.name", username);
             print("Set query param: " + context.getVariable("USER.name"));
        }

        if (context.flow=="TARGET_REQ_FLOW") {
             print("In target request flow");
             var username = context.getVariable("USER.name");
             var url = "http://mocktarget.apigee.net/user?"
             context.setVariable("target.url", url + "user=" + username);
             print("Callout to URL: ", context.getVariable("target.url"));
        }
        """
      And this policy XML:
        """
        <Javascript name="JS-Debug" timeLimit="200">
          <ResourceURL>jsc://debug.js</ResourceURL>
        </Javascript>
        """
      And this policy XML:
        """
        <AssignMessage name="AM-Printed">
          <Set>
            <Headers>
              <Header name="X-User">{USER.name}</Header>
            </Headers>
            <Payload contentType="text/plain">{javascript.JS-Debug.print}</Payload>
          </Set>
        </AssignMessage>
        """
      And a proxy "js" with base path "/js" that runs "JS-Debug, AM-Printed" on the request
      And the inline bundle is deployed to "test"
      When I send POST /js?user=Will
      Then the backend received a request with header "X-User" equal to "Will"
      And the backend received a request with the body:
        """
        In proxy request flow
        Got query param: Will
        Set query param: Will
        """

  Rule: request

    # Apigee: reference/javascript-object-model#context-request-child-object-properties
    # The headers and method examples for "POST /v1/blogs".
    Scenario: The request's headers and method are read as the page's examples read them
      Given this policy XML:
        """
        <Javascript name="JS-1" timeLimit="200">
          <Source>
        var parts = [
          context.proxyRequest.headers['Content-Type'],
          context.proxyRequest.headers['Authorization'],
          context.proxyRequest.method,
          request.headers['content-type'] == 'application/json',
          String(request.headers['X-Not-Sent'])
        ];
        context.setVariable("out", parts.join("|"));
          </Source>
        </Javascript>
        """
      And a proxy "blogs" with base path "/v1/blogs" that runs "JS-1, AM-Out" on the request
      And the inline bundle is deployed to "test"
      When I send POST /v1/blogs with headers:
        | Content-Type  | application/json                    |
        | Authorization | Bearer ylSkZIjbdWybfs4fUQe9BqP0LH5Z |
      Then the backend received a request with header "X-Out" equal to "application/json|Bearer ylSkZIjbdWybfs4fUQe9BqP0LH5Z|POST|true|undefined"

    # Apigee: reference/javascript-object-model#context-request-child-object-properties
    # queryParams: "?city=PaloAlto&city=NewYork" and its four accesses.
    Scenario: A query parameter with two values is read as the page's example reads it
      Given this policy XML:
        """
        <Javascript name="JS-1" timeLimit="200">
          <Source>
        var parts = [
          context.proxyRequest.queryParams['city'] == 'PaloAlto',
          context.proxyRequest.queryParams['city'][0],
          context.proxyRequest.queryParams['city'][1],
          context.proxyRequest.queryParams['city'].length()
        ];
        context.setVariable("out", parts.join("|"));
          </Source>
        </Javascript>
        """
      And a proxy "js" with base path "/js" that runs "JS-1, AM-Out" on the request
      And the inline bundle is deployed to "test"
      When I send GET /js?city=PaloAlto&city=NewYork
      Then the backend received a request with header "X-Out" equal to "true|PaloAlto|NewYork|2"

    # Apigee: reference/javascript-object-model#context-request-child-object-properties
    # body.asJSON for {"a": 1, "b": "2"} and body.asForm for
    # "vehicle=Car&vehicle=Truck".
    Scenario: The request body is read as JSON and as a form
      Given this policy XML:
        """
        <Javascript name="JS-1" timeLimit="200">
          <Source>
        var out;
        if (request.headers['Content-Type'] == 'application/json') {
          var a = context.proxyRequest.body.asJSON.a; // == 1
          var b = context.proxyRequest.body.asJSON.b; // == 2
          out = (a + 1) + "|" + b + "|" + (typeof b);
        } else {
          v0 = context.proxyRequest.body.asForm['vehicle'][0];
          v1 = context.proxyRequest.body.asForm['vehicle'][1];
          out = v0 + "|" + v1;
        }
        context.setVariable("out", out);
          </Source>
        </Javascript>
        """
      And a proxy "js" with base path "/js" that runs "JS-1, AM-Out" on the request
      And the inline bundle is deployed to "test"
      And the request header "Content-Type" is "application/json"
      When I send POST /js with body:
        """
        {
        "a": 1 ,
        "b" : "2"
        }
        """
      Then the backend received a request with header "X-Out" equal to "2|2|string"
      Given the request header "Content-Type" is "application/x-www-form-urlencoded"
      When I send POST /js with body:
        """
        vehicle=Car&vehicle=Truck
        """
      Then the backend received a request with header "X-Out" equal to "Car|Truck"

    # Apigee: reference/javascript-object-model#context-request-child-object-properties
    # url: "combines scheme, host, port, path and query parameters";
    # "When getting url, a URL is returned in the following format:
    # protocol://host:port/path?queryParams".
    Scenario: The request url is read whole, and headers, query parameters, method and body can be changed
      Given this policy XML:
        """
        <Javascript name="JS-1" timeLimit="200">
          <Source>
        context.setVariable("out", request.url);
        request.headers['X-Added'] = 'by script';
        delete request.headers['X-Remove-Me'];
        request.queryParams['page'] = '2';
        request.method = 'PUT';
        request.body = 'changed body';
          </Source>
        </Javascript>
        """
      And a proxy "js" with base path "/js" that runs "JS-1, AM-Out" on the request
      And the inline bundle is deployed to "test"
      And the request header "X-Remove-Me" is "please"
      When I send POST /js/items?q1=1 with body:
        """
        original body
        """
      Then the backend received a request with a header "X-Out" matching:
        """
        ^http://127\.0\.0\.1:\d+/js/items\?q1=1$
        """
      And the backend received a request with header "X-Added" equal to "by script"
      And the backend received a request without the header "X-Remove-Me"
      And the backend received a request with query parameter "page" equal to "2"
      And the backend received a PUT request
      And the backend received a request with the body:
        """
        changed body
        """

    # Apigee: reference/javascript-object-model#context-request-child-object-properties
    # "context.targetRequest.url = 'http://www.example.com/path?q1=1'".
    Scenario: Setting the target request's url sends the call to that URL
      Given this policy XML:
        """
        <Javascript name="JS-Url" timeLimit="200">
          <Source>context.targetRequest.url = 'http://www.example.com/path?q1=1';</Source>
        </Javascript>
        """
      And this proxy endpoint XML:
        """
        <ProxyEndpoint name="default">
          <HTTPProxyConnection>
            <BasePath>/js</BasePath>
          </HTTPProxyConnection>
          <RouteRule name="default">
            <TargetEndpoint>default</TargetEndpoint>
          </RouteRule>
        </ProxyEndpoint>
        """
      And this target endpoint XML:
        """
        <TargetEndpoint name="default">
          <PreFlow name="PreFlow">
            <Request><Step><Name>JS-Url</Name></Step></Request>
          </PreFlow>
          <HTTPTargetConnection>
            <URL>http://backend.example.com</URL>
          </HTTPTargetConnection>
        </TargetEndpoint>
        """
      And the inline bundle is deployed to "test"
      When I send GET /js
      Then the response status is 200
      And the gateway called the URL "http://www.example.com/path?q1=1"

  Rule: response

    # Apigee: reference/javascript-object-model#context-response-object-properties
    # headers ("var cookie = context.targetResponse.headers['Set-Cookie']"),
    # status.code and status.message ("200", "OK"), and content.
    Scenario: The response's headers, status and content are read as the page's examples read them
      Given this policy XML:
        """
        <Javascript name="JS-1" timeLimit="200">
          <Source>
        var cookie = context.targetResponse.headers['Set-Cookie'];
        var status = context.targetResponse.status.code; // 200
        var msg = context.targetResponse.status.message; // "OK"
        var total = response.content.asJSON.items.length;
        response.headers['X-Seen'] = [cookie, status, msg, total, response.status == 200].join("|");
        response.content = '{"replaced":true}';
        response.status.code = 202;
          </Source>
        </Javascript>
        """
      And a proxy "js" with base path "/js" that runs "" on the request and "JS-1" on the response
      And the inline bundle is deployed to "test"
      And the backend responds with the header "Set-Cookie" set to "id=abc"
      And the backend responds with the body:
        """
        {"items":[1,2,3]}
        """
      When I send GET /js
      Then the response status is 202
      And the response header "X-Seen" is "id=abc|200|OK|3|true"
      And the response body is '{"replaced":true}'

  Rule: asXML

    # Apigee: reference/javascript-object-model#using-asxml-notation
    # The page's example: as a string, content keeps the trailing XML
    # comment and content.asXML does not.
    Scenario: content.asXML as a string is the document without its comments
      Given this policy XML:
        """
        <Javascript name="JS-1" timeLimit="200">
          <Source>
        var plain = "" + response.content;
        var cleaned = "" + response.content.asXML;
        response.headers['X-Plain-Has-Comment'] = String(plain.indexOf("mg023.mail") > 0);
        response.headers['X-Cleaned-Has-Comment'] = String(cleaned.indexOf("mg023.mail") > 0);
        response.content = cleaned;
          </Source>
        </Javascript>
        """
      And a proxy "js" with base path "/js" that runs "" on the request and "JS-1" on the response
      And the inline bundle is deployed to "test"
      And the backend responds with the body:
        """
        <?xml version="1.0" encoding="UTF-8"?>
        <yahoo:error xmlns:yahoo="http://yahooapis.com/v1/base.rng" xml:lang="en-US">
           <yahoo:description>Please provide valid credentials. OAuth oauth_problem="unable_to_determine_oauth_type", realm="yahooapis.com"
           </yahoo:description>
        </yahoo:error>
        <!-- mg023.mail.gq1.yahoo.com uncompressed/chunked Sat Dec 14 01:23:35 UTC 2013 -->
        """
      When I send GET /js
      Then the response header "X-Plain-Has-Comment" is "true"
      And the response header "X-Cleaned-Has-Comment" is "false"
      And the response body is:
        """
        <?xml version="1.0" encoding="UTF-8"?>
        <yahoo:error xmlns:yahoo="http://yahooapis.com/v1/base.rng" xml:lang="en-US">
           <yahoo:description>Please provide valid credentials. OAuth oauth_problem="unable_to_determine_oauth_type", realm="yahooapis.com"
           </yahoo:description>
        </yahoo:error>
        """

    # Apigee: reference/javascript-object-model#context-request-child-object-properties
    # "var name = context.targetRequest.body.asXML.name;" for the customer
    # document. The attribute form `.@number` is E4X syntax, which this
    # engine does not parse; `['@number']` reads the attribute instead.
    Scenario: asXML walks an XML body by element name
      Given this policy XML:
        """
        <Javascript name="JS-1" timeLimit="200">
          <Source>
        var name = context.proxyRequest.body.asXML.name;
        var number = context.proxyRequest.body.asXML['@number'];
        var city = request.body.asXML.address.city;
        context.setVariable("out", name + "|" + number + "|" + city);
          </Source>
        </Javascript>
        """
      And a proxy "js" with base path "/js" that runs "JS-1, AM-Out" on the request
      And the inline bundle is deployed to "test"
      And the request header "Content-Type" is "application/xml"
      When I send POST /js with body:
        """
        <customer number='1'>
        <name>Fred</name>
        <address><city>Bedrock</city></address>
        </customer>
        """
      Then the backend received a request with header "X-Out" equal to "Fred|1|Bedrock"

  Rule: crypto

    # Apigee: reference/javascript-object-model#crypto-object-reference
    # getSHA1, getSHA256, getSHA512 and getMD5; update(value) may be called
    # more than once; digest() is hex and digest64() base64.
    Scenario: The four hash objects digest what they were updated with, as hex and as base64
      Given the resource file "jsc/hashes.js":
        """
        var _sha1 = crypto.getSHA1();
        _sha1.update("salt_value");
        _sha1.update("some text");
        var _sha256 = crypto.getSHA256();
        _sha256.update("salt_value");
        _sha256.update("some text");
        var _sha512 = crypto.getSHA512();
        _sha512.update("salt_value");
        _sha512.update("some text");
        var _md5 = crypto.getMD5();
        _md5.update("salt_value");
        _md5.update("some text");
        var which = context.getVariable("request.queryparam.as");
        var all = [_sha1, _sha256, _sha512, _md5].map(function (h) {
          return which == "hex" ? h.digest() : h.digest64();
        });
        context.setVariable("out", all.join(" "));
        """
      And this policy XML:
        """
        <Javascript name="JS-Hashes" timeLimit="200">
          <ResourceURL>jsc://hashes.js</ResourceURL>
        </Javascript>
        """
      And a proxy "js" with base path "/js" that runs "JS-Hashes, AM-Out" on the request
      And the inline bundle is deployed to "test"
      When I send GET /js?as=hex
      Then the backend received a request with header "X-Out" equal to "49e23cf02a95bb42647097dba52ba5f52bd29ff5 144ab63c0e5d51a52be07e505bcf6d5360b5a8558f2544ef5e918e6d34f1394e 69e8414163f211e9d2c11f9bb02b2cf0709bc8db95301a854e3e41b719fd6317e5a7a2dbeeb1f2f614961ff94ce2fcbeb863f3d86e27086b7ab0e07086eaed9f b2618018fed53c687e76c3aae27ca183"
      When I send GET /js?as=base64
      Then the backend received a request with header "X-Out" equal to "SeI88CqVu0JkcJfbpSul9SvSn/U= FEq2PA5dUaUr4H5QW89tU2C1qFWPJUTvXpGObTTxOU4= aehBQWPyEenSwR+bsCss8HCbyNuVMBqFTj5Btxn9Yxflp6Lb7rHy9hSWH/lM4vy+uGPz2G4nCGt6sOBwhurtnw== smGAGP7VPGh+dsOq4nyhgw=="

    # Apigee: reference/javascript-object-model#use-gethash-to-get-any-of-the-supported-hash-objects
    Scenario: getHash returns the same hash objects by name
      Given this policy XML:
        """
        <Javascript name="JS-1" timeLimit="200">
          <Source>
        var _hash1 = crypto.getHash('MD5');
        var _hash2 = crypto.getHash('SHA-1');
        var _hash3 = crypto.getHash('SHA-256');
        var _hash4 = crypto.getHash('SHA-512');
        var all = [_hash2, _hash3, _hash4, _hash1].map(function (h) {
          h.update("salt_value");
          h.update("some text");
          return h.digest();
        });
        context.setVariable("out", all.join(" "));
          </Source>
        </Javascript>
        """
      And a proxy "js" with base path "/js" that runs "JS-1, AM-Out" on the request
      And the inline bundle is deployed to "test"
      When I send GET /js
      Then the backend received a request with header "X-Out" equal to "49e23cf02a95bb42647097dba52ba5f52bd29ff5 144ab63c0e5d51a52be07e505bcf6d5360b5a8558f2544ef5e918e6d34f1394e 69e8414163f211e9d2c11f9bb02b2cf0709bc8db95301a854e3e41b719fd6317e5a7a2dbeeb1f2f614961ff94ce2fcbeb863f3d86e27086b7ab0e07086eaed9f b2618018fed53c687e76c3aae27ca183"

    # Apigee: reference/javascript-object-model#crypto-date-time-support
    # crypto.dateFormat(format, [timezone], [time]); timezone "Default: UTC";
    # time "A Unix timestamp value to format. Default: current time". The
    # formats are the page's examples (java.text.SimpleDateFormat, in which
    # YYYY is the week year and DD the day of the year).
    Scenario: crypto.dateFormat formats a time with the page's patterns and time zone
      Given this policy XML:
        """
        <Javascript name="JS-1" timeLimit="200">
          <Source>
        var time = 1688478137376; // 2023-07-04T13:42:17.376Z
        var parts = [
          crypto.dateFormat('YYYY-MM-DD HH:mm:ss.SSS', 'UTC', time),
          crypto.dateFormat('YYYY-MM-DD HH:mm:ss.SSS','PST', time),
          crypto.dateFormat('YYYY-MM-DD HH:mm:ss.SSS','PST', time + 10 * 1000),
          crypto.dateFormat('M', 'UTC', time),
          crypto.dateFormat('EEE, d MMM yyyy HH:mm:ss Z', 'UTC', time),
          crypto.dateFormat("yyyy-MM-dd'T'HH:mm:ss.SSSZ", 'UTC', time)
        ];
        context.setVariable("out", parts.join("|"));
          </Source>
        </Javascript>
        """
      And a proxy "js" with base path "/js" that runs "JS-1, AM-Out" on the request
      And the inline bundle is deployed to "test"
      When I send GET /js
      Then the backend received a request with header "X-Out" equal to "2023-07-185 13:42:17.376|2023-07-185 06:42:17.376|2023-07-185 06:42:27.376|7|Tue, 4 Jul 2023 13:42:17 +0000|2023-07-04T13:42:17.376+0000"

    # Apigee: reference/javascript-object-model#crypto-date-time-support
    # timezone: "The underlying implementation for this parameter is
    # java.util.TimeZone", which takes the tz database's region IDs; the
    # offsets and abbreviations are the tz database's for that instant.
    Scenario: crypto.dateFormat takes a time zone ID of the tz database
      Given this policy XML:
        """
        <Javascript name="JS-1" timeLimit="200">
          <Source>
        var time = 1688478137376; // 2023-07-04T13:42:17.376Z
        var winter = 1673098937376; // 2023-01-07T13:42:17.376Z
        var parts = [
          crypto.dateFormat('HH:mm Z z', 'Europe/London', time),
          crypto.dateFormat('HH:mm Z z', 'Europe/London', winter),
          crypto.dateFormat('HH:mm Z', 'Asia/Kolkata', time),
          crypto.dateFormat('yyyy-MM-dd HH:mm Z', 'Australia/Sydney', time)
        ];
        context.setVariable("out", parts.join("|"));
          </Source>
        </Javascript>
        """
      And a proxy "js" with base path "/js" that runs "JS-1, AM-Out" on the request
      And the inline bundle is deployed to "test"
      When I send GET /js
      Then the backend received a request with header "X-Out" equal to "14:42 +0100 BST|13:42 +0000 GMT|19:12 +0530|2023-07-04 23:42 +1000"

    # Apigee: reference/javascript-object-model#crypto-date-time-support
    # "Get the current time, down to milliseconds", in UTC by default.
    Scenario: crypto.dateFormat without a time formats the current time in UTC
      Given this policy XML:
        """
        <Javascript name="JS-1" timeLimit="200">
          <Source>
        var _now = crypto.dateFormat("yyyy-MM-dd'T'HH:mm:ss.SSSZ");
        var _timeNow = Number(context.getVariable('system.timestamp'));
        var same = crypto.dateFormat("yyyy-MM-dd'T'HH:mm:ss.SSSZ", 'UTC', _timeNow);
        context.setVariable("out", _now + " " + (_now == same));
          </Source>
        </Javascript>
        """
      And a proxy "js" with base path "/js" that runs "JS-1, AM-Out" on the request
      And the inline bundle is deployed to "test"
      When I send GET /js
      Then the backend received a request with a header "X-Out" matching:
        """
        ^\d{4}-\d\d-\d\dT\d\d:\d\d:\d\d\.\d{3}\+0000 true$
        """

    # Apigee: reference/javascript-object-model#sample-with-crypto
    Scenario: The page's crypto sample sets a time header and a base64 SHA-512 token header
      Given the resource file "jsc/token.js":
        """
        try {
            // get values to use with hash functions
            var salt = context.getVariable("salt") || 'SomeHardCodedSalt';
            var host = context.getVariable("request.header.Host");
            var unhashedToken = "";

            var _timeNow = Number(context.getVariable('system.timestamp'));
            var now = crypto.dateFormat('YYYY-MM-DD HH:mm:ss.SSS','PST', _timeNow);
            unhashed_token = "|" + now + "|" + host

            // generate a hash with the unhashedToken:
            var sha512 = crypto.getSHA512();
            sha512.update(salt);
            sha512.update(unhashedToken);

            // convert to base64
            var base64Token = sha512.digest64();

            // set headers
            context.setVariable("request.header.now", now);
            context.setVariable("request.header.token", base64Token);

        } catch(e) {
            throw 'Error in Javascript';
        }
        """
      And this policy XML:
        """
        <Javascript name="JS-Token" timeLimit="200">
          <ResourceURL>jsc://token.js</ResourceURL>
        </Javascript>
        """
      And a proxy "js" with base path "/js" that runs "JS-Token" on the request
      And the inline bundle is deployed to "test"
      When I send GET /js
      Then the response status is 200
      And the backend received a request with header "token" equal to "Ri/gNNEMXSOvlg6m6yd4/M/WUs4ueyxc2szKoVb3A3fof7FrqNtadx8TidQBn6qG3YJF6vBC0Fu2RHrAOILbow=="
      And the backend received a request with a header "now" matching:
        """
        ^\d{4}-\d\d-\d{2,3} \d\d:\d\d:\d\d\.\d{3}$
        """

    @gateway-only
    Scenario: crypto.wsSecRsaSign and crypto.wsSecRsaValidate are not supported and say so
      Given this policy XML:
        """
        <Javascript name="JS-Sign" timeLimit="200">
          <Source>
        var reqPayload = context.getVariable("request.content");
        var signed = crypto.wsSecRsaSign(reqPayload,{
           private_key: '{private.key.pem}',
           certificate: '{public.cert.pem}',
           signing_method: 'rsa-sha256',
           digest_method: 'sha256',
           key_identifier_type: 'X509_CERT_DIRECT',
           expiry: '120s'
        });
          </Source>
        </Javascript>
        """
      And a proxy "js" with base path "/js" that runs "JS-Sign" on the request
      And the inline bundle is deployed to "test"
      When I send GET /js
      Then the response status is 500
      And the response body contains "crypto.wsSecRsaSign is not supported by this gateway"
