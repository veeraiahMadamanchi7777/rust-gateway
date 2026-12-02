Feature: RegularExpressionProtection screens a message against regular expressions
  The policy takes values out of a message (the URI path, a query parameter,
  a header, a form parameter, a variable, an XML or a JSON payload) and
  compares each with the configured regular expressions. When one matches,
  the policy raises the ThreatDetected fault and the call never reaches the
  backend.

  The reference page lists each fault's name and message, but neither the
  error code prefix nor the HTTP status, and it shows no example error
  response; the scenarios that pin `steps.regexprotection` and 400 / 500 are
  therefore tagged @assumed.

  Rule: Each part of the request named in the policy is screened

  # Apigee: reference/policies/regular-expression-protection#uripathelement
  Scenario: A URI path that matches a pattern is refused
    Given this policy XML:
      """
      <RegularExpressionProtection name="REP">
        <URIPath>
          <Pattern>/admin\b</Pattern>
        </URIPath>
      </RegularExpressionProtection>
      """
    And a proxy "rep" with base path "/rep" that runs "REP" on the request
    And the inline bundle is deployed to "test"
    When I send GET /rep/orders/7
    Then the response status is 200
    When I send GET /rep/admin/users
    Then the fault name is "ThreatDetected"
    And the backend received 1 request

  # Apigee: reference/policies/regular-expression-protection#queryparamelement
  # Apigee: reference/policies/regular-expression-protection#queryparamelement-attributes
  Scenario: A query parameter that matches a pattern is refused
    Given this policy XML:
      """
      <RegularExpressionProtection name="REP">
        <QueryParam name="query">
          <Pattern>[\s]*((delete)|(exec)|(drop\s*table)|(insert)|(shutdown)|(update)|(\bor\b))</Pattern>
        </QueryParam>
      </RegularExpressionProtection>
      """
    And a proxy "rep" with base path "/rep" that runs "REP" on the request
    And the inline bundle is deployed to "test"
    When I send GET /rep?query=sunny%20days&other=delete
    Then the response status is 200
    When I send GET /rep?query=1;%20drop%20table%20users
    Then the fault name is "ThreatDetected"
    And the backend received 1 request

  # Apigee: reference/policies/regular-expression-protection#headerelement
  # Apigee: reference/policies/regular-expression-protection#headerelement-attributes
  Scenario: A request header that matches a pattern is refused
    Given this policy XML:
      """
      <RegularExpressionProtection name="REP">
        <Header name="X-Comment">
          <Pattern>&lt;\s*script\b[^&gt;]*&gt;</Pattern>
        </Header>
      </RegularExpressionProtection>
      """
    And a proxy "rep" with base path "/rep" that runs "REP" on the request
    And the inline bundle is deployed to "test"
    When I send GET /rep with headers:
      | X-Comment | nice weather |
    Then the response status is 200
    When I send GET /rep with headers:
      | X-Comment | <script src=x> |
    Then the fault name is "ThreatDetected"
    And the backend received 1 request

  # Apigee: reference/policies/regular-expression-protection#headerelement
  # Apigee: reference/policies/regular-expression-protection#sourceelement
  Scenario: A response header is screened when the policy runs on the response
    Given this policy XML:
      """
      <RegularExpressionProtection name="REP">
        <Header name="X-Powered-By">
          <Pattern>(?i)php</Pattern>
        </Header>
      </RegularExpressionProtection>
      """
    And a proxy "rep" with base path "/rep" that runs "" on the request and "REP" on the response
    And the inline bundle is deployed to "test"
    And the backend responds with the header "X-Powered-By" set to "PHP/5.4"
    When I send GET /rep
    Then the fault name is "ThreatDetected"
    And the backend received 1 request

  # Apigee: reference/policies/regular-expression-protection#form-parameter-checks
  # Apigee: reference/policies/regular-expression-protection#formparamelement
  # Apigee: reference/policies/regular-expression-protection#formparamelement-attributes
  Scenario: The documented form parameter policy refuses special characters
    Given this policy XML:
      """
      <RegularExpressionProtection name="REP-Formparam">
        <Source>request</Source>
        <IgnoreUnresolvedVariables>false</IgnoreUnresolvedVariables>
        <FormParam name="firstname">
          <Pattern><![CDATA[[-+=$%&]]]></Pattern>
        </FormParam>
        <FormParam name="lastname">
          <Pattern><![CDATA[[-+=$%&]]]></Pattern>
        </FormParam>
      </RegularExpressionProtection>
      """
    And a proxy "rep" with base path "/rep" that runs "REP-Formparam" on the request
    And the inline bundle is deployed to "test"
    And the request header "Content-Type" is "application/x-www-form-urlencoded"
    When I send POST /rep with body:
      """
      firstname=Ada&lastname=Lovelace&note=a%2Bb
      """
    Then the response status is 200
    When I send POST /rep with body:
      """
      firstname=Ada&lastname=Love%24lace
      """
    Then the fault name is "ThreatDetected"
    When I send POST /rep with body:
      """
      firstname=A%26da&lastname=Lovelace
      """
    Then the fault name is "ThreatDetected"
    And the backend received 1 request

  # Apigee: reference/policies/regular-expression-protection#form-parameter-checks
  Scenario: Form parameters are screened only in a form-urlencoded request
    Given this policy XML:
      """
      <RegularExpressionProtection name="REP">
        <FormParam name="firstname">
          <Pattern><![CDATA[[-+=$%&]]]></Pattern>
        </FormParam>
      </RegularExpressionProtection>
      """
    And a proxy "rep" with base path "/rep" that runs "REP" on the request
    And the inline bundle is deployed to "test"
    And the request header "Content-Type" is "text/plain"
    When I send POST /rep with body:
      """
      firstname=A%26da
      """
    Then the response status is 200

  # Apigee: reference/policies/regular-expression-protection#variableelement
  # Apigee: reference/policies/regular-expression-protection#variableelement-attributes
  Scenario: A variable that matches a pattern is refused
    Given this policy XML:
      """
      <RegularExpressionProtection name="REP">
        <Variable name="request.content">
          <Pattern>rm\s+-rf</Pattern>
        </Variable>
      </RegularExpressionProtection>
      """
    And a proxy "rep" with base path "/rep" that runs "REP" on the request
    And the inline bundle is deployed to "test"
    When I send POST /rep with body:
      """
      ls -l
      """
    Then the response status is 200
    When I send POST /rep with body:
      """
      ls; rm -rf /
      """
    Then the fault name is "ThreatDetected"
    And the backend received 1 request

  # Apigee: reference/policies/regular-expression-protection#variableelement
  @assumed
  # Assumed: the NothingToEnforce message does not list Variable among the mandatory elements, but the page documents Variable like the others; a Variable alone is taken as enough
  Scenario: A policy with only a Variable element deploys
    Given this policy XML:
      """
      <RegularExpressionProtection name="REP">
        <Variable name="request.header.x-user">
          <Pattern>[^a-z0-9]</Pattern>
        </Variable>
      </RegularExpressionProtection>
      """
    And a proxy "rep" with base path "/rep" that runs "REP" on the request
    And the inline bundle is deployed to "test"
    When I send GET /rep with headers:
      | X-User | ada99 |
    Then the response status is 200

  # Apigee: reference/policies/regular-expression-protection#uripathelement
  # Apigee: reference/policies/regular-expression-protection#queryparamelement
  Scenario: Any one of several patterns is enough
    Given this policy XML:
      """
      <RegularExpressionProtection name="REP">
        <QueryParam name="q">
          <Pattern>alpha</Pattern>
          <Pattern>beta</Pattern>
        </QueryParam>
        <QueryParam name="r">
          <Pattern>gamma</Pattern>
        </QueryParam>
      </RegularExpressionProtection>
      """
    And a proxy "rep" with base path "/rep" that runs "REP" on the request
    And the inline bundle is deployed to "test"
    When I send GET /rep?q=delta&r=delta
    Then the response status is 200
    When I send GET /rep?q=the-beta-one
    Then the fault name is "ThreatDetected"
    When I send GET /rep?q=ok&r=gamma
    Then the fault name is "ThreatDetected"

  # Apigee: reference/policies/regular-expression-protection#queryparamelement
  # Apigee: reference/policies/regular-expression-protection#headerelement
  # Apigee: reference/policies/regular-expression-protection#formparamelement
  @assumed
  # Assumed: the page does not say what happens when the named parameter or header is absent; there is nothing to compare, so the call passes
  Scenario: A query parameter, header or form parameter that is absent is not screened
    Given this policy XML:
      """
      <RegularExpressionProtection name="REP">
        <QueryParam name="q">
          <Pattern>^$</Pattern>
        </QueryParam>
        <Header name="X-Comment">
          <Pattern>^$</Pattern>
        </Header>
        <FormParam name="note">
          <Pattern>^$</Pattern>
        </FormParam>
      </RegularExpressionProtection>
      """
    And a proxy "rep" with base path "/rep" that runs "REP" on the request
    And the inline bundle is deployed to "test"
    When I send GET /rep
    Then the response status is 200

  Rule: Patterns follow java.util.regex and are XML-encoded in the policy file

  # Apigee: reference/policies/regular-expression-protection#elementreference
  # Apigee: reference/policies/regular-expression-protection#abouttheregularexpressionprotectionpolicy-exampleexclusionpatterns
  Scenario: Matching is case sensitive unless the pattern says otherwise
    Given this policy XML:
      """
      <RegularExpressionProtection name="REP">
        <QueryParam name="q">
          <Pattern>[\s]*((delete)|(exec)|(drop\s*table)|(insert)|(shutdown)|(update)|(\bor\b))</Pattern>
        </QueryParam>
      </RegularExpressionProtection>
      """
    And a proxy "rep" with base path "/rep" that runs "REP" on the request
    And the inline bundle is deployed to "test"
    When I send GET /rep?q=DELETE
    Then the response status is 200
    When I send GET /rep?q=delete
    Then the fault name is "ThreatDetected"

  # Apigee: reference/policies/regular-expression-protection#case-insensitive-matching
  Scenario: The documented (?i) pattern matches DELETE, delete and Delete
    Given this policy XML:
      """
      <RegularExpressionProtection name="REP">
        <QueryParam name="q">
          <Pattern>[\s]*(?i)((delete)|(exec)|(drop\s*table)|(insert)|(shutdown)|(update)|(\bor\b))</Pattern>
        </QueryParam>
      </RegularExpressionProtection>
      """
    And a proxy "rep" with base path "/rep" that runs "REP" on the request
    And the inline bundle is deployed to "test"
    When I send GET /rep?q=DELETE
    Then the fault name is "ThreatDetected"
    When I send GET /rep?q=delete
    Then the fault name is "ThreatDetected"
    When I send GET /rep?q=Delete
    Then the fault name is "ThreatDetected"
    When I send GET /rep?q=remove
    Then the response status is 200

  # Apigee: reference/policies/regular-expression-protection#abouttheregularexpressionprotectionpolicy-exampleexclusionpatterns
  Scenario: The documented exclusion patterns are accepted and detect their attack
    Given this policy XML:
      """
      <RegularExpressionProtection name="REP">
        <QueryParam name="sql">
          <Pattern>[\s]*((delete)|(exec)|(drop\s*table)|(insert)|(shutdown)|(update)|(\bor\b))</Pattern>
        </QueryParam>
        <QueryParam name="ssi">
          <Pattern>&lt;!--#(include|exec|echo|config|printenv)\s+.*</Pattern>
        </QueryParam>
        <QueryParam name="xpath">
          <Pattern>(/(@?[\w_?\w:\*]+(\[[^]]+\])*)?)+</Pattern>
        </QueryParam>
        <QueryParam name="axis">
          <Pattern>/?(ancestor(-or-self)?|descendant(-or-self)?|following(-sibling))</Pattern>
        </QueryParam>
        <QueryParam name="js">
          <Pattern>&lt;\s*script\b[^&gt;]*&gt;[^&lt;]+&lt;\s*/\s*script\s*&gt;</Pattern>
        </QueryParam>
      </RegularExpressionProtection>
      """
    And a proxy "rep" with base path "/rep" that runs "REP" on the request
    And the inline bundle is deployed to "test"
    When I send GET /rep?sql=weather&ssi=include&axis=child&js=script
    Then the response status is 200
    When I send GET /rep?sql=1%20or%201
    Then the fault name is "ThreatDetected"
    When I send GET /rep?ssi=%3C!--%23exec%20cmd=%22ls%22--%3E
    Then the fault name is "ThreatDetected"
    When I send GET /rep?xpath=/users/user[1]/@name
    Then the fault name is "ThreatDetected"
    When I send GET /rep?axis=/descendant-or-self::node()
    Then the fault name is "ThreatDetected"
    When I send GET /rep?js=%3Cscript%3Ealert(1)%3C/script%3E
    Then the fault name is "ThreatDetected"

  # Apigee: reference/policies/regular-expression-protection#javascript-include-attack-protection
  # Apigee: reference/policies/regular-expression-protection#xmlpayloadxpathpatternelement
  # Apigee: reference/policies/regular-expression-protection#jsonpayloadjsonpathpatternelement
  Scenario: A pattern in a CDATA section and the same pattern XML-encoded behave alike
    Given this policy XML:
      """
      <RegularExpressionProtection name="REP">
        <Header name="X-A">
          <Pattern><![CDATA[<\s*script\b[^>]*>]]></Pattern>
        </Header>
        <Header name="X-B">
          <Pattern>&lt;\s*script\b[^&gt;]*&gt;</Pattern>
        </Header>
      </RegularExpressionProtection>
      """
    And a proxy "rep" with base path "/rep" that runs "REP" on the request
    And the inline bundle is deployed to "test"
    When I send GET /rep with headers:
      | X-A | <script> |
    Then the fault name is "ThreatDetected"
    When I send GET /rep with headers:
      | X-B | <script> |
    Then the fault name is "ThreatDetected"
    When I send GET /rep with headers:
      | X-A | &lt;script&gt; |
      | X-B | script         |
    Then the response status is 200

  Rule: A JSON payload is screened through JSONPath expressions

  # Apigee: reference/policies/regular-expression-protection#javascript-include-attack-protection
  # Apigee: reference/policies/regular-expression-protection#jsonpayloadelement
  # Apigee: reference/policies/regular-expression-protection#jsonpayloadelement-attributes
  @assumed
  # Assumed: the page does not say whether the spaces around the pattern inside the CDATA section count; they are dropped, as for every element's text
  Scenario: The documented JavaScript include policy refuses a script element in the JSON
    Given this policy XML:
      """
      <RegularExpressionProtection name="JsonPathRegExProtection">
          <Source>request</Source>
          <JSONPayload escapeSlashCharacter="true">
             <JSONPath>
                <Expression>$</Expression>
                <Pattern><![CDATA[ <\s*script\b[^>]*>[^<]+<\s*\/\s*script\s*> ]]></Pattern>
             </JSONPath>
          </JSONPayload>
       </RegularExpressionProtection>
      """
    And a proxy "rep" with base path "/rep" that runs "JsonPathRegExProtection" on the request
    And the inline bundle is deployed to "test"
    And the request header "Content-Type" is "application/json"
    When I send POST /rep with body:
      """
      {"comment": "a script is a text"}
      """
    Then the response status is 200
    When I send POST /rep with body:
      """
      {"comment": "<script>alert(1)</script>"}
      """
    Then the fault name is "ThreatDetected"
    When I send POST /rep with body:
      """
      {"comment": "<script src='x'>go<\/script >"}
      """
    Then the fault name is "ThreatDetected"
    And the backend received 1 request

  # Apigee: reference/policies/regular-expression-protection#jsonpayloadelement
  @assumed
  # Assumed: the page names JSONPath expressions without listing what they may contain; a filter expression selects only the matching items, as JSONPath (RFC 9535) defines it
  Scenario: A JSONPath filter expression screens only the items it selects
    Given this policy XML:
      """
      <RegularExpressionProtection name="REP-Filter">
        <JSONPayload>
          <JSONPath>
            <Expression>$.items[?(@.kind == 'note')].text</Expression>
            <Pattern>&lt;\s*script</Pattern>
          </JSONPath>
        </JSONPayload>
      </RegularExpressionProtection>
      """
    And a proxy "rep" with base path "/rep" that runs "REP-Filter" on the request
    And the inline bundle is deployed to "test"
    And the request header "Content-Type" is "application/json"
    When I send POST /rep with body:
      """
      {"items": [{"kind": "code", "text": "<script>"}, {"kind": "note", "text": "plain"}]}
      """
    Then the response status is 200
    When I send POST /rep with body:
      """
      {"items": [{"kind": "note", "text": "<script>"}]}
      """
    Then the fault name is "ThreatDetected"

  # Apigee: reference/policies/regular-expression-protection#jsonpayloadelement-attributes
  @assumed
  # Assumed: the page says the attribute escapes the forward slashes of the pattern; an escaped slash matches a slash, so both values detect the same input
  Scenario: escapeSlashCharacter defaults to true and false matches the same input
    Given this policy XML:
      """
      <RegularExpressionProtection name="REP-Default">
        <JSONPayload>
          <JSONPath>
            <Expression>$.url</Expression>
            <Pattern>^file:/</Pattern>
          </JSONPath>
        </JSONPayload>
      </RegularExpressionProtection>
      """
    Given this policy XML:
      """
      <RegularExpressionProtection name="REP-False">
        <JSONPayload escapeSlashCharacter="false">
          <JSONPath>
            <Expression>$.url</Expression>
            <Pattern>^file:/</Pattern>
          </JSONPath>
        </JSONPayload>
      </RegularExpressionProtection>
      """
    And a proxy "rep" with base path "/rep" that runs "REP-Default" on the request and "REP-False" on the response
    And the inline bundle is deployed to "test"
    And the request header "Content-Type" is "application/json"
    When I send POST /rep with body:
      """
      {"url": "file:/etc/passwd"}
      """
    Then the fault name is "ThreatDetected"
    And the backend received 0 requests
    Given the backend responds with the header "Content-Type" set to "application/json"
    And the backend responds with the body:
      """
      {"url": "file:/etc/passwd"}
      """
    When I send GET /rep
    Then the fault name is "ThreatDetected"
    And the backend received 1 request

  # Apigee: reference/policies/regular-expression-protection#jsonpayloadelement
  # Apigee: reference/policies/regular-expression-protection#jsonpayloadjsonpathexpressionelement
  # Apigee: reference/policies/regular-expression-protection#jsonpayloadjsonpathpatternelement
  Scenario: Every value a JSONPath selects is screened
    Given this policy XML:
      """
      <RegularExpressionProtection name="REP">
        <JSONPayload>
          <JSONPath>
            <Expression>$.store.book[*].author</Expression>
            <Pattern>(?i)drop\s+table</Pattern>
            <Pattern>--</Pattern>
          </JSONPath>
        </JSONPayload>
      </RegularExpressionProtection>
      """
    And a proxy "rep" with base path "/rep" that runs "REP" on the request
    And the inline bundle is deployed to "test"
    And the request header "Content-Type" is "application/json"
    When I send POST /rep with body:
      """
      {"store": {"book": [{"author": "Ada", "title": "drop table"}, {"author": "Grace"}]}}
      """
    Then the response status is 200
    When I send POST /rep with body:
      """
      {"store": {"book": [{"author": "Ada"}, {"author": "x'; DROP  TABLE b"}]}}
      """
    Then the fault name is "ThreatDetected"
    When I send POST /rep with body:
      """
      {"store": {"book": [{"author": "Ada"}, {"author": "Grace --"}]}}
      """
    Then the fault name is "ThreatDetected"

  # Apigee: reference/policies/regular-expression-protection#abouttheregularexpressionprotectionpolicy-settingthecontenttypeheaderinarequestwithanxmlorjsonpayload
  Scenario: A JSON payload is screened only when the Content-Type is a JSON type
    Given this policy XML:
      """
      <RegularExpressionProtection name="REP">
        <JSONPayload>
          <JSONPath>
            <Expression>$.name</Expression>
            <Pattern>evil</Pattern>
          </JSONPath>
        </JSONPayload>
      </RegularExpressionProtection>
      """
    And a proxy "rep" with base path "/rep" that runs "REP" on the request
    And the inline bundle is deployed to "test"
    And the request header "Content-Type" is "text/plain"
    When I send POST /rep with body:
      """
      {"name": "evil"}
      """
    Then the response status is 200
    Given the request header "Content-Type" is "application/json; charset=utf-8"
    When I send POST /rep with body:
      """
      {"name": "evil"}
      """
    Then the fault name is "ThreatDetected"

  Rule: An XML payload is screened through XPath expressions

  # Apigee: reference/policies/regular-expression-protection#xmlpayloadelement
  # Apigee: reference/policies/regular-expression-protection#xmlpayloadnamespaceselement
  # Apigee: reference/policies/regular-expression-protection#xmlpayloadnamespacesnamespaceelement
  # Apigee: reference/policies/regular-expression-protection#xmlpayloadnamespacesnamespaceelement-attributes
  # Apigee: reference/policies/regular-expression-protection#xmlpayloadxpathelement
  # Apigee: reference/policies/regular-expression-protection#xmlpayloadxpathexpressionelement
  # Apigee: reference/policies/regular-expression-protection#xmlpayloadxpathpatternelement
  Scenario: The value an XPath with a namespace prefix selects is screened
    Given this policy XML:
      """
      <RegularExpressionProtection name="REP">
        <XMLPayload>
          <Namespaces>
            <Namespace prefix="apigee">http://www.apigee.com</Namespace>
          </Namespaces>
          <XPath>
            <Expression>/apigee:Greeting/apigee:User</Expression>
            <Type>string</Type>
            <Pattern>(?i)drop\s+table</Pattern>
            <Pattern>--</Pattern>
          </XPath>
        </XMLPayload>
      </RegularExpressionProtection>
      """
    And a proxy "rep" with base path "/rep" that runs "REP" on the request
    And the inline bundle is deployed to "test"
    And the request header "Content-Type" is "application/xml"
    When I send POST /rep with body:
      """
      <Greeting xmlns="http://www.apigee.com"><User>Ada</User><Note>drop table</Note></Greeting>
      """
    Then the response status is 200
    When I send POST /rep with body:
      """
      <a:Greeting xmlns:a="http://www.apigee.com"><a:User>x'; DROP TABLE users</a:User></a:Greeting>
      """
    Then the fault name is "ThreatDetected"
    When I send POST /rep with body:
      """
      <Greeting xmlns="http://www.apigee.com"><User>Ada --</User></Greeting>
      """
    Then the fault name is "ThreatDetected"
    When I send POST /rep with body:
      """
      <Greeting xmlns="urn:another"><User>Ada --</User></Greeting>
      """
    Then the response status is 200
    And the backend received 2 requests

  # Apigee: reference/policies/regular-expression-protection#abouttheregularexpressionprotectionpolicy-settingthecontenttypeheaderinarequestwithanxmlorjsonpayload
  Scenario: An XML payload is screened only when the Content-Type is an XML type
    Given this policy XML:
      """
      <RegularExpressionProtection name="REP">
        <XMLPayload>
          <XPath>
            <Expression>/order/note</Expression>
            <Pattern>evil</Pattern>
          </XPath>
        </XMLPayload>
      </RegularExpressionProtection>
      """
    And a proxy "rep" with base path "/rep" that runs "REP" on the request
    And the inline bundle is deployed to "test"
    And the request header "Content-Type" is "application/json"
    When I send POST /rep with body:
      """
      <order><note>evil</note></order>
      """
    Then the response status is 200
    Given the request header "Content-Type" is "text/xml; charset=utf-8"
    When I send POST /rep with body:
      """
      <order><note>evil</note></order>
      """
    Then the fault name is "ThreatDetected"
    Given the request header "Content-Type" is "application/xml"
    When I send POST /rep with body:
      """
      <order><note>evil</note></order>
      """
    Then the fault name is "ThreatDetected"

  # Apigee: reference/policies/regular-expression-protection#abouttheregularexpressionprotectionpolicy-settingthecontenttypeheaderinarequestwithanxmlorjsonpayload
  Scenario: With XMLPayload and JSONPayload only the one for the Content-Type applies
    Given this policy XML:
      """
      <RegularExpressionProtection name="REP">
        <XMLPayload>
          <XPath>
            <Expression>/order/note</Expression>
            <Pattern>in-xml</Pattern>
          </XPath>
        </XMLPayload>
        <JSONPayload>
          <JSONPath>
            <Expression>$.note</Expression>
            <Pattern>in-json</Pattern>
          </JSONPath>
        </JSONPayload>
      </RegularExpressionProtection>
      """
    And a proxy "rep" with base path "/rep" that runs "REP" on the request
    And the inline bundle is deployed to "test"
    And the request header "Content-Type" is "application/json"
    When I send POST /rep with body:
      """
      {"note": "in-xml"}
      """
    Then the response status is 200
    When I send POST /rep with body:
      """
      {"note": "in-json"}
      """
    Then the fault name is "ThreatDetected"
    Given the request header "Content-Type" is "application/xml"
    When I send POST /rep with body:
      """
      <order><note>in-json</note></order>
      """
    Then the response status is 200
    When I send POST /rep with body:
      """
      <order><note>in-xml</note></order>
      """
    Then the fault name is "ThreatDetected"

  # Apigee: reference/policies/regular-expression-protection#xmlpayloadxpathtypeelement
  Scenario: Type nodeset screens every value the XPath selects
    Given this policy XML:
      """
      <RegularExpressionProtection name="REP">
        <XMLPayload>
          <XPath>
            <Expression>//*/@*</Expression>
            <Type>nodeset</Type>
            <Pattern>javascript:</Pattern>
          </XPath>
        </XMLPayload>
      </RegularExpressionProtection>
      """
    And a proxy "rep" with base path "/rep" that runs "REP" on the request
    And the inline bundle is deployed to "test"
    And the request header "Content-Type" is "application/xml"
    When I send POST /rep with body:
      """
      <page id="1"><link href="https://example.com" rel="next"/><link href="/b"/></page>
      """
    Then the response status is 200
    When I send POST /rep with body:
      """
      <page id="1"><link href="https://example.com" rel="next"/><link href="javascript:alert(1)"/></page>
      """
    Then the fault name is "ThreatDetected"

  # Apigee: reference/policies/regular-expression-protection#xmlpayloadxpathtypeelement
  Scenario: Type string screens a single value
    Given this policy XML:
      """
      <RegularExpressionProtection name="REP">
        <XMLPayload>
          <XPath>
            <Expression>//*/@*</Expression>
            <Type>string</Type>
            <Pattern>javascript:</Pattern>
          </XPath>
        </XMLPayload>
      </RegularExpressionProtection>
      """
    And a proxy "rep" with base path "/rep" that runs "REP" on the request
    And the inline bundle is deployed to "test"
    And the request header "Content-Type" is "application/xml"
    When I send POST /rep with body:
      """
      <page><link href="javascript:alert(1)"/></page>
      """
    Then the fault name is "ThreatDetected"

  # Apigee: reference/policies/regular-expression-protection#xmlpayloadxpathtypeelement
  @assumed
  # Assumed: the page says the result is one of the values and that which one is not defined; the first in document order is taken, as XPath's string() does
  Scenario: Type string screens only the first value in document order
    Given this policy XML:
      """
      <RegularExpressionProtection name="REP">
        <XMLPayload>
          <XPath>
            <Expression>//*/@*</Expression>
            <Type>string</Type>
            <Pattern>javascript:</Pattern>
          </XPath>
        </XMLPayload>
      </RegularExpressionProtection>
      """
    And a proxy "rep" with base path "/rep" that runs "REP" on the request
    And the inline bundle is deployed to "test"
    And the request header "Content-Type" is "application/xml"
    When I send POST /rep with body:
      """
      <page id="1"><link href="https://example.com" rel="next"/><link href="javascript:alert(1)"/></page>
      """
    Then the response status is 200
    When I send POST /rep with body:
      """
      <page id="javascript:1"><link href="https://example.com"/></page>
      """
    Then the fault name is "ThreatDetected"

  # Apigee: reference/policies/regular-expression-protection#xmlpayloadxpathtypeelement
  @assumed
  # Assumed: that string is the default is documented; which of several values a string holds is not, the first in document order is taken
  Scenario: Type defaults to string
    Given this policy XML:
      """
      <RegularExpressionProtection name="REP">
        <XMLPayload>
          <XPath>
            <Expression>//item</Expression>
            <Pattern>evil</Pattern>
          </XPath>
        </XMLPayload>
      </RegularExpressionProtection>
      """
    And a proxy "rep" with base path "/rep" that runs "REP" on the request
    And the inline bundle is deployed to "test"
    And the request header "Content-Type" is "application/xml"
    When I send POST /rep with body:
      """
      <list><item>good</item><item>evil</item></list>
      """
    Then the response status is 200
    When I send POST /rep with body:
      """
      <list><item>evil</item><item>good</item></list>
      """
    Then the fault name is "ThreatDetected"

  # Apigee: reference/policies/regular-expression-protection#xmlpayloadxpathtypeelement
  @assumed
  # Assumed: the page lists boolean as a valid type without saying what text the patterns see; the words true and false are used
  Scenario: Type boolean screens true or false
    Given this policy XML:
      """
      <RegularExpressionProtection name="REP">
        <XMLPayload>
          <XPath>
            <Expression>/order/item[@price &gt; 100]</Expression>
            <Type>boolean</Type>
            <Pattern>^true$</Pattern>
          </XPath>
        </XMLPayload>
      </RegularExpressionProtection>
      """
    And a proxy "rep" with base path "/rep" that runs "REP" on the request
    And the inline bundle is deployed to "test"
    And the request header "Content-Type" is "application/xml"
    When I send POST /rep with body:
      """
      <order><item price="20"/></order>
      """
    Then the response status is 200
    When I send POST /rep with body:
      """
      <order><item price="20"/><item price="250"/></order>
      """
    Then the fault name is "ThreatDetected"

  # Apigee: reference/policies/regular-expression-protection#xmlpayloadxpathtypeelement
  @assumed
  # Assumed: the page lists the numeric types without saying what text the patterns see; int and long drop the fraction, float and double are written as XPath writes a number
  Scenario: Types int and long screen the whole number, float and double the number
    Given this policy XML:
      """
      <RegularExpressionProtection name="REP">
        <XMLPayload>
          <XPath>
            <Expression>count(/order/item)</Expression>
            <Type>int</Type>
            <Pattern>^3$</Pattern>
          </XPath>
          <XPath>
            <Expression>/order/@total</Expression>
            <Type>long</Type>
            <Pattern>^99$</Pattern>
          </XPath>
          <XPath>
            <Expression>/order/@weight</Expression>
            <Type>float</Type>
            <Pattern>^7[.]5$</Pattern>
          </XPath>
          <XPath>
            <Expression>sum(/order/item/@price)</Expression>
            <Type>double</Type>
            <Pattern>^0[.]75$</Pattern>
          </XPath>
        </XMLPayload>
      </RegularExpressionProtection>
      """
    And a proxy "rep" with base path "/rep" that runs "REP" on the request
    And the inline bundle is deployed to "test"
    And the request header "Content-Type" is "application/xml"
    When I send POST /rep with body:
      """
      <order total="98.6" weight="7.25"><item price="0.5"/><item price="0.5"/></order>
      """
    Then the response status is 200
    When I send POST /rep with body:
      """
      <order><item/><item/><item/></order>
      """
    Then the fault string is "Regular Expression Threat Detected in XMLPayload: regex: ^3$ input: 3"
    When I send POST /rep with body:
      """
      <order total="99.9"/>
      """
    Then the fault string is "Regular Expression Threat Detected in XMLPayload: regex: ^99$ input: 99"
    When I send POST /rep with body:
      """
      <order weight=" 7.50 "/>
      """
    Then the fault string is "Regular Expression Threat Detected in XMLPayload: regex: ^7[.]5$ input: 7.5"
    When I send POST /rep with body:
      """
      <order><item price="0.5"/><item price="0.25"/></order>
      """
    Then the fault string is "Regular Expression Threat Detected in XMLPayload: regex: ^0[.]75$ input: 0.75"

  Rule: Source names the message, and it defaults to the message of the current flow

  # Apigee: reference/policies/regular-expression-protection#sourceelement
  Scenario: Without Source a policy on the request screens the request
    Given this policy XML:
      """
      <RegularExpressionProtection name="REP">
        <Header name="X-Note">
          <Pattern>evil</Pattern>
        </Header>
      </RegularExpressionProtection>
      """
    And a proxy "rep" with base path "/rep" that runs "REP" on the request
    And the inline bundle is deployed to "test"
    And the backend responds with the header "X-Note" set to "evil"
    When I send GET /rep
    Then the response status is 200
    When I send GET /rep with headers:
      | X-Note | evil |
    Then the fault name is "ThreatDetected"
    And the backend received 1 request

  # Apigee: reference/policies/regular-expression-protection#sourceelement
  Scenario: Without Source a policy on the response screens the response
    Given this policy XML:
      """
      <RegularExpressionProtection name="REP">
        <Header name="X-Note">
          <Pattern>evil</Pattern>
        </Header>
      </RegularExpressionProtection>
      """
    And a proxy "rep" with base path "/rep" that runs "" on the request and "REP" on the response
    And the inline bundle is deployed to "test"
    When I send GET /rep with headers:
      | X-Note | evil |
    Then the response status is 200
    Given the backend responds with the header "X-Note" set to "evil"
    When I send GET /rep
    Then the fault name is "ThreatDetected"

  # Apigee: reference/policies/regular-expression-protection#sourceelement
  Scenario: Source request screens the request even on the response
    Given this policy XML:
      """
      <RegularExpressionProtection name="REP">
        <Source>request</Source>
        <Header name="X-Note">
          <Pattern>evil</Pattern>
        </Header>
      </RegularExpressionProtection>
      """
    And a proxy "rep" with base path "/rep" that runs "" on the request and "REP" on the response
    And the inline bundle is deployed to "test"
    And the backend responds with the header "X-Note" set to "evil"
    When I send GET /rep
    Then the response status is 200
    When I send GET /rep with headers:
      | X-Note | evil |
    Then the fault name is "ThreatDetected"

  # Apigee: reference/policies/regular-expression-protection#sourceelement
  # Apigee: reference/policies/regular-expression-protection#runtime-errors
  Scenario: A Source that is not available raises SourceMessageNotAvailable
    Given this policy XML:
      """
      <RegularExpressionProtection name="REP">
        <Source>response</Source>
        <Header name="X-Note">
          <Pattern>evil</Pattern>
        </Header>
      </RegularExpressionProtection>
      """
    And a proxy "rep" with base path "/rep" that runs "REP" on the request
    And the inline bundle is deployed to "test"
    When I send GET /rep
    Then the fault name is "SourceMessageNotAvailable"
    And the fault string is "response message is not available for RegularExpressionProtection StepDefinition REP"
    And the backend received 0 requests

  # Apigee: reference/policies/regular-expression-protection#sourceelement
  # Apigee: reference/policies/regular-expression-protection#runtime-errors
  Scenario: A Source that is not a message raises NonMessageVariable
    Given this policy XML:
      """
      <AssignMessage name="AM-Text">
        <AssignVariable>
          <Name>note</Name>
          <Value>just text</Value>
        </AssignVariable>
      </AssignMessage>
      """
    Given this policy XML:
      """
      <RegularExpressionProtection name="REP">
        <Source>note</Source>
        <Header name="X-Note">
          <Pattern>evil</Pattern>
        </Header>
      </RegularExpressionProtection>
      """
    And a proxy "rep" with base path "/rep" that runs "AM-Text, REP" on the request
    And the inline bundle is deployed to "test"
    When I send GET /rep
    Then the fault name is "NonMessageVariable"
    And the fault string is "Variable note does not resolve to a Message"
    And the backend received 0 requests

  Rule: IgnoreUnresolvedVariables decides what a variable that cannot be resolved does

  # Apigee: reference/policies/regular-expression-protection#ignoreunresolvedvariableselement
  # Apigee: reference/policies/regular-expression-protection#runtime-errors
  Scenario: By default an unresolved variable raises VariableResolutionFailed
    Given this policy XML:
      """
      <RegularExpressionProtection name="REP">
        <Variable name="no.such.variable">
          <Pattern>evil</Pattern>
        </Variable>
      </RegularExpressionProtection>
      """
    And a proxy "rep" with base path "/rep" that runs "REP" on the request
    And the inline bundle is deployed to "test"
    When I send GET /rep
    Then the fault name is "VariableResolutionFailed"
    And the fault string is "Failed to resolve variable no.such.variable"
    And the backend received 0 requests

  # Apigee: reference/policies/regular-expression-protection#ignoreunresolvedvariableselement
  Scenario: IgnoreUnresolvedVariables false raises VariableResolutionFailed
    Given this policy XML:
      """
      <RegularExpressionProtection name="REP">
        <IgnoreUnresolvedVariables>false</IgnoreUnresolvedVariables>
        <Variable name="no.such.variable">
          <Pattern>evil</Pattern>
        </Variable>
      </RegularExpressionProtection>
      """
    And a proxy "rep" with base path "/rep" that runs "REP" on the request
    And the inline bundle is deployed to "test"
    When I send GET /rep
    Then the fault name is "VariableResolutionFailed"

  # Apigee: reference/policies/regular-expression-protection#ignoreunresolvedvariableselement
  Scenario: IgnoreUnresolvedVariables true treats the variable as an empty string
    Given this policy XML:
      """
      <RegularExpressionProtection name="REP-Lenient">
        <IgnoreUnresolvedVariables>true</IgnoreUnresolvedVariables>
        <Variable name="no.such.variable">
          <Pattern>evil</Pattern>
        </Variable>
      </RegularExpressionProtection>
      """
    Given this policy XML:
      """
      <RegularExpressionProtection name="REP-Empty">
        <IgnoreUnresolvedVariables>true</IgnoreUnresolvedVariables>
        <Variable name="no.such.variable">
          <Pattern>^$</Pattern>
        </Variable>
      </RegularExpressionProtection>
      """
    And a proxy "rep" with base path "/rep" that runs "REP-Lenient" on the request and "REP-Empty" on the response
    And the inline bundle is deployed to "test"
    When I send GET /rep
    Then the fault name is "ThreatDetected"
    And the fault string is "Regular Expression Threat Detected in Variable: regex: ^$ input: "
    And the backend received 1 request

  Rule: Faults carry the documented name, message and variables

  # Apigee: reference/policies/regular-expression-protection#runtime-errors
  @assumed
  # Assumed: the page gives the message as `Regular Expression Threat Detected in {0}: regex: {1} input: {2}`; that {0} is the name of the element that was screened is not stated
  Scenario: The fault string names the place, the pattern and the input
    Given this policy XML:
      """
      <RegularExpressionProtection name="REP">
        <QueryParam name="q">
          <Pattern>(?i)drop +table</Pattern>
        </QueryParam>
      </RegularExpressionProtection>
      """
    And a proxy "rep" with base path "/rep" that runs "REP" on the request
    And the inline bundle is deployed to "test"
    When I send GET /rep?q=1;%20DROP%20TABLE%20users
    Then the fault name is "ThreatDetected"
    And the fault string is "Regular Expression Threat Detected in QueryParam: regex: (?i)drop +table input: 1; DROP TABLE users"

  # Apigee: reference/policies/regular-expression-protection#runtime-errors
  @assumed
  # Assumed: the page's error table has no code prefix, no HTTP status and no example response; steps.regexprotection and 400 are what Apigee is known to return
  Scenario: A detected threat answers 400 with the code steps.regexprotection.ThreatDetected
    Given this policy XML:
      """
      <RegularExpressionProtection name="REP">
        <QueryParam name="q">
          <Pattern>evil</Pattern>
        </QueryParam>
      </RegularExpressionProtection>
      """
    And a proxy "rep" with base path "/rep" that runs "REP" on the request
    And the inline bundle is deployed to "test"
    When I send GET /rep?q=evil
    Then the response status is 400
    And the fault code is "steps.regexprotection.ThreatDetected"
    And the response JSON at "fault.faultstring" is "Regular Expression Threat Detected in QueryParam: regex: evil input: evil"

  # Apigee: reference/policies/regular-expression-protection#runtime-errors
  @assumed
  # Assumed: the page's error table has no code prefix and no HTTP status; steps.regexprotection and 500 are what Apigee is known to return
  Scenario: The other runtime faults answer 500 with the steps.regexprotection prefix
    Given this policy XML:
      """
      <RegularExpressionProtection name="REP-Variable">
        <Variable name="no.such.variable">
          <Pattern>evil</Pattern>
        </Variable>
      </RegularExpressionProtection>
      """
    Given this policy XML:
      """
      <RegularExpressionProtection name="REP-Source">
        <Source>response</Source>
        <URIPath>
          <Pattern>evil</Pattern>
        </URIPath>
      </RegularExpressionProtection>
      """
    Given this policy XML:
      """
      <RegularExpressionProtection name="REP-Text">
        <Source>request.verb</Source>
        <URIPath>
          <Pattern>evil</Pattern>
        </URIPath>
      </RegularExpressionProtection>
      """
    Given this policy XML:
      """
      <RegularExpressionProtection name="REP-Json">
        <JSONPayload>
          <JSONPath>
            <Expression>$.a</Expression>
            <Pattern>evil</Pattern>
          </JSONPath>
        </JSONPayload>
      </RegularExpressionProtection>
      """
    And this proxy endpoint XML:
      """
      <ProxyEndpoint name="default">
        <PreFlow name="PreFlow">
          <Request>
            <Step><Name>REP-Variable</Name><Condition>request.queryparam.run = "variable"</Condition></Step>
            <Step><Name>REP-Source</Name><Condition>request.queryparam.run = "source"</Condition></Step>
            <Step><Name>REP-Text</Name><Condition>request.queryparam.run = "text"</Condition></Step>
            <Step><Name>REP-Json</Name><Condition>request.queryparam.run = "json"</Condition></Step>
          </Request>
        </PreFlow>
        <HTTPProxyConnection><BasePath>/rep</BasePath></HTTPProxyConnection>
        <RouteRule name="default"><TargetEndpoint>default</TargetEndpoint></RouteRule>
      </ProxyEndpoint>
      """
    And this target endpoint XML:
      """
      <TargetEndpoint name="default">
        <HTTPTargetConnection><URL>http://backend.example.com</URL></HTTPTargetConnection>
      </TargetEndpoint>
      """
    And the inline bundle is deployed to "test"
    And the request header "Content-Type" is "application/json"
    When I send GET /rep?run=variable
    Then the response status is 500
    And the fault code is "steps.regexprotection.VariableResolutionFailed"
    When I send GET /rep?run=source
    Then the response status is 500
    And the fault code is "steps.regexprotection.SourceMessageNotAvailable"
    When I send GET /rep?run=text
    Then the response status is 500
    And the fault code is "steps.regexprotection.NonMessageVariable"
    When I send POST /rep?run=json with body:
      """
      {"a": not json
      """
    Then the response status is 500
    And the fault code is "steps.regexprotection.ExecutionFailed"

  # Apigee: reference/policies/regular-expression-protection#runtime-errors
  @assumed
  # Assumed: the page lists ExecutionFailed and its message without its cause; a payload of the declared type that cannot be parsed is taken as one
  Scenario: A JSON payload that cannot be parsed raises ExecutionFailed
    Given this policy XML:
      """
      <RegularExpressionProtection name="REP">
        <JSONPayload>
          <JSONPath>
            <Expression>$.a</Expression>
            <Pattern>evil</Pattern>
          </JSONPath>
        </JSONPayload>
      </RegularExpressionProtection>
      """
    And a proxy "rep" with base path "/rep" that runs "REP" on the request
    And the inline bundle is deployed to "test"
    And the request header "Content-Type" is "application/json"
    When I send POST /rep with body:
      """
      {"a": not json
      """
    Then the fault name is "ExecutionFailed"
    And the response body contains "Failed to execute the RegularExpressionProtection StepDefinition REP. Reason: "
    And the backend received 0 requests

  # Apigee: reference/policies/regular-expression-protection#runtime-errors
  @assumed
  # Assumed: the page lists ExecutionFailed and its message without its cause; a payload of the declared type that cannot be parsed is taken as one
  Scenario: An XML payload that cannot be parsed raises ExecutionFailed
    Given this policy XML:
      """
      <RegularExpressionProtection name="REP">
        <XMLPayload>
          <XPath>
            <Expression>/a</Expression>
            <Pattern>evil</Pattern>
          </XPath>
        </XMLPayload>
      </RegularExpressionProtection>
      """
    And a proxy "rep" with base path "/rep" that runs "REP" on the request
    And the inline bundle is deployed to "test"
    And the request header "Content-Type" is "text/xml"
    When I send POST /rep with body:
      """
      <a><b></a>
      """
    Then the fault name is "ExecutionFailed"
    And the response body contains "Failed to execute the RegularExpressionProtection StepDefinition REP. Reason: "
    And the backend received 0 requests

  # Apigee: reference/policies/regular-expression-protection#fault-variables
  Scenario: A fault rule sees fault.name and the policy's failed variable
    Given this policy XML:
      """
      <RegularExpressionProtection name="Regular-Expressions-Protection-1">
        <QueryParam name="q">
          <Pattern>evil</Pattern>
        </QueryParam>
      </RegularExpressionProtection>
      """
    Given this policy XML:
      """
      <AssignMessage name="AM-Fault">
        <Set>
          <Headers>
            <Header name="X-Fault-Name">{fault.name}</Header>
            <Header name="X-Failed">{regularexpressionprotection.Regular-Expressions-Protection-1.failed}</Header>
          </Headers>
        </Set>
      </AssignMessage>
      """
    And this proxy endpoint XML:
      """
      <ProxyEndpoint name="default">
        <FaultRules>
          <FaultRule name="threat">
            <Step><Name>AM-Fault</Name></Step>
            <Condition>fault.name Matches "ThreatDetected"</Condition>
          </FaultRule>
        </FaultRules>
        <PreFlow name="PreFlow">
          <Request>
            <Step><Name>Regular-Expressions-Protection-1</Name></Step>
          </Request>
        </PreFlow>
        <HTTPProxyConnection><BasePath>/rep</BasePath></HTTPProxyConnection>
        <RouteRule name="default"><TargetEndpoint>default</TargetEndpoint></RouteRule>
      </ProxyEndpoint>
      """
    And this target endpoint XML:
      """
      <TargetEndpoint name="default">
        <HTTPTargetConnection><URL>http://backend.example.com</URL></HTTPTargetConnection>
      </TargetEndpoint>
      """
    And the inline bundle is deployed to "test"
    When I send GET /rep?q=evil
    Then the response header "X-Fault-Name" is "ThreatDetected"
    And the response header "X-Failed" is "true"

  # Apigee: reference/policies/regular-expression-protection#regularexpressionprotectionattributes
  # Apigee: reference/policies/regular-expression-protection#fault-variables
  Scenario: With continueOnError="true" the flow goes on and the failed variable is set
    Given this policy XML:
      """
      <RegularExpressionProtection continueOnError="true" enabled="true" name="REP">
        <QueryParam name="q">
          <Pattern>evil</Pattern>
        </QueryParam>
      </RegularExpressionProtection>
      """
    Given this policy XML:
      """
      <AssignMessage name="AM-Seen">
        <Set>
          <Headers>
            <Header name="X-Failed">{regularexpressionprotection.REP.failed}</Header>
          </Headers>
        </Set>
      </AssignMessage>
      """
    And a proxy "rep" with base path "/rep" that runs "REP" on the request and "AM-Seen" on the response
    And the inline bundle is deployed to "test"
    When I send GET /rep?q=evil
    Then the response status is 200
    And the response header "X-Failed" is "true"
    And the backend received 1 request

  # Apigee: reference/policies/regular-expression-protection#regularexpressionprotectionattributes
  Scenario: With enabled="false" the policy is not enforced
    Given this policy XML:
      """
      <RegularExpressionProtection async="false" continueOnError="false" enabled="false" name="REP">
        <QueryParam name="q">
          <Pattern>evil</Pattern>
        </QueryParam>
      </RegularExpressionProtection>
      """
    And a proxy "rep" with base path "/rep" that runs "REP" on the request
    And the inline bundle is deployed to "test"
    When I send GET /rep?q=evil
    Then the response status is 200

  Rule: A policy with a documented deployment error is refused

  # Apigee: reference/policies/regular-expression-protection#deployment-errors
  Scenario: An XPath that cannot give a nodeset is refused with CannotBeConvertedToNodeset
    Given this policy XML:
      """
      <RegularExpressionProtection name="REP">
        <XMLPayload>
          <XPath>
            <Expression>count(//item)</Expression>
            <Type>nodeset</Type>
            <Pattern>evil</Pattern>
          </XPath>
        </XMLPayload>
      </RegularExpressionProtection>
      """
    And a proxy "rep" with base path "/rep" that runs "REP" on the request
    When I deploy the inline bundle to "test"
    Then the deployment is refused
    And the deployment error mentions "CannotBeConvertedToNodeset"

  # Apigee: reference/policies/regular-expression-protection#deployment-errors
  Scenario: A namespace prefix declared twice is refused with DuplicatePrefix
    Given this policy XML:
      """
      <RegularExpressionProtection name="REP">
        <XMLPayload>
          <Namespaces>
            <Namespace prefix="apigee">http://www.apigee.com</Namespace>
            <Namespace prefix="apigee">http://www.example.com</Namespace>
          </Namespaces>
          <XPath>
            <Expression>/apigee:Greeting</Expression>
            <Pattern>evil</Pattern>
          </XPath>
        </XMLPayload>
      </RegularExpressionProtection>
      """
    And a proxy "rep" with base path "/rep" that runs "REP" on the request
    When I deploy the inline bundle to "test"
    Then the deployment is refused
    And the deployment error mentions "DuplicatePrefix"

  # Apigee: reference/policies/regular-expression-protection#deployment-errors
  Scenario: An empty JSONPath expression is refused with EmptyJSONPathExpression
    Given this policy XML:
      """
      <RegularExpressionProtection name="REP">
        <JSONPayload>
          <JSONPath>
            <Expression></Expression>
            <Pattern>evil</Pattern>
          </JSONPath>
        </JSONPayload>
      </RegularExpressionProtection>
      """
    And a proxy "rep" with base path "/rep" that runs "REP" on the request
    When I deploy the inline bundle to "test"
    Then the deployment is refused
    And the deployment error mentions "EmptyJSONPathExpression"

  # Apigee: reference/policies/regular-expression-protection#deployment-errors
  Scenario: An empty XPath expression is refused with EmptyXPathExpression
    Given this policy XML:
      """
      <RegularExpressionProtection name="REP">
        <XMLPayload>
          <XPath>
            <Expression></Expression>
            <Pattern>evil</Pattern>
          </XPath>
        </XMLPayload>
      </RegularExpressionProtection>
      """
    And a proxy "rep" with base path "/rep" that runs "REP" on the request
    When I deploy the inline bundle to "test"
    Then the deployment is refused
    And the deployment error mentions "EmptyXPathExpression"

  # Apigee: reference/policies/regular-expression-protection#deployment-errors
  Scenario: A pattern that is not a regular expression is refused with InvalidRegularExpression
    Given this policy XML:
      """
      <RegularExpressionProtection name="REP">
        <URIPath>
          <Pattern>(unclosed</Pattern>
        </URIPath>
      </RegularExpressionProtection>
      """
    And a proxy "rep" with base path "/rep" that runs "REP" on the request
    When I deploy the inline bundle to "test"
    Then the deployment is refused
    And the deployment error mentions "InvalidRegularExpression"

  # Apigee: reference/policies/regular-expression-protection#deployment-errors
  Scenario: An invalid pattern under an XPath is refused with InvalidRegularExpression
    Given this policy XML:
      """
      <RegularExpressionProtection name="REP">
        <XMLPayload>
          <XPath>
            <Expression>/a</Expression>
            <Pattern>[a-</Pattern>
          </XPath>
        </XMLPayload>
      </RegularExpressionProtection>
      """
    And a proxy "rep" with base path "/rep" that runs "REP" on the request
    When I deploy the inline bundle to "test"
    Then the deployment is refused
    And the deployment error mentions "InvalidRegularExpression"

  # Apigee: reference/policies/regular-expression-protection#deployment-errors
  Scenario: A JSONPath that does not compile is refused with JSONPathCompilationFailed
    Given this policy XML:
      """
      <RegularExpressionProtection name="REP">
        <JSONPayload>
          <JSONPath>
            <Expression>store.book[</Expression>
            <Pattern>evil</Pattern>
          </JSONPath>
        </JSONPayload>
      </RegularExpressionProtection>
      """
    And a proxy "rep" with base path "/rep" that runs "REP" on the request
    When I deploy the inline bundle to "test"
    Then the deployment is refused
    And the deployment error mentions "JSONPathCompilationFailed"

  # Apigee: reference/policies/regular-expression-protection#deployment-errors
  Scenario: A prefix mapped to an empty URI is refused with NONEmptyPrefixMappedToEmptyURI
    Given this policy XML:
      """
      <RegularExpressionProtection name="REP">
        <XMLPayload>
          <Namespaces>
            <Namespace prefix="apigee"></Namespace>
          </Namespaces>
          <XPath>
            <Expression>/apigee:Greeting</Expression>
            <Pattern>evil</Pattern>
          </XPath>
        </XMLPayload>
      </RegularExpressionProtection>
      """
    And a proxy "rep" with base path "/rep" that runs "REP" on the request
    When I deploy the inline bundle to "test"
    Then the deployment is refused
    And the deployment error mentions "NONEmptyPrefixMappedToEmptyURI"

  # Apigee: reference/policies/regular-expression-protection#deployment-errors
  # Apigee: reference/policies/regular-expression-protection#queryparamelement
  Scenario: An element without a pattern is refused with NoPatternsToEnforce
    Given this policy XML:
      """
      <RegularExpressionProtection name="REP">
        <QueryParam name="q"/>
      </RegularExpressionProtection>
      """
    And a proxy "rep" with base path "/rep" that runs "REP" on the request
    When I deploy the inline bundle to "test"
    Then the deployment is refused
    And the deployment error mentions "NoPatternsToEnforce"

  # Apigee: reference/policies/regular-expression-protection#deployment-errors
  # Apigee: reference/policies/regular-expression-protection#xmlpayloadxpathpatternelement
  Scenario: An XPath without a pattern is refused with NoPatternsToEnforce
    Given this policy XML:
      """
      <RegularExpressionProtection name="REP">
        <XMLPayload>
          <XPath>
            <Expression>/a</Expression>
            <Type>string</Type>
          </XPath>
        </XMLPayload>
      </RegularExpressionProtection>
      """
    And a proxy "rep" with base path "/rep" that runs "REP" on the request
    When I deploy the inline bundle to "test"
    Then the deployment is refused
    And the deployment error mentions "NoPatternsToEnforce"

  # Apigee: reference/policies/regular-expression-protection#deployment-errors
  # Apigee: reference/policies/regular-expression-protection#jsonpayloadjsonpathpatternelement
  Scenario: A JSONPath without a pattern is refused with NoPatternsToEnforce
    Given this policy XML:
      """
      <RegularExpressionProtection name="REP">
        <JSONPayload>
          <JSONPath>
            <Expression>$.a</Expression>
          </JSONPath>
        </JSONPayload>
      </RegularExpressionProtection>
      """
    And a proxy "rep" with base path "/rep" that runs "REP" on the request
    When I deploy the inline bundle to "test"
    Then the deployment is refused
    And the deployment error mentions "NoPatternsToEnforce"

  # Apigee: reference/policies/regular-expression-protection#deployment-errors
  Scenario: A policy that screens nothing is refused with NothingToEnforce
    Given this policy XML:
      """
      <RegularExpressionProtection name="REP">
        <Source>request</Source>
        <IgnoreUnresolvedVariables>false</IgnoreUnresolvedVariables>
      </RegularExpressionProtection>
      """
    And a proxy "rep" with base path "/rep" that runs "REP" on the request
    When I deploy the inline bundle to "test"
    Then the deployment is refused
    And the deployment error mentions "NothingToEnforce"

  # Apigee: reference/policies/regular-expression-protection#deployment-errors
  Scenario: An XPath that does not compile is refused with XPathCompilationFailed
    Given this policy XML:
      """
      <RegularExpressionProtection name="REP">
        <XMLPayload>
          <XPath>
            <Expression>/order/item[</Expression>
            <Pattern>evil</Pattern>
          </XPath>
        </XMLPayload>
      </RegularExpressionProtection>
      """
    And a proxy "rep" with base path "/rep" that runs "REP" on the request
    When I deploy the inline bundle to "test"
    Then the deployment is refused
    And the deployment error mentions "XPathCompilationFailed"

  # Apigee: reference/policies/regular-expression-protection#deployment-errors
  Scenario: An XPath with an undeclared prefix is refused with XPathCompilationFailed
    Given this policy XML:
      """
      <RegularExpressionProtection name="REP">
        <XMLPayload>
          <XPath>
            <Expression>/apigee:Greeting/apigee:User</Expression>
            <Pattern>evil</Pattern>
          </XPath>
        </XMLPayload>
      </RegularExpressionProtection>
      """
    And a proxy "rep" with base path "/rep" that runs "REP" on the request
    When I deploy the inline bundle to "test"
    Then the deployment is refused
    And the deployment error mentions "XPathCompilationFailed"

  Rule: What the gateway cannot honour is refused by name, and the rest is reported as supported

  @gateway-only
  Scenario: A Type outside the documented values is refused
    Given this policy XML:
      """
      <RegularExpressionProtection name="REP">
        <XMLPayload>
          <XPath>
            <Expression>/a</Expression>
            <Type>text</Type>
            <Pattern>evil</Pattern>
          </XPath>
        </XMLPayload>
      </RegularExpressionProtection>
      """
    And a proxy "rep" with base path "/rep" that runs "REP" on the request
    When I deploy the inline bundle to "test"
    Then the deployment is refused
    And the deployment error mentions "<Type> in <XPath>"

  @gateway-only
  Scenario: An XPath that refers to a flow variable is refused
    Given this policy XML:
      """
      <RegularExpressionProtection name="REP">
        <XMLPayload>
          <XPath>
            <Expression>/company/employee[@age&gt;=$request.header.age]</Expression>
            <Pattern>evil</Pattern>
          </XPath>
        </XMLPayload>
      </RegularExpressionProtection>
      """
    And a proxy "rep" with base path "/rep" that runs "REP" on the request
    When I deploy the inline bundle to "test"
    Then the deployment is refused
    And the deployment error mentions "XPathCompilationFailed"

  @gateway-only
  Scenario: A QueryParam without its required name is refused
    Given this policy XML:
      """
      <RegularExpressionProtection name="REP">
        <QueryParam>
          <Pattern>evil</Pattern>
        </QueryParam>
      </RegularExpressionProtection>
      """
    And a proxy "rep" with base path "/rep" that runs "REP" on the request
    When I deploy the inline bundle to "test"
    Then the deployment is refused
    And the deployment error mentions "<QueryParam>"

  # Apigee: reference/policies/regular-expression-protection#elementreference
  # Apigee: reference/policies/regular-expression-protection#displaynameelement
  Scenario: The policy of the element reference deploys as written and screens the response
    Given this policy XML:
      """
      <RegularExpressionProtection async="false" continueOnError="false" enabled="true" name="Regular-Expression-Protection-1">
         <DisplayName>Regular Expression Protection 1</DisplayName>
         <Source>response</Source>
         <IgnoreUnresolvedVariables>false</IgnoreUnresolvedVariables>
         <URIPath>
           <Pattern>REGEX PATTERN</Pattern>
           <Pattern>REGEX PATTERN</Pattern>
         </URIPath>
         <QueryParam name="a-query-param">
           <Pattern>REGEX PATTERN</Pattern>
           <Pattern>REGEX PATTERN</Pattern>
         </QueryParam>
         <Header name="a-header">
           <Pattern>REGEX PATTERN</Pattern>
           <Pattern>REGEX PATTERN</Pattern>
         </Header>
         <FormParam name="a-form-param">
           <Pattern>REGEX PATTERN</Pattern>
           <Pattern>REGEX PATTERN</Pattern>
         </FormParam>
         <Variable name="request.content">
           <Pattern>REGEX PATTERN</Pattern>
           <Pattern>REGEX PATTERN</Pattern>
         </Variable>
         <XMLPayload>
           <Namespaces>
             <Namespace prefix="apigee">http://www.apigee.com</Namespace>
           </Namespaces>
           <XPath>
             <Expression>/apigee:Greeting/apigee:User</Expression>
             <Type>string</Type>
             <Pattern>REGEX PATTERN</Pattern>
             <Pattern>REGEX PATTERN</Pattern>
           </XPath>
         </XMLPayload>
         <JSONPayload>
           <JSONPath>
             <Expression>$.store.book[*].author</Expression>
             <Pattern>REGEX PATTERN</Pattern>
             <Pattern>REGEX PATTERN</Pattern>
           </JSONPath>
          </JSONPayload>
      </RegularExpressionProtection>
      """
    And a proxy "rep" with base path "/rep" that runs "" on the request and "Regular-Expression-Protection-1" on the response
    And the inline bundle is deployed to "test"
    And the backend responds with the header "Content-Type" set to "application/xml"
    And the backend responds with the body:
      """
      <Greeting xmlns="http://www.apigee.com"><User>Ada</User></Greeting>
      """
    When I send GET /rep
    Then the response status is 200
    Given the backend responds with the body:
      """
      <Greeting xmlns="http://www.apigee.com"><User>a REGEX PATTERN here</User></Greeting>
      """
    When I send GET /rep
    Then the fault name is "ThreatDetected"

  @gateway-only
  Scenario: migrate-check reports a policy with XMLPayload as supported
    Given this policy XML:
      """
      <RegularExpressionProtection async="false" continueOnError="false" enabled="true" name="Regular-Expression-Protection-1">
         <DisplayName>Regular Expression Protection 1</DisplayName>
         <Source>response</Source>
         <IgnoreUnresolvedVariables>false</IgnoreUnresolvedVariables>
         <URIPath>
           <Pattern>REGEX PATTERN</Pattern>
           <Pattern>REGEX PATTERN</Pattern>
         </URIPath>
         <QueryParam name="a-query-param">
           <Pattern>REGEX PATTERN</Pattern>
           <Pattern>REGEX PATTERN</Pattern>
         </QueryParam>
         <Header name="a-header">
           <Pattern>REGEX PATTERN</Pattern>
           <Pattern>REGEX PATTERN</Pattern>
         </Header>
         <FormParam name="a-form-param">
           <Pattern>REGEX PATTERN</Pattern>
           <Pattern>REGEX PATTERN</Pattern>
         </FormParam>
         <Variable name="request.content">
           <Pattern>REGEX PATTERN</Pattern>
           <Pattern>REGEX PATTERN</Pattern>
         </Variable>
         <XMLPayload>
           <Namespaces>
             <Namespace prefix="apigee">http://www.apigee.com</Namespace>
           </Namespaces>
           <XPath>
             <Expression>/apigee:Greeting/apigee:User</Expression>
             <Type>string</Type>
             <Pattern>REGEX PATTERN</Pattern>
             <Pattern>REGEX PATTERN</Pattern>
           </XPath>
         </XMLPayload>
         <JSONPayload>
           <JSONPath>
             <Expression>$.store.book[*].author</Expression>
             <Pattern>REGEX PATTERN</Pattern>
             <Pattern>REGEX PATTERN</Pattern>
           </JSONPath>
          </JSONPayload>
      </RegularExpressionProtection>
      """
    And a proxy "rep" with base path "/rep" that runs "" on the request and "Regular-Expression-Protection-1" on the response
    When I run migrate-check on the inline bundle
    Then the migration report lists "Regular-Expression-Protection-1" as "supported"
    And the migrate-check exit code is 0

  @gateway-only
  Scenario: A policy with XMLPayload works the same after conversion to YAML
    Given this policy XML:
      """
      <RegularExpressionProtection name="REP">
        <XMLPayload>
          <Namespaces>
            <Namespace prefix="apigee">http://www.apigee.com</Namespace>
          </Namespaces>
          <XPath>
            <Expression>/apigee:Greeting/apigee:User</Expression>
            <Type>string</Type>
            <Pattern>(?i)drop\s+table</Pattern>
            <Pattern>--</Pattern>
          </XPath>
        </XMLPayload>
      </RegularExpressionProtection>
      """
    And a proxy "rep" with base path "/rep" that runs "REP" on the request
    And the inline bundle is converted to YAML and deployed to "test"
    And the request header "Content-Type" is "application/xml"
    When I send POST /rep with body:
      """
      <Greeting xmlns="http://www.apigee.com"><User>Ada --</User></Greeting>
      """
    Then the fault name is "ThreatDetected"
    When I send POST /rep with body:
      """
      <Greeting xmlns="http://www.apigee.com"><User>Ada</User></Greeting>
      """
    Then the response status is 200
