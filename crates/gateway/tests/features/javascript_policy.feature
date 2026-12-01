Feature: The JavaScript policy runs a script in the proxy flow
  Every expected value is taken from the JavaScript policy reference. A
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

  Rule: The documented samples

    # Apigee: reference/policies/javascript-policy#rewrite-the-target-url
    Scenario: The target-rewrite sample moves a form parameter into the backend URL
      Given the resource file "jsc/js-example.js":
        """
        if (context.flow=="PROXY_REQ_FLOW") {
             var username = context.getVariable("request.formparam.user");
             context.setVariable("info.username", username);
        }

        if (context.flow=="TARGET_REQ_FLOW") {
             context.setVariable("request.verb", "GET");
             var name = context.getVariable("info.username");
             var url = "http://mocktarget.apigee.net/"
             context.setVariable("target.url", url + "?user=" + name);
        }
        """
      And this policy XML:
        """
        <?xml version="1.0" encoding="UTF-8" standalone="yes"?>
        <Javascript async="false" continueOnError="false" enabled="true" timeLimit="200" name="target-rewrite">
            <DisplayName>target-rewrite</DisplayName>
            <Properties/>
            <ResourceURL>jsc://js-example.js</ResourceURL>
        </Javascript>
        """
      And this proxy endpoint XML:
        """
        <ProxyEndpoint name="default">
          <PreFlow name="PreFlow">
            <Request>
              <Step>
                <Name>target-rewrite</Name>
              </Step>
            </Request>
          </PreFlow>
          <HTTPProxyConnection>
            <BasePath>/js-example</BasePath>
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
            <Request>
              <Step>
                <Name>target-rewrite</Name>
              </Step>
            </Request>
          </PreFlow>
          <HTTPTargetConnection>
            <URL>http://www.example.com</URL>
          </HTTPTargetConnection>
        </TargetEndpoint>
        """
      And the inline bundle is deployed to "test"
      And the request header "Content-Type" is "application/x-www-form-urlencoded"
      When I send POST /js-example with body:
        """
        user=Will
        """
      Then the response status is 200
      And the gateway called the URL "http://mocktarget.apigee.net/?user=Will"
      And the backend received a GET request

    # Apigee: reference/policies/javascript-policy#retrieve-property-value-from-javascript
    Scenario: The property sample reads a variable whose name is a policy property
      Given the resource file "jsc/JavascriptURLRewrite.js":
        """
        var responseCode = properties.source; // Returns "response.status.code"
        var value = context.getVariable(responseCode); // Get the value of response.status.code
        context.setVariable("response.header.x-target-response-code", value);
        """
      And this policy XML:
        """
        <Javascript async="false" continueOnError="false" enabled="true" timeLimit="200" name="JavascriptURLRewrite">
            <DisplayName>JavascriptURLRewrite</DisplayName>
            <Properties>
                <Property name="source">response.status.code</Property>
            </Properties>
            <ResourceURL>jsc://JavascriptURLRewrite.js</ResourceURL>
        </Javascript>
        """
      And a proxy "props" with base path "/props" that runs "" on the request and "JavascriptURLRewrite" on the response
      And the inline bundle is deployed to "test"
      And the backend responds with status 201
      When I send GET /props
      Then the response status is 201
      And the response header "x-target-response-code" is "201"

    # Apigee: reference/policies/javascript-policy#source-element
    # The page's JS-ParseJsonHeaderFullString example, code inline in <Source>.
    Scenario: The Source sample parses a JSON header and writes it back indented
      Given this policy XML:
        """
        <Javascript name='JS-ParseJsonHeaderFullString' timeLimit='200' >
          <Properties>
            <Property name='inboundHeaderName'>specialheader</Property>
            <Property name='outboundVariableName'>json_stringified</Property>
          </Properties>
          <Source>
        var varname = 'request.header.' + properties.inboundHeaderName + '.values.string';
        var h = context.getVariable(varname);
        if (h) {
          h = JSON.parse(h);
          h.augmented = (new Date()).valueOf();
          var v = JSON.stringify(h, null, 2) + '\n';
          // further indent
          var r = new RegExp('^(\S*)','mg');
          v= v.replace(r,'    $1');
          context.setVariable(properties.outboundVariableName, v);
        }
          </Source>
        </Javascript>
        """
      And this policy XML:
        """
        <AssignMessage name="AM-Body">
          <Set>
            <Payload contentType="text/plain">{json_stringified}</Payload>
          </Set>
        </AssignMessage>
        """
      And a proxy "source" with base path "/source" that runs "JS-ParseJsonHeaderFullString, AM-Body" on the request
      And the inline bundle is deployed to "test"
      And the request header "specialheader" is '{"id":7}'
      When I send POST /source
      Then the response status is 200
      And the backend received a request with a body matching:
        """
        ^    \{\n      "id": 7,\n      "augmented": \d+\n    \}\n
        """

  Rule: Elements and attributes

    # Apigee: reference/policies/javascript-policy#resourceurl-element
    # "If both <ResourceURL> and <Source> are present, the policy ignores
    # <ResourceURL>."
    Scenario: Source wins when both Source and ResourceURL are present
      Given the resource file "jsc/from-file.js":
        """
        context.setVariable("out", "from the file");
        """
      And this policy XML:
        """
        <Javascript name="JS-Both" timeLimit="200">
          <ResourceURL>jsc://from-file.js</ResourceURL>
          <Source>context.setVariable("out", "from the source element");</Source>
        </Javascript>
        """
      And a proxy "js" with base path "/js" that runs "JS-Both, AM-Out" on the request
      And the inline bundle is deployed to "test"
      When I send GET /js
      Then the backend received a request with header "X-Out" equal to "from the source element"

    # Apigee: reference/policies/javascript-policy#includeurl-element
    # "The policy evaluates the scripts in the order in which they are
    # listed", as dependencies of the main file.
    Scenario: IncludeURL files are evaluated in order before the main script, which can use what they define
      Given the resource file "jsc/first.js":
        """
        var order = ["first"];
        function shout(text) { return text.toUpperCase(); }
        """
      And the resource file "jsc/second.js":
        """
        order.push("second");
        var greeting = shout("hello");
        """
      And the resource file "jsc/main.js":
        """
        order.push("main");
        context.setVariable("out", greeting + " " + order.join(","));
        """
      And this policy XML:
        """
        <Javascript name="JS-Includes" timeLimit="200">
          <IncludeURL>jsc://first.js</IncludeURL>
          <IncludeURL>jsc://second.js</IncludeURL>
          <ResourceURL>jsc://main.js</ResourceURL>
        </Javascript>
        """
      And a proxy "js" with base path "/js" that runs "JS-Includes, AM-Out" on the request
      And the inline bundle is deployed to "test"
      When I send GET /js
      Then the backend received a request with header "X-Out" equal to "HELLO first,second,main"

    # Apigee: reference/policies/javascript-policy#javascript-attributes
    # timeLimit: "if a 200 ms limit is exceeded, the policy throws this
    # error: Javascript.policy_name failed with error: Javascript runtime
    # exceeded limit of 200ms."
    @assumed
    # Assumed: the page does not name the fault code of the time limit
    # error; it is ScriptExecutionFailed, the code of every other error a
    # running script causes.
    Scenario: A script that runs past timeLimit is stopped and the policy fails
      Given this policy XML:
        """
        <Javascript name="JS-Loop" timeLimit="200">
          <Source>while (true) {}</Source>
        </Javascript>
        """
      And a proxy "js" with base path "/js" that runs "JS-Loop" on the request
      And the inline bundle is deployed to "test"
      When I send GET /js
      Then the response status is 500
      And the fault code is "steps.javascript.ScriptExecutionFailed"
      And the response body contains "Javascript runtime exceeded limit of 200ms"
      And the backend received 0 requests

    # Apigee: reference/policies/javascript-policy#javascript-attributes
    Scenario: timeLimit is counted in milliseconds for each policy
      Given this policy XML:
        """
        <Javascript name="JS-Loop" timeLimit="50">
          <Source>while (true) {}</Source>
        </Javascript>
        """
      And a proxy "js" with base path "/js" that runs "JS-Loop" on the request
      And the inline bundle is deployed to "test"
      When I send GET /js
      Then the response status is 500
      And the response body contains "Javascript runtime exceeded limit of 50ms"

    # Apigee: reference/javascript-object-model#the-properties-object
    @assumed
    # Assumed: the attribute table calls timeLimit required, yet the pages'
    # own samples (JS-1, JS-2) leave it out. Without it the limit is 200 ms,
    # the value every sample with the attribute uses.
    Scenario: A policy without timeLimit deploys and is limited to 200 ms
      Given this policy XML:
        """
        <Javascript name='JS-1' >
          <Source>while (true) {}</Source>
        </Javascript>
        """
      And a proxy "js" with base path "/js" that runs "JS-1" on the request
      And the inline bundle is deployed to "test"
      When I send GET /js
      Then the response status is 500
      And the response body contains "Javascript runtime exceeded limit of 200ms"

  Rule: Runtime errors

    # Apigee: reference/policies/javascript-policy#runtime-errors
    # Apigee: reference/policies/javascript-policy#example-error-response
    # "Execution of SetResponse failed with error: Javascript runtime error:
    # "ReferenceError: "status" is not defined. (setresponse.js:6)""
    Scenario: A ReferenceError raises ScriptExecutionFailed and names the type, the file and the line
      Given the resource file "jsc/setresponse.js":
        """
        var body = context.getVariable("request.content");
        var parts = [];
        parts.push("one");
        parts.push("two");
        parts.push("three");
        context.setVariable("out", String(status));
        """
      And this policy XML:
        """
        <Javascript name="SetResponse" timeLimit="200">
          <ResourceURL>jsc://setresponse.js</ResourceURL>
        </Javascript>
        """
      And a proxy "js" with base path "/js" that runs "SetResponse" on the request
      And the inline bundle is deployed to "test"
      When I send GET /js
      Then the response status is 500
      And the fault code is "steps.javascript.ScriptExecutionFailed"
      And the response body contains "Execution of SetResponse failed with error: Javascript runtime error: "
      And the response body contains "ReferenceError: "
      And the response body contains "(setresponse.js:6)"
      And the backend received 0 requests

    # Apigee: reference/policies/javascript-policy#runtime-errors
    # "Commonly seen types of errors include RangeError, ReferenceError,
    # SyntaxError, TypeError, and URIError."
    Scenario: RangeError, SyntaxError, TypeError and URIError all raise ScriptExecutionFailed with their type
      Given the resource file "jsc/errors.js":
        """
        var kind = context.getVariable("request.queryparam.kind");
        if (kind == "range") { (1.5).toFixed(400); }
        if (kind == "syntax") { JSON.parse("<not json>"); }
        if (kind == "type") { var nothing; nothing.toUpperCase(); }
        if (kind == "uri") { decodeURIComponent("%"); }
        """
      And this policy XML:
        """
        <Javascript name="JS-Errors" timeLimit="200">
          <ResourceURL>jsc://errors.js</ResourceURL>
        </Javascript>
        """
      And a proxy "js" with base path "/js" that runs "JS-Errors" on the request
      And the inline bundle is deployed to "test"
      When I send GET /js?kind=range
      Then the fault code is "steps.javascript.ScriptExecutionFailed"
      And the response body contains "RangeError: "
      And the response body contains "(errors.js:2)"
      When I send GET /js?kind=syntax
      Then the fault code is "steps.javascript.ScriptExecutionFailed"
      And the response body contains "SyntaxError: "
      And the response body contains "(errors.js:3)"
      When I send GET /js?kind=type
      Then the fault code is "steps.javascript.ScriptExecutionFailed"
      And the response body contains "TypeError: "
      And the response body contains "(errors.js:4)"
      When I send GET /js?kind=uri
      Then the fault code is "steps.javascript.ScriptExecutionFailed"
      And the response body contains "URIError: "
      And the response body contains "(errors.js:5)"
      And the response statuses were "500, 500, 500, 500"

    # Apigee: reference/javascript-object-model#crypto-object-reference
    # The page's own samples end a script with `throw "invalid"` and
    # `throw 'Error in Javascript'`.
    @assumed
    # Assumed: the pages show scripts throwing strings but not the fault;
    # it is ScriptExecutionFailed and the fault string carries the value.
    Scenario: A value the script throws raises ScriptExecutionFailed with that value
      Given this policy XML:
        """
        <Javascript name="JS-Throw" timeLimit="200">
          <Source>throw 'Error in Javascript';</Source>
        </Javascript>
        """
      And a proxy "js" with base path "/js" that runs "JS-Throw" on the request
      And the inline bundle is deployed to "test"
      When I send GET /js
      Then the response status is 500
      And the fault code is "steps.javascript.ScriptExecutionFailed"
      And the response body contains "Execution of JS-Throw failed with error: "
      And the response body contains "Error in Javascript"

    # Apigee: reference/policies/javascript-policy#runtime-errors
    # steps.javascript.ScriptExecutionFailedLineNumber, 500: "An error
    # occurred in the JavaScript code. See the fault string for details."
    @assumed
    # Assumed: the page does not say which errors get this code. Here it is
    # an error raised by the object model itself (a function of context,
    # crypto or httpClient refusing its arguments), reported with the line
    # of the call; errors of the script's own code are ScriptExecutionFailed.
    Scenario: An error raised by the object model raises ScriptExecutionFailedLineNumber with the line
      Given the resource file "jsc/hash.js":
        """
        var algorithm = "SHA-3";
        var hash = crypto.getHash(algorithm);
        context.setVariable("out", hash.digest());
        """
      And this policy XML:
        """
        <Javascript name="JS-Hash" timeLimit="200">
          <ResourceURL>jsc://hash.js</ResourceURL>
        </Javascript>
        """
      And a proxy "js" with base path "/js" that runs "JS-Hash" on the request
      And the inline bundle is deployed to "test"
      When I send GET /js
      Then the response status is 500
      And the fault code is "steps.javascript.ScriptExecutionFailedLineNumber"
      And the response body contains "Execution of JS-Hash failed on line 2 with error: "
      And the response body contains "SHA-3"

    # Apigee: reference/policies/javascript-policy#runtime-errors
    # steps.javascript.ScriptSecurityError, 500: "A security error occurred
    # when the JavaScript executed."
    # Apigee: reference/policies/javascript-policy
    # "The security model does not permit system calls from the JavaScript
    # policy."
    @assumed
    # Assumed: the page does not list what counts as a security error. Here
    # it is reaching for the Java runtime the way Rhino scripts can
    # (Packages, java, importPackage, importClass, JavaImporter), which this
    # engine does not have.
    Scenario: Reaching for the Java runtime raises ScriptSecurityError
      Given this policy XML:
        """
        <Javascript name="JS-System" timeLimit="200">
          <Source>var user = java.lang.System.getProperty("user.name");</Source>
        </Javascript>
        """
      And a proxy "js" with base path "/js" that runs "JS-System" on the request
      And the inline bundle is deployed to "test"
      When I send GET /js
      Then the response status is 500
      And the fault code is "steps.javascript.ScriptSecurityError"

    # Apigee: reference/policies/javascript-policy#fault-variables
    # Apigee: reference/policies/javascript-policy#example-fault-rule
    Scenario: The documented fault rule sees fault.name and javascript.<policy>.failed
      Given this policy XML:
        """
        <Javascript name="JavaScript-1" timeLimit="200">
          <Source>undefinedFunction();</Source>
        </Javascript>
        """
      And this policy XML:
        """
        <AssignMessage name="AM-CustomErrorResponse">
          <Set>
            <Payload contentType="text/plain">custom: {fault.name}</Payload>
            <StatusCode>400</StatusCode>
          </Set>
        </AssignMessage>
        """
      And this proxy endpoint XML:
        """
        <ProxyEndpoint name="default">
          <FaultRules>
            <FaultRule name="JavaScript Policy Faults">
                <Step>
                    <Name>AM-CustomErrorResponse</Name>
                    <Condition>(fault.name Matches "ScriptExecutionFailed") </Condition>
                </Step>
                <Condition>(javascript.JavaScript-1.failed = true) </Condition>
            </FaultRule>
          </FaultRules>
          <PreFlow name="PreFlow">
            <Request>
              <Step>
                <Name>JavaScript-1</Name>
              </Step>
            </Request>
          </PreFlow>
          <HTTPProxyConnection>
            <BasePath>/js</BasePath>
          </HTTPProxyConnection>
          <RouteRule name="noroute"/>
        </ProxyEndpoint>
        """
      And the inline bundle is deployed to "test"
      When I send GET /js
      Then the response status is 400
      And the response body is "custom: ScriptExecutionFailed"

    # Apigee: reference/policies/javascript-policy#flow-variables
    # "you can set and get flow variables ... by calling methods on the
    # context object"; changes made before an error stay.
    @assumed
    # Assumed: the page does not say whether what a script did before it
    # failed is kept; it is, as each call acts on the flow at once.
    Scenario: Variables set before the script fails are kept
      Given this policy XML:
        """
        <Javascript name="JavaScript-1" timeLimit="200" continueOnError="true">
          <Source>context.setVariable("out", "set before the error"); undefinedFunction();</Source>
        </Javascript>
        """
      And a proxy "js" with base path "/js" that runs "JavaScript-1, AM-Out" on the request
      And the inline bundle is deployed to "test"
      When I send GET /js
      Then the response status is 200
      And the backend received a request with header "X-Out" equal to "set before the error"

  Rule: Deployment errors

    # Apigee: reference/policies/javascript-policy#deployment-errors
    Scenario: InvalidResourceUrlFormat: a ResourceURL that is not a resource URL is refused
      Given this policy XML:
        """
        <Javascript name="JavaScript-1" timeLimit="200">
          <ResourceURL>my-javascript.js</ResourceURL>
        </Javascript>
        """
      And a proxy "js" with base path "/js" that runs "JavaScript-1" on the request
      When I deploy the inline bundle to "test"
      Then the deployment is refused
      And the deployment error mentions "InvalidResourceUrlFormat"

    # Apigee: reference/policies/javascript-policy#deployment-errors
    Scenario: InvalidResourceUrlReference: a script file that does not exist is refused
      Given this policy XML:
        """
        <Javascript name="JavaScript-1" timeLimit="200">
          <IncludeURL>jsc://missing-library.js</IncludeURL>
          <Source>var a = 1;</Source>
        </Javascript>
        """
      And a proxy "js" with base path "/js" that runs "JavaScript-1" on the request
      When I deploy the inline bundle to "test"
      Then the deployment is refused
      And the deployment error mentions "InvalidResourceUrlReference"

    # Apigee: reference/policies/javascript-policy#deployment-errors
    Scenario: WrongResourceType: a resource that is not a jsc resource is refused
      Given this policy XML:
        """
        <Javascript name="JavaScript-1" timeLimit="200">
          <ResourceURL>py://my-script.py</ResourceURL>
        </Javascript>
        """
      And a proxy "js" with base path "/js" that runs "JavaScript-1" on the request
      When I deploy the inline bundle to "test"
      Then the deployment is refused
      And the deployment error mentions "WrongResourceType"

    # Apigee: reference/policies/javascript-policy#deployment-errors
    Scenario: NoResourceURLOrSource: a policy with neither element is refused
      Given this policy XML:
        """
        <Javascript name="JavaScript-1" timeLimit="200">
          <DisplayName>JavaScript 1</DisplayName>
        </Javascript>
        """
      And a proxy "js" with base path "/js" that runs "JavaScript-1" on the request
      When I deploy the inline bundle to "test"
      Then the deployment is refused
      And the deployment error mentions "NoResourceURLOrSource"

    # Apigee: reference/policies/javascript-policy#deployment-errors
    # "The <IncludeURL> element is declared but the resource URL is not
    # defined within this element."
    Scenario: NoResourceURLOrSource: an empty IncludeURL is refused
      Given this policy XML:
        """
        <Javascript name="JavaScript-1" timeLimit="200">
          <IncludeURL></IncludeURL>
          <Source>var a = 1;</Source>
        </Javascript>
        """
      And a proxy "js" with base path "/js" that runs "JavaScript-1" on the request
      When I deploy the inline bundle to "test"
      Then the deployment is refused
      And the deployment error mentions "NoResourceURLOrSource"

    @gateway-only
    Scenario: A script that does not compile is refused at deployment with its file and line
      Given the resource file "jsc/broken.js":
        """
        var customer = { number: 1 };
        var number = customer.@number;
        """
      And this policy XML:
        """
        <Javascript name="JavaScript-1" timeLimit="200">
          <ResourceURL>jsc://broken.js</ResourceURL>
        </Javascript>
        """
      And a proxy "js" with base path "/js" that runs "JavaScript-1" on the request
      When I deploy the inline bundle to "test"
      Then the deployment is refused
      And the deployment error mentions "broken.js"
      And the deployment error mentions "line 2"

  Rule: What migrate-check says about a JavaScript policy

    @gateway-only
    Scenario: The documented policy is supported; SSLInfo and languageVersion are reported as not read
      Given the resource file "jsc/js-example.js":
        """
        context.setVariable("info.username", "Will");
        """
      And this policy XML:
        """
        <?xml version="1.0" encoding="UTF-8" standalone="yes"?>
        <Javascript async="false" continueOnError="false" enabled="true" timeLimit="200" name="target-rewrite">
            <DisplayName>target-rewrite</DisplayName>
            <Properties/>
            <ResourceURL>jsc://js-example.js</ResourceURL>
        </Javascript>
        """
      And this policy XML:
        """
        <Javascript languageVersion="VERSION_1_3" name="JS-Tls" timeLimit="200">
            <SSLInfo>
                <Enabled>true</Enabled>
                <ClientAuthEnabled>true</ClientAuthEnabled>
                <KeyStore>ref://keystoreRef</KeyStore>
                <KeyAlias>keyAlias</KeyAlias>
                <TrustStore>ref://truststoreRef</TrustStore>
            </SSLInfo>
            <ResourceURL>jsc://js-example.js</ResourceURL>
        </Javascript>
        """
      And a proxy "js" with base path "/js" that runs "target-rewrite, JS-Tls" on the request
      When I run migrate-check on the inline bundle
      Then the migration report lists "target-rewrite" as "supported"
      And the migration report lists "JS-Tls" as "partially supported"
      And the migration report mentions "Javascript/SSLInfo"
      And the migration report mentions "Javascript@languageVersion"
