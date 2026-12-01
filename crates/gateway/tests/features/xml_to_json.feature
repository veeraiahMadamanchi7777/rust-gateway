# Apigee: reference/policies/xml-json-policy
Feature: XMLToJSON converts an XML message to JSON
  Every expected value comes from the XMLtoJSON policy reference. The page
  prints its JSON results on several indented lines; the gateway writes the
  same JSON without the whitespace between tokens, and the scenarios compare
  that form exactly (properties in the order of the XML document).
  Unless a scenario says otherwise, the policy runs on the response and has
  no <Source>, so it converts the backend's answer.

  Background:
    Given the backend responds with the header "Content-Type" set to "application/xml"

  Rule: Source and OutputVariable

    # Apigee: reference/policies/xml-json-policy#converting-a-response
    # Apigee: reference/policies/xml-json-policy#outputvariable
    Scenario: The documented sample converts the response and sets its Content-Type
      Given this policy XML:
        """
        <XMLToJSON name="ConvertToJSON">
          <Options>
          </Options>
          <OutputVariable>response</OutputVariable>
          <Source>response</Source>
        </XMLToJSON>
        """
      And the backend responds with the body:
        """
        <a>
          <b>100</b>
          <c>value</c>
        </a>
        """
      And a proxy "x2j" with base path "/x2j" that runs "" on the request and "ConvertToJSON" on the response
      And the inline bundle is deployed to "test"
      When I send GET /x2j
      Then the response status is 200
      And the response header "Content-Type" is "application/json"
      And the response body is:
        """
        {"a":{"b":"100","c":"value"}}
        """

    # Apigee: reference/policies/xml-json-policy#source
    Scenario: Without a Source the policy converts the request in a request flow
      Given this policy XML:
        """
        <XMLToJSON name="XML-to-JSON-1">
          <Options/>
        </XMLToJSON>
        """
      And a proxy "x2j" with base path "/x2j" that runs "XML-to-JSON-1" on the request
      And the inline bundle is deployed to "test"
      And the request header "Content-Type" is "application/xml"
      When I send POST /x2j with body:
        """
        <order><id>7</id></order>
        """
      Then the backend received a request with header "Content-Type" equal to "application/json"
      And the backend received a request with the body:
        """
        {"order":{"id":"7"}}
        """

    # Apigee: reference/policies/xml-json-policy#source
    # Apigee: reference/policies/xml-json-policy#outputvariable
    Scenario: Without a Source and an OutputVariable the policy converts the response in a response flow
      Given this policy XML:
        """
        <XMLToJSON name="XML-to-JSON-1">
          <Options/>
        </XMLToJSON>
        """
      And the backend responds with the body:
        """
        <order><id>7</id></order>
        """
      And a proxy "x2j" with base path "/x2j" that runs "" on the request and "XML-to-JSON-1" on the response
      And the inline bundle is deployed to "test"
      When I send GET /x2j
      Then the response header "Content-Type" is "application/json"
      And the response body is:
        """
        {"order":{"id":"7"}}
        """

    # Apigee: reference/policies/xml-json-policy#source
    Scenario: A message whose Content-Type is not application/xml is not converted
      Given this policy XML:
        """
        <XMLToJSON name="XML-to-JSON-1">
          <Options/>
        </XMLToJSON>
        """
      And the backend responds with the header "Content-Type" set to "text/plain"
      And the backend responds with the body:
        """
        <order><id>7</id></order>
        """
      And a proxy "x2j" with base path "/x2j" that runs "" on the request and "XML-to-JSON-1" on the response
      And the inline bundle is deployed to "test"
      When I send GET /x2j
      Then the response status is 200
      And the response header "Content-Type" is "text/plain"
      And the response body is "<order><id>7</id></order>"

    # Apigee: reference/policies/xml-json-policy#source
    @assumed
    # Assumed: the page names application/xml only; text/xml (which JSONToXML itself writes) and a charset parameter are taken as XML too
    Scenario: A Content-Type of text/xml with a charset is converted
      Given this policy XML:
        """
        <XMLToJSON name="XML-to-JSON-1">
          <Options/>
        </XMLToJSON>
        """
      And the backend responds with the header "Content-Type" set to "text/xml;charset=UTF-8"
      And the backend responds with the body:
        """
        <order><id>7</id></order>
        """
      And a proxy "x2j" with base path "/x2j" that runs "" on the request and "XML-to-JSON-1" on the response
      And the inline bundle is deployed to "test"
      When I send GET /x2j
      Then the response body is:
        """
        {"order":{"id":"7"}}
        """

    # Apigee: reference/policies/xml-json-policy#runtime-errors
    Scenario: A string variable is converted into the string OutputVariable
      Given this policy XML:
        """
        <AssignMessage name="AM-Xml">
          <AssignVariable>
            <Name>xml.text</Name>
            <Value>&lt;order&gt;&lt;id&gt;7&lt;/id&gt;&lt;/order&gt;</Value>
          </AssignVariable>
        </AssignMessage>
        """
      And this policy XML:
        """
        <XMLToJSON name="XML-to-JSON-1">
          <Source>xml.text</Source>
          <OutputVariable>json.text</OutputVariable>
          <Options/>
        </XMLToJSON>
        """
      And this policy XML:
        """
        <AssignMessage name="AM-Show">
          <Set>
            <Payload contentType="text/plain">{json.text}</Payload>
          </Set>
        </AssignMessage>
        """
      And a proxy "x2j" with base path "/x2j" that runs "" on the request and "AM-Xml, XML-to-JSON-1, AM-Show" on the response
      And the inline bundle is deployed to "test"
      When I send GET /x2j
      Then the response body is:
        """
        {"order":{"id":"7"}}
        """

    # Apigee: reference/policies/xml-json-policy#outputvariable
    @assumed
    # Assumed: the page does not describe an OutputVariable that does not exist yet; a new message is created and the source is left as it was
    Scenario: An OutputVariable that does not exist yet becomes a new message
      Given this policy XML:
        """
        <XMLToJSON name="XML-to-JSON-1">
          <Source>response</Source>
          <OutputVariable>converted</OutputVariable>
          <Options/>
        </XMLToJSON>
        """
      And this policy XML:
        """
        <AssignMessage name="AM-Show">
          <Set>
            <Headers>
              <Header name="X-Converted">{converted.content}</Header>
              <Header name="X-Converted-Type">{converted.header.content-type}</Header>
            </Headers>
          </Set>
        </AssignMessage>
        """
      And the backend responds with the body:
        """
        <order><id>7</id></order>
        """
      And a proxy "x2j" with base path "/x2j" that runs "" on the request and "XML-to-JSON-1, AM-Show" on the response
      And the inline bundle is deployed to "test"
      When I send GET /x2j
      Then the response body is "<order><id>7</id></order>"
      And the response header "X-Converted" is '{"order":{"id":"7"}}'
      And the response header "X-Converted-Type" is "application/json"

  Rule: Options or Format

    # Apigee: reference/policies/xml-json-policy#options
    # Apigee: reference/policies/xml-json-policy#deployment-errors
    Scenario: A policy with neither Options nor Format is refused with EitherOptionOrFormat
      Given this policy XML:
        """
        <XMLToJSON name="XML-to-JSON-1">
          <Source>response</Source>
        </XMLToJSON>
        """
      And a proxy "x2j" with base path "/x2j" that runs "" on the request and "XML-to-JSON-1" on the response
      When I deploy the inline bundle to "test"
      Then the deployment is refused
      And the deployment error mentions "EitherOptionOrFormat"

    # Apigee: reference/policies/xml-json-policy#format
    # Apigee: reference/policies/xml-json-policy#deployment-errors
    Scenario: An unknown Format is refused with UnknownFormat
      Given this policy XML:
        """
        <XMLToJSON name="XML-to-JSON-1">
          <Format>bing</Format>
        </XMLToJSON>
        """
      And a proxy "x2j" with base path "/x2j" that runs "" on the request and "XML-to-JSON-1" on the response
      When I deploy the inline bundle to "test"
      Then the deployment is refused
      And the deployment error mentions "UnknownFormat"

    # Apigee: reference/policies/xml-json-policy#options
    # Apigee: reference/policies/xml-json-policy#format
    Scenario: Options and Format together are refused
      Given this policy XML:
        """
        <XMLToJSON name="XML-to-JSON-1">
          <Options>
            <RecognizeNumber>true</RecognizeNumber>
          </Options>
          <Format>yahoo</Format>
        </XMLToJSON>
        """
      And a proxy "x2j" with base path "/x2j" that runs "" on the request and "XML-to-JSON-1" on the response
      When I deploy the inline bundle to "test"
      Then the deployment is refused

    @gateway-only
    Scenario: The refusal of Options with Format names both elements
      Given this policy XML:
        """
        <XMLToJSON name="XML-to-JSON-1">
          <Options>
            <RecognizeNumber>true</RecognizeNumber>
          </Options>
          <Format>yahoo</Format>
        </XMLToJSON>
        """
      And a proxy "x2j" with base path "/x2j" that runs "" on the request and "XML-to-JSON-1" on the response
      When I deploy the inline bundle to "test"
      Then the deployment is refused
      And the deployment error mentions "<Format>"
      And the deployment error mentions "<Options>"

    # Apigee: reference/policies/xml-json-policy#namespace
    Scenario: NamespaceBlockName without the other two namespace elements is refused
      Given this policy XML:
        """
        <XMLToJSON name="XML-to-JSON-1">
          <Options>
            <NamespaceBlockName>#namespaces</NamespaceBlockName>
          </Options>
        </XMLToJSON>
        """
      And a proxy "x2j" with base path "/x2j" that runs "" on the request and "XML-to-JSON-1" on the response
      When I deploy the inline bundle to "test"
      Then the deployment is refused
      And the deployment error mentions "NamespaceBlockName"

  Rule: RecognizeNumber

    # Apigee: reference/policies/xml-json-policy#recognizenumber
    Scenario: RecognizeNumber true keeps a number a number (the documented example)
      Given this policy XML:
        """
        <XMLToJSON name="XML-to-JSON-1">
          <Options>
            <RecognizeNumber>true</RecognizeNumber>
          </Options>
        </XMLToJSON>
        """
      And the backend responds with the body:
        """
        <a>
          <b>100</b>
          <c>value</c>
        </a>
        """
      And a proxy "x2j" with base path "/x2j" that runs "" on the request and "XML-to-JSON-1" on the response
      And the inline bundle is deployed to "test"
      When I send GET /x2j
      Then the response body is:
        """
        {"a":{"b":100,"c":"value"}}
        """

    # Apigee: reference/policies/xml-json-policy#recognizenumber
    Scenario: RecognizeNumber false gives a string (the documented example)
      Given this policy XML:
        """
        <XMLToJSON name="XML-to-JSON-1">
          <Options>
            <RecognizeNumber>false</RecognizeNumber>
          </Options>
        </XMLToJSON>
        """
      And the backend responds with the body:
        """
        <a>
          <b>100</b>
          <c>value</c>
        </a>
        """
      And a proxy "x2j" with base path "/x2j" that runs "" on the request and "XML-to-JSON-1" on the response
      And the inline bundle is deployed to "test"
      When I send GET /x2j
      Then the response body is:
        """
        {"a":{"b":"100","c":"value"}}
        """

    # Apigee: reference/policies/xml-json-policy#recognizenumber
    Scenario: By default a number becomes a string
      Given this policy XML:
        """
        <XMLToJSON name="XML-to-JSON-1">
          <Options/>
        </XMLToJSON>
        """
      And the backend responds with the body:
        """
        <a>
          <b>100</b>
          <c>value</c>
        </a>
        """
      And a proxy "x2j" with base path "/x2j" that runs "" on the request and "XML-to-JSON-1" on the response
      And the inline bundle is deployed to "test"
      When I send GET /x2j
      Then the response body is:
        """
        {"a":{"b":"100","c":"value"}}
        """

    # Apigee: reference/policies/xml-json-policy#recognizenumber
    # Apigee: reference/policies/xml-json-policy#striplevels
    # "number fields in the XML payload retain their original format"; the StripLevels example shows "00" staying a string beside the number 10.
    Scenario: A recognized number keeps its original format
      Given this policy XML:
        """
        <XMLToJSON name="XML-to-JSON-1">
          <Options>
            <RecognizeNumber>true</RecognizeNumber>
          </Options>
        </XMLToJSON>
        """
      And the backend responds with the body:
        """
        <a>
          <b>1.5</b>
          <c>00</c>
          <d>-3</d>
        </a>
        """
      And a proxy "x2j" with base path "/x2j" that runs "" on the request and "XML-to-JSON-1" on the response
      And the inline bundle is deployed to "test"
      When I send GET /x2j
      Then the response body is:
        """
        {"a":{"b":1.5,"c":"00","d":-3}}
        """

  Rule: RecognizeBoolean

    # Apigee: reference/policies/xml-json-policy#recognizeboolean
    Scenario: RecognizeBoolean true keeps a boolean (the documented example)
      Given this policy XML:
        """
        <XMLToJSON name="XML-to-JSON-1">
          <Options>
            <RecognizeBoolean>true</RecognizeBoolean>
          </Options>
        </XMLToJSON>
        """
      And the backend responds with the body:
        """
        <a>
          <b>true</b>
          <c>value</c>
        </a>
        """
      And a proxy "x2j" with base path "/x2j" that runs "" on the request and "XML-to-JSON-1" on the response
      And the inline bundle is deployed to "test"
      When I send GET /x2j
      Then the response body is:
        """
        {"a":{"b":true,"c":"value"}}
        """

    # Apigee: reference/policies/xml-json-policy#recognizeboolean
    Scenario: RecognizeBoolean false gives a string (the documented example)
      Given this policy XML:
        """
        <XMLToJSON name="XML-to-JSON-1">
          <Options>
            <RecognizeBoolean>false</RecognizeBoolean>
          </Options>
        </XMLToJSON>
        """
      And the backend responds with the body:
        """
        <a>
          <b>true</b>
          <c>value</c>
        </a>
        """
      And a proxy "x2j" with base path "/x2j" that runs "" on the request and "XML-to-JSON-1" on the response
      And the inline bundle is deployed to "test"
      When I send GET /x2j
      Then the response body is:
        """
        {"a":{"b":"true","c":"value"}}
        """

    # Apigee: reference/policies/xml-json-policy#recognizeboolean
    Scenario: By default a boolean becomes a string
      Given this policy XML:
        """
        <XMLToJSON name="XML-to-JSON-1">
          <Options/>
        </XMLToJSON>
        """
      And the backend responds with the body:
        """
        <a>
          <b>false</b>
          <c>value</c>
        </a>
        """
      And a proxy "x2j" with base path "/x2j" that runs "" on the request and "XML-to-JSON-1" on the response
      And the inline bundle is deployed to "test"
      When I send GET /x2j
      Then the response body is:
        """
        {"a":{"b":"false","c":"value"}}
        """

  Rule: RecognizeNull and NullValue

    # Apigee: reference/policies/xml-json-policy#recognizenull
    Scenario: RecognizeNull true turns an empty value into null (the documented example)
      Given this policy XML:
        """
        <XMLToJSON name="XML-to-JSON-1">
          <Options>
            <RecognizeNull>true</RecognizeNull>
          </Options>
        </XMLToJSON>
        """
      And the backend responds with the body:
        """
        <a>
          <b></b>
          <c>value</c>
        </a>
        """
      And a proxy "x2j" with base path "/x2j" that runs "" on the request and "XML-to-JSON-1" on the response
      And the inline bundle is deployed to "test"
      When I send GET /x2j
      Then the response body is:
        """
        {"a":{"b":null,"c":"value"}}
        """

    # Apigee: reference/policies/xml-json-policy#recognizenull
    Scenario: RecognizeNull false turns an empty value into an empty object (the documented example)
      Given this policy XML:
        """
        <XMLToJSON name="XML-to-JSON-1">
          <Options>
            <RecognizeNull>false</RecognizeNull>
          </Options>
        </XMLToJSON>
        """
      And the backend responds with the body:
        """
        <a>
          <b></b>
          <c>value</c>
        </a>
        """
      And a proxy "x2j" with base path "/x2j" that runs "" on the request and "XML-to-JSON-1" on the response
      And the inline bundle is deployed to "test"
      When I send GET /x2j
      Then the response body is:
        """
        {"a":{"b":{},"c":"value"}}
        """

    # Apigee: reference/policies/xml-json-policy#recognizenull
    Scenario: By default an empty value becomes an empty object
      Given this policy XML:
        """
        <XMLToJSON name="XML-to-JSON-1">
          <Options/>
        </XMLToJSON>
        """
      And the backend responds with the body:
        """
        <a>
          <b></b>
          <c>value</c>
        </a>
        """
      And a proxy "x2j" with base path "/x2j" that runs "" on the request and "XML-to-JSON-1" on the response
      And the inline bundle is deployed to "test"
      When I send GET /x2j
      Then the response body is:
        """
        {"a":{"b":{},"c":"value"}}
        """

    # Apigee: reference/policies/xml-json-policy#nullvalue
    Scenario: NullValue replaces a recognized null (the documented example)
      Given this policy XML:
        """
        <XMLToJSON name="XML-to-JSON-1">
          <Options>
            <RecognizeNull>true</RecognizeNull>
            <NullValue>not-present</NullValue>
          </Options>
        </XMLToJSON>
        """
      And the backend responds with the body:
        """
        <a>
          <b></b>
          <c>value</c>
        </a>
        """
      And a proxy "x2j" with base path "/x2j" that runs "" on the request and "XML-to-JSON-1" on the response
      And the inline bundle is deployed to "test"
      When I send GET /x2j
      Then the response body is:
        """
        {"a":{"b":"not-present","c":"value"}}
        """

    # Apigee: reference/policies/xml-json-policy#nullvalue
    Scenario: NullValue has no effect unless RecognizeNull is true
      Given this policy XML:
        """
        <XMLToJSON name="XML-to-JSON-1">
          <Options>
            <NullValue>not-present</NullValue>
          </Options>
        </XMLToJSON>
        """
      And the backend responds with the body:
        """
        <a>
          <b></b>
          <c>value</c>
        </a>
        """
      And a proxy "x2j" with base path "/x2j" that runs "" on the request and "XML-to-JSON-1" on the response
      And the inline bundle is deployed to "test"
      When I send GET /x2j
      Then the response body is:
        """
        {"a":{"b":{},"c":"value"}}
        """

  Rule: Namespace options

    # Apigee: reference/policies/xml-json-policy#namespace
    Scenario: By default namespaces are left out (the documented example)
      Given this policy XML:
        """
        <XMLToJSON name="XML-to-JSON-1">
          <Options/>
        </XMLToJSON>
        """
      And the backend responds with the body:
        """
        <a xmlns="http://ns.com" xmlns:ns1="http://ns1.com">
          <ns1:b>value</ns1:b>
        </a>
        """
      And a proxy "x2j" with base path "/x2j" that runs "" on the request and "XML-to-JSON-1" on the response
      And the inline bundle is deployed to "test"
      When I send GET /x2j
      Then the response body is:
        """
        {"a":{"b":"value"}}
        """

    # Apigee: reference/policies/xml-json-policy#namespace
    # The page writes the default node name as a bare "&", which is not well-formed XML; it is written "&amp;" here.
    Scenario: The three namespace options keep the namespaces (the documented example)
      Given this policy XML:
        """
        <XMLToJSON name="XML-to-JSON-1">
          <Options>
            <NamespaceBlockName>#namespaces</NamespaceBlockName>
            <DefaultNamespaceNodeName>&amp;</DefaultNamespaceNodeName>
            <NamespaceSeparator>***</NamespaceSeparator>
          </Options>
        </XMLToJSON>
        """
      And the backend responds with the body:
        """
        <a xmlns="http://ns.com" xmlns:ns1="http://ns1.com">
          <ns1:b>value</ns1:b>
        </a>
        """
      And a proxy "x2j" with base path "/x2j" that runs "" on the request and "XML-to-JSON-1" on the response
      And the inline bundle is deployed to "test"
      When I send GET /x2j
      Then the response body is:
        """
        {"a":{"#namespaces":{"&":"http://ns.com","ns1":"http://ns1.com"},"ns1***b":"value"}}
        """

    # Apigee: reference/policies/xml-json-policy#namespace
    Scenario: Other names for the namespace block, the default node and the separator
      Given this policy XML:
        """
        <XMLToJSON name="XML-to-JSON-1">
          <Options>
            <NamespaceBlockName>xmlns</NamespaceBlockName>
            <DefaultNamespaceNodeName>default</DefaultNamespaceNodeName>
            <NamespaceSeparator>:</NamespaceSeparator>
          </Options>
        </XMLToJSON>
        """
      And the backend responds with the body:
        """
        <a xmlns="http://ns.com" xmlns:ns1="http://ns1.com">
          <ns1:b>value</ns1:b>
        </a>
        """
      And a proxy "x2j" with base path "/x2j" that runs "" on the request and "XML-to-JSON-1" on the response
      And the inline bundle is deployed to "test"
      When I send GET /x2j
      Then the response body is:
        """
        {"a":{"xmlns":{"default":"http://ns.com","ns1":"http://ns1.com"},"ns1:b":"value"}}
        """

  Rule: Text options

    # Apigee: reference/policies/xml-json-policy#text
    Scenario: TextAlwaysAsProperty false: a single text child is the value (the documented example)
      Given this policy XML:
        """
        <XMLToJSON name="XML-to-JSON-1">
          <Options>
            <TextAlwaysAsProperty>false</TextAlwaysAsProperty>
            <TextNodeName>#text</TextNodeName>
          </Options>
        </XMLToJSON>
        """
      And the backend responds with the body:
        """
        <a>value1</a>
        """
      And a proxy "x2j" with base path "/x2j" that runs "" on the request and "XML-to-JSON-1" on the response
      And the inline bundle is deployed to "test"
      When I send GET /x2j
      Then the response body is:
        """
        {"a":"value1"}
        """

    # Apigee: reference/policies/xml-json-policy#text
    Scenario: TextAlwaysAsProperty true: a single text child is a property (the documented example)
      Given this policy XML:
        """
        <XMLToJSON name="XML-to-JSON-1">
          <Options>
            <TextAlwaysAsProperty>true</TextAlwaysAsProperty>
            <TextNodeName>#text</TextNodeName>
          </Options>
        </XMLToJSON>
        """
      And the backend responds with the body:
        """
        <a>value1</a>
        """
      And a proxy "x2j" with base path "/x2j" that runs "" on the request and "XML-to-JSON-1" on the response
      And the inline bundle is deployed to "test"
      When I send GET /x2j
      Then the response body is:
        """
        {"a":{"#text":"value1"}}
        """

    # Apigee: reference/policies/xml-json-policy#text
    Scenario: TextAlwaysAsProperty false: text beside a child element is a property (the documented example)
      Given this policy XML:
        """
        <XMLToJSON name="XML-to-JSON-1">
          <Options>
            <TextAlwaysAsProperty>false</TextAlwaysAsProperty>
            <TextNodeName>#text</TextNodeName>
          </Options>
        </XMLToJSON>
        """
      And the backend responds with the body:
        """
        <a>value1
          <b>value2</b>
        </a>
        """
      And a proxy "x2j" with base path "/x2j" that runs "" on the request and "XML-to-JSON-1" on the response
      And the inline bundle is deployed to "test"
      When I send GET /x2j
      Then the response body is:
        """
        {"a":{"#text":"value1\n","b":"value2"}}
        """

    # Apigee: reference/policies/xml-json-policy#text
    Scenario: TextAlwaysAsProperty true: every text is a property (the documented example)
      Given this policy XML:
        """
        <XMLToJSON name="XML-to-JSON-1">
          <Options>
            <TextAlwaysAsProperty>true</TextAlwaysAsProperty>
            <TextNodeName>#text</TextNodeName>
          </Options>
        </XMLToJSON>
        """
      And the backend responds with the body:
        """
        <a>value1
          <b>value2</b>
        </a>
        """
      And a proxy "x2j" with base path "/x2j" that runs "" on the request and "XML-to-JSON-1" on the response
      And the inline bundle is deployed to "test"
      When I send GET /x2j
      Then the response body is:
        """
        {"a":{"#text":"value1\n","b":{"#text":"value2"}}}
        """

    # Apigee: reference/policies/xml-json-policy#text
    Scenario: By default TextAlwaysAsProperty is false and TextNodeName is the blank string
      Given this policy XML:
        """
        <XMLToJSON name="XML-to-JSON-1">
          <Options/>
        </XMLToJSON>
        """
      And the backend responds with the body:
        """
        <a>value1
          <b>value2</b>
        </a>
        """
      And a proxy "x2j" with base path "/x2j" that runs "" on the request and "XML-to-JSON-1" on the response
      And the inline bundle is deployed to "test"
      When I send GET /x2j
      Then the response body is:
        """
        {"a":{"":"value1\n","b":"value2"}}
        """

  Rule: Attribute options

    # Apigee: reference/policies/xml-json-policy#attribute
    Scenario: AttributeBlockName and AttributePrefix together (the documented example)
      Given this policy XML:
        """
        <XMLToJSON name="XML-to-JSON-1">
          <Options>
            <AttributeBlockName>FOO_BLOCK</AttributeBlockName>
            <AttributePrefix>BAR_</AttributePrefix>
          </Options>
        </XMLToJSON>
        """
      And the backend responds with the body:
        """
        <a attrib1="value1" attrib2="value2"/>
        """
      And a proxy "x2j" with base path "/x2j" that runs "" on the request and "XML-to-JSON-1" on the response
      And the inline bundle is deployed to "test"
      When I send GET /x2j
      Then the response body is:
        """
        {"a":{"FOO_BLOCK":{"BAR_attrib1":"value1","BAR_attrib2":"value2"}}}
        """

    # Apigee: reference/policies/xml-json-policy#attribute
    Scenario: Only AttributeBlockName (the documented example)
      Given this policy XML:
        """
        <XMLToJSON name="XML-to-JSON-1">
          <Options>
            <AttributeBlockName>FOO_BLOCK</AttributeBlockName>
          </Options>
        </XMLToJSON>
        """
      And the backend responds with the body:
        """
        <a attrib1="value1" attrib2="value2"/>
        """
      And a proxy "x2j" with base path "/x2j" that runs "" on the request and "XML-to-JSON-1" on the response
      And the inline bundle is deployed to "test"
      When I send GET /x2j
      Then the response body is:
        """
        {"a":{"FOO_BLOCK":{"attrib1":"value1","attrib2":"value2"}}}
        """

    # Apigee: reference/policies/xml-json-policy#attribute
    Scenario: Only AttributePrefix (the documented example)
      Given this policy XML:
        """
        <XMLToJSON name="XML-to-JSON-1">
          <Options>
            <AttributePrefix>BAR_</AttributePrefix>
          </Options>
        </XMLToJSON>
        """
      And the backend responds with the body:
        """
        <a attrib1="value1" attrib2="value2"/>
        """
      And a proxy "x2j" with base path "/x2j" that runs "" on the request and "XML-to-JSON-1" on the response
      And the inline bundle is deployed to "test"
      When I send GET /x2j
      Then the response body is:
        """
        {"a":{"BAR_attrib1":"value1","BAR_attrib2":"value2"}}
        """

    # Apigee: reference/policies/xml-json-policy#attribute
    Scenario: Neither attribute option (the documented example)
      Given this policy XML:
        """
        <XMLToJSON name="XML-to-JSON-1">
          <Options/>
        </XMLToJSON>
        """
      And the backend responds with the body:
        """
        <a attrib1="value1" attrib2="value2"/>
        """
      And a proxy "x2j" with base path "/x2j" that runs "" on the request and "XML-to-JSON-1" on the response
      And the inline bundle is deployed to "test"
      When I send GET /x2j
      Then the response body is:
        """
        {"a":{"attrib1":"value1","attrib2":"value2"}}
        """

  Rule: OutputPrefix and OutputSuffix

    # Apigee: reference/policies/xml-json-policy#output
    Scenario: A prefix and a suffix wrap the JSON (the documented example)
      Given this policy XML:
        """
        <XMLToJSON name="XML-to-JSON-1">
          <Options>
            <OutputPrefix>{ "result": </OutputPrefix>
            <OutputSuffix>}</OutputSuffix>
          </Options>
        </XMLToJSON>
        """
      And the backend responds with the body:
        """
        <a>value</a>
        """
      And a proxy "x2j" with base path "/x2j" that runs "" on the request and "XML-to-JSON-1" on the response
      And the inline bundle is deployed to "test"
      When I send GET /x2j
      Then the response JSON at "result.a" is "value"
      And the response body contains '{"a":"value"}}'

    # Apigee: reference/policies/xml-json-policy#output
    Scenario: A prefix alone can give invalid JSON (the documented example)
      Given this policy XML:
        """
        <XMLToJSON name="XML-to-JSON-1">
          <Options>
            <OutputPrefix>PREFIX_</OutputPrefix>
          </Options>
        </XMLToJSON>
        """
      And the backend responds with the body:
        """
        <a>value</a>
        """
      And a proxy "x2j" with base path "/x2j" that runs "" on the request and "XML-to-JSON-1" on the response
      And the inline bundle is deployed to "test"
      When I send GET /x2j
      Then the response body is:
        """
        PREFIX_{"a":"value"}
        """

    # Apigee: reference/policies/xml-json-policy#output
    # "You may omit either or both of OutputPrefix and OutputSuffix."
    Scenario: A suffix alone is added after the JSON
      Given this policy XML:
        """
        <XMLToJSON name="XML-to-JSON-1">
          <Options>
            <OutputSuffix>_SUFFIX</OutputSuffix>
          </Options>
        </XMLToJSON>
        """
      And the backend responds with the body:
        """
        <a>value</a>
        """
      And a proxy "x2j" with base path "/x2j" that runs "" on the request and "XML-to-JSON-1" on the response
      And the inline bundle is deployed to "test"
      When I send GET /x2j
      Then the response body is:
        """
        {"a":"value"}_SUFFIX
        """

    # Apigee: reference/policies/xml-json-policy#output
    Scenario: Neither a prefix nor a suffix (the documented example)
      Given this policy XML:
        """
        <XMLToJSON name="XML-to-JSON-1">
          <Options/>
        </XMLToJSON>
        """
      And the backend responds with the body:
        """
        <a>value</a>
        """
      And a proxy "x2j" with base path "/x2j" that runs "" on the request and "XML-to-JSON-1" on the response
      And the inline bundle is deployed to "test"
      When I send GET /x2j
      Then the response body is:
        """
        {"a":"value"}
        """

  Rule: StripLevels

    # Apigee: reference/policies/xml-json-policy#striplevels
    Scenario: By default no level is stripped (the documented SOAP example)
      Given this policy XML:
        """
        <XMLToJSON name="XML-to-JSON-1">
          <Options/>
        </XMLToJSON>
        """
      And the backend responds with the body:
        """
        <soap:Envelope xmlns:soap="http://schemas.xmlsoap.org/soap/envelope/" xmlns:xsi="http://www.w3.org/2001/Schemata-instance" xmlns:xsd="http://www.w3.org/2001/XMLSchema">
          <soap:Body>
              <GetCityWeatherByZIPResponse xmlns="http://ws.cdyne.com/WeatherWS/">
                  <GetCityWeatherByZIPResult>
                      <State>CO</State>
                      <City>Denver</City>
                      <Description>Sunny</Description>
                      <Temperature>62</Temperature>
                  </GetCityWeatherByZIPResult>
              </GetCityWeatherByZIPResponse>
          </soap:Body>
        </soap:Envelope>
        """
      And a proxy "x2j" with base path "/x2j" that runs "" on the request and "XML-to-JSON-1" on the response
      And the inline bundle is deployed to "test"
      When I send GET /x2j
      Then the response body is:
        """
        {"Envelope":{"Body":{"GetCityWeatherByZIPResponse":{"GetCityWeatherByZIPResult":{"State":"CO","City":"Denver","Description":"Sunny","Temperature":"62"}}}}}
        """

    # Apigee: reference/policies/xml-json-policy#striplevels
    Scenario: StripLevels 4 removes the four parent levels (the documented SOAP example)
      Given this policy XML:
        """
        <XMLToJSON name="XML-to-JSON-1">
          <Options>
            <StripLevels>4</StripLevels>
          </Options>
        </XMLToJSON>
        """
      And the backend responds with the body:
        """
        <soap:Envelope xmlns:soap="http://schemas.xmlsoap.org/soap/envelope/" xmlns:xsi="http://www.w3.org/2001/Schemata-instance" xmlns:xsd="http://www.w3.org/2001/XMLSchema">
          <soap:Body>
              <GetCityWeatherByZIPResponse xmlns="http://ws.cdyne.com/WeatherWS/">
                  <GetCityWeatherByZIPResult>
                      <State>CO</State>
                      <City>Denver</City>
                      <Description>Sunny</Description>
                      <Temperature>62</Temperature>
                  </GetCityWeatherByZIPResult>
              </GetCityWeatherByZIPResponse>
          </soap:Body>
        </soap:Envelope>
        """
      And a proxy "x2j" with base path "/x2j" that runs "" on the request and "XML-to-JSON-1" on the response
      And the inline bundle is deployed to "test"
      When I send GET /x2j
      Then the response body is:
        """
        {"State":"CO","City":"Denver","Description":"Sunny","Temperature":"62"}
        """

    # Apigee: reference/policies/xml-json-policy#striplevels
    Scenario: StripLevels 0 strips nothing
      Given this policy XML:
        """
        <XMLToJSON name="XML-to-JSON-1">
          <Options>
            <StripLevels>0</StripLevels>
          </Options>
        </XMLToJSON>
        """
      And the backend responds with the body:
        """
        <a><b>value</b></a>
        """
      And a proxy "x2j" with base path "/x2j" that runs "" on the request and "XML-to-JSON-1" on the response
      And the inline bundle is deployed to "test"
      When I send GET /x2j
      Then the response body is:
        """
        {"a":{"b":"value"}}
        """

    # Apigee: reference/policies/xml-json-policy#striplevels
    # The page shows the JSON only, and only its beginning; the XML here is a SOAP response of that shape.
    Scenario: StripLevels 3 leaves the first element with several children (the documented forecast example)
      Given this policy XML:
        """
        <XMLToJSON name="XML-to-JSON-1">
          <Options>
            <RecognizeNumber>true</RecognizeNumber>
            <StripLevels>3</StripLevels>
          </Options>
        </XMLToJSON>
        """
      And the backend responds with the body:
        """
        <soap:Envelope xmlns:soap="http://schemas.xmlsoap.org/soap/envelope/">
          <soap:Body>
            <GetCityForecastByZIPResponse xmlns="http://ws.cdyne.com/WeatherWS/">
              <GetCityForecastByZIPResult>
                <ResponseText>City Found</ResponseText>
                <ForecastResult>
                  <Forecast>
                    <ProbabilityOfPrecipiation>
                      <Nighttime>00</Nighttime>
                      <Daytime>10</Daytime>
                    </ProbabilityOfPrecipiation>
                  </Forecast>
                  <Forecast>
                    <ProbabilityOfPrecipiation>
                      <Nighttime>20</Nighttime>
                      <Daytime>30</Daytime>
                    </ProbabilityOfPrecipiation>
                  </Forecast>
                </ForecastResult>
              </GetCityForecastByZIPResult>
            </GetCityForecastByZIPResponse>
          </soap:Body>
        </soap:Envelope>
        """
      And a proxy "x2j" with base path "/x2j" that runs "" on the request and "XML-to-JSON-1" on the response
      And the inline bundle is deployed to "test"
      When I send GET /x2j
      Then the response body is:
        """
        {"GetCityForecastByZIPResult":{"ResponseText":"City Found","ForecastResult":{"Forecast":[{"ProbabilityOfPrecipiation":{"Nighttime":"00","Daytime":10}},{"ProbabilityOfPrecipiation":{"Nighttime":20,"Daytime":30}}]}}}
        """

    # Apigee: reference/policies/xml-json-policy#striplevels
    # The page shows the JSON only, and only its beginning; the XML here is a SOAP response of that shape.
    Scenario: StripLevels 4 strips the first element with several children (the documented forecast example)
      Given this policy XML:
        """
        <XMLToJSON name="XML-to-JSON-1">
          <Options>
            <RecognizeNumber>true</RecognizeNumber>
            <StripLevels>4</StripLevels>
          </Options>
        </XMLToJSON>
        """
      And the backend responds with the body:
        """
        <soap:Envelope xmlns:soap="http://schemas.xmlsoap.org/soap/envelope/">
          <soap:Body>
            <GetCityForecastByZIPResponse xmlns="http://ws.cdyne.com/WeatherWS/">
              <GetCityForecastByZIPResult>
                <ResponseText>City Found</ResponseText>
                <ForecastResult>
                  <Forecast>
                    <ProbabilityOfPrecipiation>
                      <Nighttime>00</Nighttime>
                      <Daytime>10</Daytime>
                    </ProbabilityOfPrecipiation>
                  </Forecast>
                  <Forecast>
                    <ProbabilityOfPrecipiation>
                      <Nighttime>20</Nighttime>
                      <Daytime>30</Daytime>
                    </ProbabilityOfPrecipiation>
                  </Forecast>
                </ForecastResult>
              </GetCityForecastByZIPResult>
            </GetCityForecastByZIPResponse>
          </soap:Body>
        </soap:Envelope>
        """
      And a proxy "x2j" with base path "/x2j" that runs "" on the request and "XML-to-JSON-1" on the response
      And the inline bundle is deployed to "test"
      When I send GET /x2j
      Then the response body is:
        """
        {"ResponseText":"City Found","ForecastResult":{"Forecast":[{"ProbabilityOfPrecipiation":{"Nighttime":"00","Daytime":10}},{"ProbabilityOfPrecipiation":{"Nighttime":20,"Daytime":30}}]}}
        """

    # Apigee: reference/policies/xml-json-policy#striplevels
    # The page shows the JSON only, and only its beginning; the XML here is a SOAP response of that shape.
    Scenario: A StripLevels beyond the first element with several children changes nothing more
      Given this policy XML:
        """
        <XMLToJSON name="XML-to-JSON-1">
          <Options>
            <RecognizeNumber>true</RecognizeNumber>
            <StripLevels>7</StripLevels>
          </Options>
        </XMLToJSON>
        """
      And the backend responds with the body:
        """
        <soap:Envelope xmlns:soap="http://schemas.xmlsoap.org/soap/envelope/">
          <soap:Body>
            <GetCityForecastByZIPResponse xmlns="http://ws.cdyne.com/WeatherWS/">
              <GetCityForecastByZIPResult>
                <ResponseText>City Found</ResponseText>
                <ForecastResult>
                  <Forecast>
                    <ProbabilityOfPrecipiation>
                      <Nighttime>00</Nighttime>
                      <Daytime>10</Daytime>
                    </ProbabilityOfPrecipiation>
                  </Forecast>
                  <Forecast>
                    <ProbabilityOfPrecipiation>
                      <Nighttime>20</Nighttime>
                      <Daytime>30</Daytime>
                    </ProbabilityOfPrecipiation>
                  </Forecast>
                </ForecastResult>
              </GetCityForecastByZIPResult>
            </GetCityForecastByZIPResponse>
          </soap:Body>
        </soap:Envelope>
        """
      And a proxy "x2j" with base path "/x2j" that runs "" on the request and "XML-to-JSON-1" on the response
      And the inline bundle is deployed to "test"
      When I send GET /x2j
      Then the response body is:
        """
        {"ResponseText":"City Found","ForecastResult":{"Forecast":[{"ProbabilityOfPrecipiation":{"Nighttime":"00","Daytime":10}},{"ProbabilityOfPrecipiation":{"Nighttime":20,"Daytime":30}}]}}
        """

  Rule: TreatAsArray

    # Apigee: reference/policies/xml-json-policy#treatasarray
    # The page's XML block starts at <teacher>; its JSON has the <teachers> root, which is added here.
    Scenario: By default a repeated element becomes an array (the documented example)
      Given this policy XML:
        """
        <XMLToJSON name="XML-to-JSON-1">
          <Options/>
        </XMLToJSON>
        """
      And the backend responds with the body:
        """
        <teachers>
          <teacher>
              <name>teacherA</name>
              <studentnames>
                  <name>student1</name>
                  <name>student2</name>
              </studentnames>
          </teacher>
        </teachers>
        """
      And a proxy "x2j" with base path "/x2j" that runs "" on the request and "XML-to-JSON-1" on the response
      And the inline bundle is deployed to "test"
      When I send GET /x2j
      Then the response body is:
        """
        {"teachers":{"teacher":{"name":"teacherA","studentnames":{"name":["student1","student2"]}}}}
        """

    # Apigee: reference/policies/xml-json-policy#treatasarray
    # The page's XML block starts at <teacher>; its JSON has the <teachers> root, which is added here.
    Scenario: By default a single element becomes a single value (the documented example)
      Given this policy XML:
        """
        <XMLToJSON name="XML-to-JSON-1">
          <Options/>
        </XMLToJSON>
        """
      And the backend responds with the body:
        """
        <teachers>
          <teacher>
              <name>teacherA</name>
              <studentnames>
                  <name>student1</name>
              </studentnames>
          </teacher>
        </teachers>
        """
      And a proxy "x2j" with base path "/x2j" that runs "" on the request and "XML-to-JSON-1" on the response
      And the inline bundle is deployed to "test"
      When I send GET /x2j
      Then the response body is:
        """
        {"teachers":{"teacher":{"name":"teacherA","studentnames":{"name":"student1"}}}}
        """

    # Apigee: reference/policies/xml-json-policy#treatasarray
    # The page's XML block starts at <teacher>; its JSON has the <teachers> root, which is added here.
    Scenario: A Path makes a single element an array (the documented example)
      Given this policy XML:
        """
        <XMLToJSON name="XML-to-JSON-1">
          <Options>
            <TreatAsArray>
                <Path>teachers/teacher/studentnames/name</Path>
            </TreatAsArray>
          </Options>
        </XMLToJSON>
        """
      And the backend responds with the body:
        """
        <teachers>
          <teacher>
              <name>teacherA</name>
              <studentnames>
                  <name>student1</name>
              </studentnames>
          </teacher>
        </teachers>
        """
      And a proxy "x2j" with base path "/x2j" that runs "" on the request and "XML-to-JSON-1" on the response
      And the inline bundle is deployed to "test"
      When I send GET /x2j
      Then the response body is:
        """
        {"teachers":{"teacher":{"name":"teacherA","studentnames":{"name":["student1"]}}}}
        """

    # Apigee: reference/policies/xml-json-policy#optionstreatasarraypathelement-attributes
    Scenario: unwrap="false" is the default and keeps the element
      Given this policy XML:
        """
        <XMLToJSON name="XML-to-JSON-1">
          <Options>
            <TreatAsArray>
                <Path unwrap="false">teachers/teacher/studentnames/name</Path>
            </TreatAsArray>
          </Options>
        </XMLToJSON>
        """
      And the backend responds with the body:
        """
        <teachers>
          <teacher>
              <name>teacherA</name>
              <studentnames>
                  <name>student1</name>
              </studentnames>
          </teacher>
        </teachers>
        """
      And a proxy "x2j" with base path "/x2j" that runs "" on the request and "XML-to-JSON-1" on the response
      And the inline bundle is deployed to "test"
      When I send GET /x2j
      Then the response body is:
        """
        {"teachers":{"teacher":{"name":"teacherA","studentnames":{"name":["student1"]}}}}
        """

    # Apigee: reference/policies/xml-json-policy#optionstreatasarraypathelement-attributes
    # The page's XML block starts at <teacher>; its JSON has the <teachers> root, which is added here.
    Scenario: unwrap="true" removes the elements from the output (the documented example)
      Given this policy XML:
        """
        <XMLToJSON name="XML-to-JSON-1">
          <Options>
            <TreatAsArray>
                <Path unwrap="true">teachers/teacher</Path>
                <Path unwrap="true">teachers/teacher/studentnames/name</Path>
            </TreatAsArray>
          </Options>
        </XMLToJSON>
        """
      And the backend responds with the body:
        """
        <teachers>
          <teacher>
              <name>teacherA</name>
              <studentnames>
                  <name>student1</name>
                  <name>student2</name>
              </studentnames>
          </teacher>
        </teachers>
        """
      And a proxy "x2j" with base path "/x2j" that runs "" on the request and "XML-to-JSON-1" on the response
      And the inline bundle is deployed to "test"
      When I send GET /x2j
      Then the response body is:
        """
        {"teachers":[{"name":"teacherA","studentnames":["student1","student2"]}]}
        """

  Rule: Format

    # Apigee: reference/policies/xml-json-policy#format-xmlcom
    # The page defines each format as a set of options; the result follows from the option sections above.
    Scenario: Format xml.com: RecognizeNull, TextNodeName #text, AttributePrefix @
      Given this policy XML:
        """
        <XMLToJSON name="XML-to-JSON-1">
          <Format>xml.com</Format>
        </XMLToJSON>
        """
      And the backend responds with the body:
        """
        <a xmlns="http://ns.com" xmlns:ns1="http://ns1.com" id="7">
          <ns1:b>100</ns1:b>
          <c></c>
        </a>
        """
      And a proxy "x2j" with base path "/x2j" that runs "" on the request and "XML-to-JSON-1" on the response
      And the inline bundle is deployed to "test"
      When I send GET /x2j
      Then the response body is:
        """
        {"a":{"@id":"7","b":"100","c":null}}
        """

    # Apigee: reference/policies/xml-json-policy#format-xmlcom
    # The page defines each format as a set of options; the result follows from the option sections above.
    Scenario: Format xml.com names mixed text #text
      Given this policy XML:
        """
        <XMLToJSON name="XML-to-JSON-1">
          <Format>xml.com</Format>
        </XMLToJSON>
        """
      And the backend responds with the body:
        """
        <a>value1
          <b>value2</b>
        </a>
        """
      And a proxy "x2j" with base path "/x2j" that runs "" on the request and "XML-to-JSON-1" on the response
      And the inline bundle is deployed to "test"
      When I send GET /x2j
      Then the response body is:
        """
        {"a":{"#text":"value1\n","b":"value2"}}
        """

    # Apigee: reference/policies/xml-json-policy#format-yahoo
    # The page defines each format as a set of options; the result follows from the option sections above.
    Scenario: Format yahoo: RecognizeNumber, TextNodeName content
      Given this policy XML:
        """
        <XMLToJSON name="XML-to-JSON-1">
          <Format>yahoo</Format>
        </XMLToJSON>
        """
      And the backend responds with the body:
        """
        <a xmlns="http://ns.com" xmlns:ns1="http://ns1.com" id="7">
          <ns1:b>100</ns1:b>
          <c></c>
        </a>
        """
      And a proxy "x2j" with base path "/x2j" that runs "" on the request and "XML-to-JSON-1" on the response
      And the inline bundle is deployed to "test"
      When I send GET /x2j
      Then the response body is:
        """
        {"a":{"id":"7","b":100,"c":{}}}
        """

    # Apigee: reference/policies/xml-json-policy#format-yahoo
    # The page defines each format as a set of options; the result follows from the option sections above.
    Scenario: Format yahoo names mixed text content
      Given this policy XML:
        """
        <XMLToJSON name="XML-to-JSON-1">
          <Format>yahoo</Format>
        </XMLToJSON>
        """
      And the backend responds with the body:
        """
        <a>value1
          <b>value2</b>
        </a>
        """
      And a proxy "x2j" with base path "/x2j" that runs "" on the request and "XML-to-JSON-1" on the response
      And the inline bundle is deployed to "test"
      When I send GET /x2j
      Then the response body is:
        """
        {"a":{"content":"value1\n","b":"value2"}}
        """

    # Apigee: reference/policies/xml-json-policy#format-google
    # The page defines each format as a set of options; the result follows from the option sections above.
    Scenario: Format google: TextNodeName $t, NamespaceSeparator $, TextAlwaysAsProperty
      Given this policy XML:
        """
        <XMLToJSON name="XML-to-JSON-1">
          <Format>google</Format>
        </XMLToJSON>
        """
      And the backend responds with the body:
        """
        <a xmlns="http://ns.com" xmlns:ns1="http://ns1.com" id="7">
          <ns1:b>100</ns1:b>
          <c></c>
        </a>
        """
      And a proxy "x2j" with base path "/x2j" that runs "" on the request and "XML-to-JSON-1" on the response
      And the inline bundle is deployed to "test"
      When I send GET /x2j
      Then the response body is:
        """
        {"a":{"id":"7","ns1$b":{"$t":"100"},"c":{}}}
        """

    # Apigee: reference/policies/xml-json-policy#format-badgerfish
    # The page defines each format as a set of options; the result follows from the option sections above.
    Scenario: Format badgerFish: text as $, attributes with @, namespaces in @xmlns
      Given this policy XML:
        """
        <XMLToJSON name="XML-to-JSON-1">
          <Format>badgerFish</Format>
        </XMLToJSON>
        """
      And the backend responds with the body:
        """
        <a xmlns="http://ns.com" xmlns:ns1="http://ns1.com" id="7">
          <ns1:b>100</ns1:b>
          <c></c>
        </a>
        """
      And a proxy "x2j" with base path "/x2j" that runs "" on the request and "XML-to-JSON-1" on the response
      And the inline bundle is deployed to "test"
      When I send GET /x2j
      Then the response body is:
        """
        {"a":{"@xmlns":{"$":"http://ns.com","ns1":"http://ns1.com"},"@id":"7","ns1:b":{"$":"100"},"c":{}}}
        """

  Rule: Runtime errors

    # Apigee: reference/policies/xml-json-policy#runtime-errors
    Scenario: An empty XML payload raises ExecutionFailed
      Given this policy XML:
        """
        <XMLToJSON name="XML-to-JSON-1">
          <Options/>
        </XMLToJSON>
        """
      And a proxy "x2j" with base path "/x2j" that runs "" on the request and "XML-to-JSON-1" on the response
      And the inline bundle is deployed to "test"
      When I send GET /x2j
      Then the fault code is "steps.xmltojson.ExecutionFailed"

    # Apigee: reference/policies/xml-json-policy#runtime-errors
    Scenario: A malformed XML payload raises ExecutionFailed
      Given this policy XML:
        """
        <XMLToJSON name="XML-to-JSON-1">
          <Options/>
        </XMLToJSON>
        """
      And the backend responds with the body:
        """
        <order><id>7</order>
        """
      And a proxy "x2j" with base path "/x2j" that runs "" on the request and "XML-to-JSON-1" on the response
      And the inline bundle is deployed to "test"
      When I send GET /x2j
      Then the fault code is "steps.xmltojson.ExecutionFailed"
      And the fault name is "ExecutionFailed"

    # Apigee: reference/policies/xml-json-policy#runtime-errors
    Scenario: A message Source with a string OutputVariable raises InCompatibleTypes
      Given this policy XML:
        """
        <AssignMessage name="AM-String">
          <AssignVariable>
            <Name>converted</Name>
            <Value>a string</Value>
          </AssignVariable>
        </AssignMessage>
        """
      And this policy XML:
        """
        <XMLToJSON name="XML-to-JSON-1">
          <Source>response</Source>
          <OutputVariable>converted</OutputVariable>
          <Options/>
        </XMLToJSON>
        """
      And the backend responds with the body:
        """
        <order><id>7</id></order>
        """
      And a proxy "x2j" with base path "/x2j" that runs "" on the request and "AM-String, XML-to-JSON-1" on the response
      And the inline bundle is deployed to "test"
      When I send GET /x2j
      Then the fault code is "steps.xmltojson.InCompatibleTypes"

    # Apigee: reference/policies/xml-json-policy#runtime-errors
    Scenario: A string Source with a message OutputVariable raises InCompatibleTypes
      Given this policy XML:
        """
        <AssignMessage name="AM-Xml">
          <AssignVariable>
            <Name>xml.text</Name>
            <Value>&lt;order&gt;&lt;id&gt;7&lt;/id&gt;&lt;/order&gt;</Value>
          </AssignVariable>
        </AssignMessage>
        """
      And this policy XML:
        """
        <XMLToJSON name="XML-to-JSON-1">
          <Source>xml.text</Source>
          <OutputVariable>response</OutputVariable>
          <Options/>
        </XMLToJSON>
        """
      And a proxy "x2j" with base path "/x2j" that runs "" on the request and "AM-Xml, XML-to-JSON-1" on the response
      And the inline bundle is deployed to "test"
      When I send GET /x2j
      Then the fault code is "steps.xmltojson.InCompatibleTypes"

    # Apigee: reference/policies/xml-json-policy#runtime-errors
    Scenario: A Source that is neither a message nor a string raises InvalidSourceType
      Given this policy XML:
        """
        <XMLToJSON name="XML-to-JSON-1">
          <Source>response.status.code</Source>
          <OutputVariable>json.text</OutputVariable>
          <Options/>
        </XMLToJSON>
        """
      And a proxy "x2j" with base path "/x2j" that runs "" on the request and "XML-to-JSON-1" on the response
      And the inline bundle is deployed to "test"
      When I send GET /x2j
      Then the fault code is "steps.xmltojson.InvalidSourceType"

    # Apigee: reference/policies/xml-json-policy#runtime-errors
    Scenario: A string Source without an OutputVariable raises OutputVariableIsNotAvailable
      Given this policy XML:
        """
        <AssignMessage name="AM-Xml">
          <AssignVariable>
            <Name>xml.text</Name>
            <Value>&lt;order&gt;&lt;id&gt;7&lt;/id&gt;&lt;/order&gt;</Value>
          </AssignVariable>
        </AssignMessage>
        """
      And this policy XML:
        """
        <XMLToJSON name="XML-to-JSON-1">
          <Source>xml.text</Source>
          <Options/>
        </XMLToJSON>
        """
      And a proxy "x2j" with base path "/x2j" that runs "" on the request and "AM-Xml, XML-to-JSON-1" on the response
      And the inline bundle is deployed to "test"
      When I send GET /x2j
      Then the fault code is "steps.xmltojson.OutputVariableIsNotAvailable"

    # Apigee: reference/policies/xml-json-policy#runtime-errors
    # Apigee: reference/policies/xml-json-policy#example-error-response
    # The example's errorcode reads "steps.xml2json.SourceUnavailable"; the runtime errors table, which is the
    # reference for fault codes, has "steps.xmltojson.SourceUnavailable".
    Scenario: A Source that is not defined raises SourceUnavailable with the documented fault string
      Given this policy XML:
        """
        <XMLToJSON name="XMLtoJSON-1">
          <Source>xyz</Source>
          <Options/>
        </XMLToJSON>
        """
      And a proxy "x2j" with base path "/x2j" that runs "XMLtoJSON-1" on the request
      And the inline bundle is deployed to "test"
      When I send GET /x2j
      Then the fault code is "steps.xmltojson.SourceUnavailable"
      And the fault string is "XMLToJSON[XMLtoJSON-1]: Source xyz is not available"

    # Apigee: reference/policies/xml-json-policy#runtime-errors
    Scenario: The response as Source in a request flow is out of scope and raises SourceUnavailable
      Given this policy XML:
        """
        <XMLToJSON name="XML-to-JSON-1">
          <Source>response</Source>
          <Options/>
        </XMLToJSON>
        """
      And a proxy "x2j" with base path "/x2j" that runs "XML-to-JSON-1" on the request
      And the inline bundle is deployed to "test"
      When I send GET /x2j
      Then the fault code is "steps.xmltojson.SourceUnavailable"
      And the backend received 0 requests

    # Apigee: reference/policies/xml-json-policy#runtime-errors
    @assumed
    # Assumed: the page's "HTTP status" column repeats "ExecutionFailed" instead of a number; 500 is what the JSONtoXML page gives for the same five faults
    Scenario: The faults answer with status 500
      Given this policy XML:
        """
        <XMLToJSON name="XML-to-JSON-1">
          <Options/>
        </XMLToJSON>
        """
      And the backend responds with the body:
        """
        <order><id>7</order>
        """
      And a proxy "x2j" with base path "/x2j" that runs "" on the request and "XML-to-JSON-1" on the response
      And the inline bundle is deployed to "test"
      When I send GET /x2j
      Then the response status is 500

  Rule: Fault variables

    Background:
      Given this policy XML:
        """
        <AssignMessage name="AM-SourceUnavailableMessage">
          <Set>
            <Payload contentType="text/plain">source unavailable: {fault.name}</Payload>
          </Set>
        </AssignMessage>
        """
      And this policy XML:
        """
        <AssignMessage name="AM-BadXML">
          <Set>
            <Payload contentType="text/plain">bad xml: {fault.name} {xmltojson.XMLtoJSON-1.failed}</Payload>
          </Set>
        </AssignMessage>
        """
      And a proxy "x2j" with base path "/x2j" that runs "XMLtoJSON-1" on the request
      And this proxy endpoint XML:
        """
        <ProxyEndpoint name="default">
          <FaultRules>
            <FaultRule name="XML to JSON Faults">
              <Step>
                <Name>AM-SourceUnavailableMessage</Name>
                <Condition>(fault.name Matches "SourceUnavailable") </Condition>
              </Step>
              <Step>
                <Name>AM-BadXML</Name>
                <Condition>(fault.name = "ExecutionFailed")</Condition>
              </Step>
              <Condition>(xmltojson.XMLtoJSON-1.failed = true) </Condition>
            </FaultRule>
          </FaultRules>
          <PreFlow name="PreFlow">
            <Request>
              <Step>
                <Name>XMLtoJSON-1</Name>
              </Step>
            </Request>
          </PreFlow>
          <HTTPProxyConnection>
            <BasePath>/x2j</BasePath>
          </HTTPProxyConnection>
          <RouteRule name="default">
            <TargetEndpoint>default</TargetEndpoint>
          </RouteRule>
        </ProxyEndpoint>
        """

    # Apigee: reference/policies/xml-json-policy#fault-variables
    # Apigee: reference/policies/xml-json-policy#example-fault-rule
    Scenario: The documented fault rule sees xmltojson.XMLtoJSON-1.failed and fault.name ExecutionFailed
      Given this policy XML:
        """
        <XMLToJSON name="XMLtoJSON-1">
          <Options/>
        </XMLToJSON>
        """
      And the inline bundle is deployed to "test"
      And the request header "Content-Type" is "application/xml"
      When I send POST /x2j with body:
        """
        <order><id>7</order>
        """
      Then the response body is "bad xml: ExecutionFailed true"

    # Apigee: reference/policies/xml-json-policy#fault-variables
    # Apigee: reference/policies/xml-json-policy#example-fault-rule
    Scenario: The documented fault rule sees fault.name SourceUnavailable
      Given this policy XML:
        """
        <XMLToJSON name="XMLtoJSON-1">
          <Source>xyz</Source>
          <Options/>
        </XMLToJSON>
        """
      And the inline bundle is deployed to "test"
      When I send GET /x2j
      Then the response body is "source unavailable: SourceUnavailable"

  Rule: Gateway tooling

    @gateway-only
    Scenario: The conversion is the same from the YAML form of the bundle
      Given this policy XML:
        """
        <XMLToJSON name="XML-to-JSON-1">
          <Options>
            <RecognizeNumber>true</RecognizeNumber>
            <NamespaceBlockName>#namespaces</NamespaceBlockName>
            <DefaultNamespaceNodeName>&amp;</DefaultNamespaceNodeName>
            <NamespaceSeparator>***</NamespaceSeparator>
            <TreatAsArray>
              <Path unwrap="true">a/ns1***b</Path>
            </TreatAsArray>
          </Options>
        </XMLToJSON>
        """
      And the backend responds with the body:
        """
        <a xmlns="http://ns.com" xmlns:ns1="http://ns1.com"><ns1:b>7</ns1:b></a>
        """
      And a proxy "x2j" with base path "/x2j" that runs "" on the request and "XML-to-JSON-1" on the response
      And the inline bundle is converted to YAML and deployed to "test"
      When I send GET /x2j
      Then the response body is:
        """
        {"a":[7]}
        """

    @gateway-only
    Scenario: migrate-check reports a fully configured XMLToJSON as supported
      Given this policy XML:
        """
        <XMLToJSON async="false" continueOnError="false" enabled="true" name="XML-to-JSON-1">
            <DisplayName>XML to JSON 1</DisplayName>
            <Source>response</Source>
            <OutputVariable>response</OutputVariable>
            <Options>
                <RecognizeNumber>true</RecognizeNumber>
                <RecognizeBoolean>true</RecognizeBoolean>
                <RecognizeNull>true</RecognizeNull>
                <NullValue>NULL</NullValue>
                <NamespaceBlockName>#namespaces</NamespaceBlockName>
                <DefaultNamespaceNodeName>&amp;</DefaultNamespaceNodeName>
                <NamespaceSeparator>***</NamespaceSeparator>
                <TextAlwaysAsProperty>true</TextAlwaysAsProperty>
                <TextNodeName>TEXT</TextNodeName>
                <AttributeBlockName>FOO_BLOCK</AttributeBlockName>
                <AttributePrefix>BAR_</AttributePrefix>
                <OutputPrefix>PREFIX_</OutputPrefix>
                <OutputSuffix>_SUFFIX</OutputSuffix>
                <StripLevels>2</StripLevels>
                <TreatAsArray>
                    <Path unwrap="true">teachers/teacher/studentnames/name</Path>
                </TreatAsArray>
            </Options>
        </XMLToJSON>
        """
      And a proxy "x2j" with base path "/x2j" that runs "" on the request and "XML-to-JSON-1" on the response
      When I run migrate-check on the inline bundle
      Then the migration report lists "XML-to-JSON-1" as "supported"

    @gateway-only
    Scenario: migrate-check names an option the gateway does not know
      Given this policy XML:
        """
        <XMLToJSON name="XML-to-JSON-1">
          <Options>
            <Indent>true</Indent>
          </Options>
        </XMLToJSON>
        """
      And a proxy "x2j" with base path "/x2j" that runs "" on the request and "XML-to-JSON-1" on the response
      When I run migrate-check on the inline bundle
      Then the migration report lists "XML-to-JSON-1" as "partially supported"
      And the migration report mentions "Indent"
