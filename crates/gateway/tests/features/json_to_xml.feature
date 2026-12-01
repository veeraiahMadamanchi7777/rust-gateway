# Apigee: reference/policies/json-xml-policy
Feature: JSONToXML converts a JSON message to XML
  Every expected value comes from the JSONtoXML policy reference. The page
  shows its XML results on several indented lines and without the XML
  declaration; the scenarios that repeat a documented example therefore add
  <Indent>true</Indent> and <OmitXmlDeclaration>true</OmitXmlDeclaration> to
  the documented options, so that the body can be compared exactly as shown.
  Unless a scenario says otherwise, the policy runs on the response and has
  no <Source>, so it converts the backend's answer.

  Background:
    Given the backend responds with the header "Content-Type" set to "application/json"

  Rule: Source and OutputVariable

    # Apigee: reference/policies/json-xml-policy#converting-a-request
    # Apigee: reference/policies/json-xml-policy#outputvariable
    Scenario: The documented sample converts the request the backend receives
      Given this policy XML:
        """
        <JSONToXML name="jsontoxml">
            <Source>request</Source>
            <OutputVariable>request</OutputVariable>
        </JSONToXML>
        """
      And a proxy "j2x" with base path "/j2x" that runs "jsontoxml" on the request
      And the inline bundle is deployed to "test"
      And the request header "Content-Type" is "application/json"
      When I send POST /j2x with body:
        """
        {"order": {"id": "7", "item": "tea"}}
        """
      Then the response status is 200
      And the backend received a request with header "Content-Type" equal to "text/xml;charset=UTF-8"
      And the backend received a request with the body:
        """
        <?xml version="1.0" encoding="UTF-8"?><order><id>7</id><item>tea</item></order>
        """

    # Apigee: reference/policies/json-xml-policy#source
    Scenario: Without a Source the policy converts the request in a request flow
      Given this policy XML:
        """
        <JSONToXML name="JSON-to-XML-1">
          <Options>
            <OmitXmlDeclaration>true</OmitXmlDeclaration>
          </Options>
        </JSONToXML>
        """
      And a proxy "j2x" with base path "/j2x" that runs "JSON-to-XML-1" on the request
      And the inline bundle is deployed to "test"
      And the request header "Content-Type" is "application/json"
      When I send POST /j2x with body:
        """
        {"order": {"id": "7"}}
        """
      Then the backend received a request with the body:
        """
        <order><id>7</id></order>
        """

    # Apigee: reference/policies/json-xml-policy#source
    # Apigee: reference/policies/json-xml-policy#outputvariable
    Scenario: Without a Source the policy converts the response in a response flow and sets its Content-Type
      Given this policy XML:
        """
        <JSONToXML name="JSON-to-XML-1">
          <Options>
            <OmitXmlDeclaration>true</OmitXmlDeclaration>
          </Options>
        </JSONToXML>
        """
      And the backend responds with the body:
        """
        {"order": {"id": "7"}}
        """
      And a proxy "j2x" with base path "/j2x" that runs "" on the request and "JSON-to-XML-1" on the response
      And the inline bundle is deployed to "test"
      When I send GET /j2x
      Then the response status is 200
      And the response header "Content-Type" is "text/xml;charset=UTF-8"
      And the response body is "<order><id>7</id></order>"

    # Apigee: reference/policies/json-xml-policy#source
    Scenario: A message whose Content-Type is not application/json is skipped
      Given this policy XML:
        """
        <JSONToXML name="JSON-to-XML-1"/>
        """
      And the backend responds with the header "Content-Type" set to "text/plain"
      And the backend responds with the body:
        """
        {"order": {"id": "7"}}
        """
      And a proxy "j2x" with base path "/j2x" that runs "" on the request and "JSON-to-XML-1" on the response
      And the inline bundle is deployed to "test"
      When I send GET /j2x
      Then the response status is 200
      And the response header "Content-Type" is "text/plain"
      And the response body is '{"order": {"id": "7"}}'

    # Apigee: reference/policies/json-xml-policy#source
    @assumed
    # Assumed: the page names application/json only; a charset parameter after it still counts as application/json
    Scenario: A Content-Type of application/json with a charset is converted
      Given this policy XML:
        """
        <JSONToXML name="JSON-to-XML-1">
          <Options>
            <OmitXmlDeclaration>true</OmitXmlDeclaration>
          </Options>
        </JSONToXML>
        """
      And the backend responds with the header "Content-Type" set to "application/json; charset=utf-8"
      And the backend responds with the body:
        """
        {"order": {"id": "7"}}
        """
      And a proxy "j2x" with base path "/j2x" that runs "" on the request and "JSON-to-XML-1" on the response
      And the inline bundle is deployed to "test"
      When I send GET /j2x
      Then the response body is "<order><id>7</id></order>"

    # Apigee: reference/policies/json-xml-policy#outputvariable
    # Apigee: reference/policies/json-xml-policy#runtime-errors
    Scenario: A string variable is converted into the string OutputVariable
      Given this policy XML:
        """
        <AssignMessage name="AM-Json">
          <AssignVariable>
            <Name>json.text</Name>
            <Value>{"order": {"id": "7"}}</Value>
          </AssignVariable>
        </AssignMessage>
        """
      And this policy XML:
        """
        <JSONToXML name="JSON-to-XML-1">
          <Source>json.text</Source>
          <OutputVariable>xml.text</OutputVariable>
          <Options>
            <OmitXmlDeclaration>true</OmitXmlDeclaration>
          </Options>
        </JSONToXML>
        """
      And this policy XML:
        """
        <AssignMessage name="AM-Show">
          <Set>
            <Payload contentType="text/plain">{xml.text}</Payload>
          </Set>
        </AssignMessage>
        """
      And a proxy "j2x" with base path "/j2x" that runs "" on the request and "AM-Json, JSON-to-XML-1, AM-Show" on the response
      And the inline bundle is deployed to "test"
      When I send GET /j2x
      Then the response body is "<order><id>7</id></order>"

    # Apigee: reference/policies/json-xml-policy#outputvariable
    @assumed
    # Assumed: the page says the output is "usually" the source and does not describe an OutputVariable that does not exist yet; a new message is created and the source is left as it was
    Scenario: An OutputVariable that does not exist yet becomes a new message
      Given this policy XML:
        """
        <JSONToXML name="JSON-to-XML-1">
          <Source>response</Source>
          <OutputVariable>converted</OutputVariable>
          <Options>
            <OmitXmlDeclaration>true</OmitXmlDeclaration>
          </Options>
        </JSONToXML>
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
        {"order": {"id": "7"}}
        """
      And a proxy "j2x" with base path "/j2x" that runs "" on the request and "JSON-to-XML-1, AM-Show" on the response
      And the inline bundle is deployed to "test"
      When I send GET /j2x
      Then the response body is '{"order": {"id": "7"}}'
      And the response header "X-Converted" is "<order><id>7</id></order>"
      And the response header "X-Converted-Type" is "text/xml;charset=UTF-8"

  Rule: OmitXmlDeclaration

    # Apigee: reference/policies/json-xml-policy#omitxmldeclaration
    Scenario: By default the output starts with the XML declaration
      Given this policy XML:
        """
        <JSONToXML name="JSON-to-XML-1"/>
        """
      And the backend responds with the body:
        """
        {"order": {"id": "7"}}
        """
      And a proxy "j2x" with base path "/j2x" that runs "" on the request and "JSON-to-XML-1" on the response
      And the inline bundle is deployed to "test"
      When I send GET /j2x
      Then the response body contains '<?xml version="1.0" encoding="UTF-8"?>'
      And the response body contains "<order><id>7</id></order>"

    # Apigee: reference/policies/json-xml-policy#omitxmldeclaration
    Scenario: OmitXmlDeclaration false keeps the XML declaration
      Given this policy XML:
        """
        <JSONToXML name="JSON-to-XML-1">
          <Options>
            <OmitXmlDeclaration>false</OmitXmlDeclaration>
          </Options>
        </JSONToXML>
        """
      And the backend responds with the body:
        """
        {"order": {"id": "7"}}
        """
      And a proxy "j2x" with base path "/j2x" that runs "" on the request and "JSON-to-XML-1" on the response
      And the inline bundle is deployed to "test"
      When I send GET /j2x
      Then the response body contains '<?xml version="1.0" encoding="UTF-8"?>'

    # Apigee: reference/policies/json-xml-policy#omitxmldeclaration
    Scenario: OmitXmlDeclaration true leaves the XML declaration out
      Given this policy XML:
        """
        <JSONToXML name="JSON-to-XML-1">
          <Options>
            <OmitXmlDeclaration>true</OmitXmlDeclaration>
          </Options>
        </JSONToXML>
        """
      And the backend responds with the body:
        """
        {"order": {"id": "7"}}
        """
      And a proxy "j2x" with base path "/j2x" that runs "" on the request and "JSON-to-XML-1" on the response
      And the inline bundle is deployed to "test"
      When I send GET /j2x
      Then the response body is "<order><id>7</id></order>"

  Rule: NamespaceBlockName, DefaultNamespaceNodeName and NamespaceSeparator

    # Apigee: reference/policies/json-xml-policy#namespace
    Scenario: The documented namespace example
      Given this policy XML:
        """
        <JSONToXML name="JSON-to-XML-1">
          <Options>
            <OmitXmlDeclaration>true</OmitXmlDeclaration>
            <Indent>true</Indent>
            <NamespaceBlockName>#namespaces</NamespaceBlockName>
            <DefaultNamespaceNodeName>$default</DefaultNamespaceNodeName>
            <NamespaceSeparator>:</NamespaceSeparator>
          </Options>
        </JSONToXML>
        """
      And the backend responds with the body:
        """
        {
           "population": {
               "#namespaces": {
                   "$default": "http://www.w3.org/1999/people",
                   "exp": "http://www.w3.org/1999/explorers"
               },
               "person": "John Smith",
               "exp:person": "Pedro Cabral"
           }
        }
        """
      And a proxy "j2x" with base path "/j2x" that runs "" on the request and "JSON-to-XML-1" on the response
      And the inline bundle is deployed to "test"
      When I send GET /j2x
      Then the response body is:
        """
        <population xmlns="http://www.w3.org/1999/people" xmlns:exp="http://www.w3.org/1999/explorers">
          <person>John Smith</person>
          <exp:person>Pedro Cabral</exp:person>
        </population>
        """

    # Apigee: reference/policies/json-xml-policy#namespace
    @assumed
    # Assumed: the page gives one example, with ":" as the separator; another separator in the JSON names is written as the ":" XML needs, and another default node name marks the default namespace
    Scenario: Other names for the namespace block, the default node and the separator
      Given this policy XML:
        """
        <JSONToXML name="JSON-to-XML-1">
          <Options>
            <OmitXmlDeclaration>true</OmitXmlDeclaration>
            <NamespaceBlockName>xmlns</NamespaceBlockName>
            <DefaultNamespaceNodeName>base</DefaultNamespaceNodeName>
            <NamespaceSeparator>__</NamespaceSeparator>
          </Options>
        </JSONToXML>
        """
      And the backend responds with the body:
        """
        {"population": {"xmlns": {"base": "urn:people", "exp": "urn:explorers"}, "exp__person": "Pedro Cabral"}}
        """
      And a proxy "j2x" with base path "/j2x" that runs "" on the request and "JSON-to-XML-1" on the response
      And the inline bundle is deployed to "test"
      When I send GET /j2x
      Then the response body is '<population xmlns="urn:people" xmlns:exp="urn:explorers"><exp:person>Pedro Cabral</exp:person></population>'

  Rule: ObjectRootElementName

    # Apigee: reference/policies/json-xml-policy#optionsobjectrootelementname
    @assumed
    # Assumed: the page indents this one example by three spaces; the gateway indents by two, as the page's other examples do
    Scenario: The documented ObjectRootElementName example
      Given this policy XML:
        """
        <JSONToXML name="JSON-to-XML-1">
          <Options>
            <OmitXmlDeclaration>true</OmitXmlDeclaration>
            <Indent>true</Indent>
            <ObjectRootElementName>Root</ObjectRootElementName>
          </Options>
        </JSONToXML>
        """
      And the backend responds with the body:
        """
        {
          "abc": "123",
          "efg": "234"
        }
        """
      And a proxy "j2x" with base path "/j2x" that runs "" on the request and "JSON-to-XML-1" on the response
      And the inline bundle is deployed to "test"
      When I send GET /j2x
      Then the response body is:
        """
        <Root>
          <abc>123</abc>
          <efg>234</efg>
        </Root>
        """

    # Apigee: reference/policies/json-xml-policy#optionsobjectrootelementname
    Scenario: Another ObjectRootElementName names the root element
      Given this policy XML:
        """
        <JSONToXML name="JSON-to-XML-1">
          <Options>
            <OmitXmlDeclaration>true</OmitXmlDeclaration>
            <ObjectRootElementName>Data</ObjectRootElementName>
          </Options>
        </JSONToXML>
        """
      And the backend responds with the body:
        """
        {"abc": "123", "efg": "234"}
        """
      And a proxy "j2x" with base path "/j2x" that runs "" on the request and "JSON-to-XML-1" on the response
      And the inline bundle is deployed to "test"
      When I send GET /j2x
      Then the response body is "<Data><abc>123</abc><efg>234</efg></Data>"

    # Apigee: reference/policies/json-xml-policy#elements
    @assumed
    # Assumed: the page states no default for ObjectRootElementName; "Root" is the value its element reference shows
    Scenario: Without ObjectRootElementName the root element is Root
      Given this policy XML:
        """
        <JSONToXML name="JSON-to-XML-1">
          <Options>
            <OmitXmlDeclaration>true</OmitXmlDeclaration>
          </Options>
        </JSONToXML>
        """
      And the backend responds with the body:
        """
        {"abc": "123", "efg": "234"}
        """
      And a proxy "j2x" with base path "/j2x" that runs "" on the request and "JSON-to-XML-1" on the response
      And the inline bundle is deployed to "test"
      When I send GET /j2x
      Then the response body is "<Root><abc>123</abc><efg>234</efg></Root>"

  Rule: AttributeBlockName and AttributePrefix

    # Apigee: reference/policies/json-xml-policy#attributes
    # The page's JSON has a comma after "explorer" that JSON does not allow; it is left out here.
    Scenario: The documented AttributeBlockName example
      Given this policy XML:
        """
        <JSONToXML name="JSON-to-XML-1">
          <Options>
            <OmitXmlDeclaration>true</OmitXmlDeclaration>
            <Indent>true</Indent>
            <AttributeBlockName>#attrs</AttributeBlockName>
          </Options>
        </JSONToXML>
        """
      And the backend responds with the body:
        """
        {
            "person" : {
                "#attrs" : {
                    "firstName" : "John",
                    "lastName" : "Smith"
                },
                "occupation" : "explorer"
            }
        }
        """
      And a proxy "j2x" with base path "/j2x" that runs "" on the request and "JSON-to-XML-1" on the response
      And the inline bundle is deployed to "test"
      When I send GET /j2x
      Then the response body is:
        """
        <person firstName="John" lastName="Smith">
          <occupation>explorer</occupation>
        </person>
        """

    # Apigee: reference/policies/json-xml-policy#attributes
    # The page's JSON lacks a comma after "Smith" and has one too many after "explorer"; both are corrected here.
    Scenario: The documented AttributePrefix example
      Given this policy XML:
        """
        <JSONToXML name="JSON-to-XML-1">
          <Options>
            <OmitXmlDeclaration>true</OmitXmlDeclaration>
            <Indent>true</Indent>
            <AttributePrefix>@</AttributePrefix>
          </Options>
        </JSONToXML>
        """
      And the backend responds with the body:
        """
        {
        "person" : {
           "@firstName" : "John",
           "@lastName" : "Smith",
           "occupation" : "explorer"

         }
        }
        """
      And a proxy "j2x" with base path "/j2x" that runs "" on the request and "JSON-to-XML-1" on the response
      And the inline bundle is deployed to "test"
      When I send GET /j2x
      Then the response body is:
        """
        <person firstName="John" lastName="Smith">
          <occupation>explorer</occupation>
        </person>
        """

    # Apigee: reference/policies/json-xml-policy#attributes
    Scenario: Another AttributeBlockName and AttributePrefix
      Given this policy XML:
        """
        <JSONToXML name="JSON-to-XML-1">
          <Options>
            <OmitXmlDeclaration>true</OmitXmlDeclaration>
            <AttributeBlockName>attributes</AttributeBlockName>
            <AttributePrefix>-</AttributePrefix>
          </Options>
        </JSONToXML>
        """
      And the backend responds with the body:
        """
        {"person": {"attributes": {"firstName": "John"}, "-lastName": "Smith", "occupation": "explorer"}}
        """
      And a proxy "j2x" with base path "/j2x" that runs "" on the request and "JSON-to-XML-1" on the response
      And the inline bundle is deployed to "test"
      When I send GET /j2x
      Then the response body is '<person firstName="John" lastName="Smith"><occupation>explorer</occupation></person>'

  Rule: ArrayRootElementName and ArrayItemElementName

    # Apigee: reference/policies/json-xml-policy#array
    Scenario: The documented array example
      Given this policy XML:
        """
        <JSONToXML name="JSON-to-XML-1">
          <Options>
            <OmitXmlDeclaration>true</OmitXmlDeclaration>
            <Indent>true</Indent>
            <ArrayRootElementName>Array</ArrayRootElementName>
            <ArrayItemElementName>Item</ArrayItemElementName>
          </Options>
        </JSONToXML>
        """
      And the backend responds with the body:
        """
        [
        "John Cabot",
        {
         "explorer": "Pedro Cabral"
        },
        "John Smith"
        ]
        """
      And a proxy "j2x" with base path "/j2x" that runs "" on the request and "JSON-to-XML-1" on the response
      And the inline bundle is deployed to "test"
      When I send GET /j2x
      Then the response body is:
        """
        <Array>
          <Item>John Cabot</Item>
          <Item>
            <explorer>Pedro Cabral</explorer>
          </Item>
          <Item>John Smith</Item>
        </Array>
        """

    # Apigee: reference/policies/json-xml-policy#array
    Scenario: Other array element names
      Given this policy XML:
        """
        <JSONToXML name="JSON-to-XML-1">
          <Options>
            <OmitXmlDeclaration>true</OmitXmlDeclaration>
            <ArrayRootElementName>Explorers</ArrayRootElementName>
            <ArrayItemElementName>Explorer</ArrayItemElementName>
          </Options>
        </JSONToXML>
        """
      And the backend responds with the body:
        """
        ["John Cabot", "John Smith"]
        """
      And a proxy "j2x" with base path "/j2x" that runs "" on the request and "JSON-to-XML-1" on the response
      And the inline bundle is deployed to "test"
      When I send GET /j2x
      Then the response body is "<Explorers><Explorer>John Cabot</Explorer><Explorer>John Smith</Explorer></Explorers>"

    # Apigee: reference/policies/json-xml-policy#elements
    @assumed
    # Assumed: the page states no default for the array names; "Array" and "Item" are the values its element reference shows
    Scenario: Without the array options the elements are Array and Item
      Given this policy XML:
        """
        <JSONToXML name="JSON-to-XML-1">
          <Options>
            <OmitXmlDeclaration>true</OmitXmlDeclaration>
          </Options>
        </JSONToXML>
        """
      And the backend responds with the body:
        """
        ["John Cabot", "John Smith"]
        """
      And a proxy "j2x" with base path "/j2x" that runs "" on the request and "JSON-to-XML-1" on the response
      And the inline bundle is deployed to "test"
      When I send GET /j2x
      Then the response body is "<Array><Item>John Cabot</Item><Item>John Smith</Item></Array>"

  Rule: Indent

    # Apigee: reference/policies/json-xml-policy#indentoption
    Scenario: By default the output is not indented (the documented example)
      Given this policy XML:
        """
        <JSONToXML name="JSON-to-XML-1">
          <Options>
            <OmitXmlDeclaration>true</OmitXmlDeclaration>
          </Options>
        </JSONToXML>
        """
      And the backend responds with the body:
        """
        {"n": [1, 2, 3] }
        """
      And a proxy "j2x" with base path "/j2x" that runs "" on the request and "JSON-to-XML-1" on the response
      And the inline bundle is deployed to "test"
      When I send GET /j2x
      Then the response body is "<Array><n>1</n><n>2</n><n>3</n></Array>"

    # Apigee: reference/policies/json-xml-policy#indentoption
    Scenario: Indent false does not indent
      Given this policy XML:
        """
        <JSONToXML name="JSON-to-XML-1">
          <Options>
            <OmitXmlDeclaration>true</OmitXmlDeclaration>
            <Indent>false</Indent>
          </Options>
        </JSONToXML>
        """
      And the backend responds with the body:
        """
        {"n": [1, 2, 3] }
        """
      And a proxy "j2x" with base path "/j2x" that runs "" on the request and "JSON-to-XML-1" on the response
      And the inline bundle is deployed to "test"
      When I send GET /j2x
      Then the response body is "<Array><n>1</n><n>2</n><n>3</n></Array>"

    # Apigee: reference/policies/json-xml-policy#indentoption
    @assumed
    # Assumed: the page shows the whole indented block two spaces to the right; the gateway starts the root element at the first column and indents each level by two spaces
    Scenario: Indent true puts each element on its own line (the documented example)
      Given this policy XML:
        """
        <JSONToXML name="JSON-to-XML-1">
          <Options>
            <OmitXmlDeclaration>true</OmitXmlDeclaration>
            <Indent>true</Indent>
          </Options>
        </JSONToXML>
        """
      And the backend responds with the body:
        """
        {"n": [1, 2, 3] }
        """
      And a proxy "j2x" with base path "/j2x" that runs "" on the request and "JSON-to-XML-1" on the response
      And the inline bundle is deployed to "test"
      When I send GET /j2x
      Then the response body is:
        """
        <Array>
          <n>1</n>
          <n>2</n>
          <n>3</n>
        </Array>
        """

  Rule: TextNodeName

    # Apigee: reference/policies/json-xml-policy#textnodename
    @assumed
    # Assumed: the page's result has the text where its converter met the property (after firstName) although its JSON lists "age" last; the gateway keeps the order of the JSON, so "age" is listed second here to give the documented result
    Scenario: The documented TextNodeName example
      Given this policy XML:
        """
        <JSONToXML name="JSON-to-XML-1">
          <Options>
            <OmitXmlDeclaration>true</OmitXmlDeclaration>
            <Indent>true</Indent>
            <TextNodeName>age</TextNodeName>
          </Options>
        </JSONToXML>
        """
      And the backend responds with the body:
        """
        {
            "person": {
                "firstName": "John",
                "age": 25,
                "lastName": "Smith"
            }
        }
        """
      And a proxy "j2x" with base path "/j2x" that runs "" on the request and "JSON-to-XML-1" on the response
      And the inline bundle is deployed to "test"
      When I send GET /j2x
      Then the response body is:
        """
        <person>
          <firstName>John</firstName>25<lastName>Smith</lastName>
        </person>
        """

    # Apigee: reference/policies/json-xml-policy#textnodename
    @assumed
    # Assumed: as above, "age" is listed second so that the elements come out in the documented order
    Scenario: Without TextNodeName the property stays an element (the documented example)
      Given this policy XML:
        """
        <JSONToXML name="JSON-to-XML-1">
          <Options>
            <OmitXmlDeclaration>true</OmitXmlDeclaration>
            <Indent>true</Indent>
          </Options>
        </JSONToXML>
        """
      And the backend responds with the body:
        """
        {
            "person": {
                "firstName": "John",
                "age": 25,
                "lastName": "Smith"
            }
        }
        """
      And a proxy "j2x" with base path "/j2x" that runs "" on the request and "JSON-to-XML-1" on the response
      And the inline bundle is deployed to "test"
      When I send GET /j2x
      Then the response body is:
        """
        <person>
          <firstName>John</firstName>
          <age>25</age>
          <lastName>Smith</lastName>
        </person>
        """

  Rule: NullValue

    # Apigee: reference/policies/json-xml-policy#nullvalue
    Scenario: The documented NullValue example gives an empty element
      Given this policy XML:
        """
        <JSONToXML name="JSON-to-XML-1">
          <Options>
            <OmitXmlDeclaration>true</OmitXmlDeclaration>
            <NullValue>I_AM_NULL</NullValue>
          </Options>
        </JSONToXML>
        """
      And the backend responds with the body:
        """
        {"person" : "I_AM_NULL"}
        """
      And a proxy "j2x" with base path "/j2x" that runs "" on the request and "JSON-to-XML-1" on the response
      And the inline bundle is deployed to "test"
      When I send GET /j2x
      Then the response body is "<person></person>"

    # Apigee: reference/policies/json-xml-policy#nullvalue
    Scenario: Without NullValue the documented payload keeps its text
      Given this policy XML:
        """
        <JSONToXML name="JSON-to-XML-1">
          <Options>
            <OmitXmlDeclaration>true</OmitXmlDeclaration>
          </Options>
        </JSONToXML>
        """
      And the backend responds with the body:
        """
        {"person" : "I_AM_NULL"}
        """
      And a proxy "j2x" with base path "/j2x" that runs "" on the request and "JSON-to-XML-1" on the response
      And the inline bundle is deployed to "test"
      When I send GET /j2x
      Then the response body is "<person>I_AM_NULL</person>"

    # Apigee: reference/policies/json-xml-policy#nullvalue
    Scenario: A NullValue other than the text keeps the text
      Given this policy XML:
        """
        <JSONToXML name="JSON-to-XML-1">
          <Options>
            <OmitXmlDeclaration>true</OmitXmlDeclaration>
            <NullValue>NIL</NullValue>
          </Options>
        </JSONToXML>
        """
      And the backend responds with the body:
        """
        {"person" : "I_AM_NULL"}
        """
      And a proxy "j2x" with base path "/j2x" that runs "" on the request and "JSON-to-XML-1" on the response
      And the inline bundle is deployed to "test"
      When I send GET /j2x
      Then the response body is "<person>I_AM_NULL</person>"

    # Apigee: reference/policies/json-xml-policy#nullvalue
    Scenario: By default the null value is NULL
      Given this policy XML:
        """
        <JSONToXML name="JSON-to-XML-1">
          <Options>
            <OmitXmlDeclaration>true</OmitXmlDeclaration>
          </Options>
        </JSONToXML>
        """
      And the backend responds with the body:
        """
        {"person" : "NULL"}
        """
      And a proxy "j2x" with base path "/j2x" that runs "" on the request and "JSON-to-XML-1" on the response
      And the inline bundle is deployed to "test"
      When I send GET /j2x
      Then the response body is "<person></person>"

    # Apigee: reference/policies/json-xml-policy#nullvalue
    @assumed
    # Assumed: the page speaks of the text that "indicates a null value" only; a JSON null gives an empty element too
    Scenario: A JSON null gives an empty element
      Given this policy XML:
        """
        <JSONToXML name="JSON-to-XML-1">
          <Options>
            <OmitXmlDeclaration>true</OmitXmlDeclaration>
          </Options>
        </JSONToXML>
        """
      And the backend responds with the body:
        """
        {"person" : null}
        """
      And a proxy "j2x" with base path "/j2x" that runs "" on the request and "JSON-to-XML-1" on the response
      And the inline bundle is deployed to "test"
      When I send GET /j2x
      Then the response body is "<person></person>"

  Rule: InvalidCharsReplacement

    # Apigee: reference/policies/json-xml-policy#invalidcharsreplacement
    # The page's result ends with "<First_Name>", without the slash of an end tag; the gateway writes the end tag.
    Scenario: The documented InvalidCharsReplacement example
      Given this policy XML:
        """
        <JSONToXML name="JSON-to-XML-1">
          <Options>
            <OmitXmlDeclaration>true</OmitXmlDeclaration>
            <InvalidCharsReplacement>_</InvalidCharsReplacement>
          </Options>
        </JSONToXML>
        """
      And the backend responds with the body:
        """
        {
            "First%%%Name": "John"
        }
        """
      And a proxy "j2x" with base path "/j2x" that runs "" on the request and "JSON-to-XML-1" on the response
      And the inline bundle is deployed to "test"
      When I send GET /j2x
      Then the response body is "<First_Name>John</First_Name>"

    # Apigee: reference/policies/json-xml-policy#invalidcharsreplacement
    Scenario: Another replacement string
      Given this policy XML:
        """
        <JSONToXML name="JSON-to-XML-1">
          <Options>
            <OmitXmlDeclaration>true</OmitXmlDeclaration>
            <InvalidCharsReplacement>-x-</InvalidCharsReplacement>
          </Options>
        </JSONToXML>
        """
      And the backend responds with the body:
        """
        {"First%%%Name": "John"}
        """
      And a proxy "j2x" with base path "/j2x" that runs "" on the request and "JSON-to-XML-1" on the response
      And the inline bundle is deployed to "test"
      When I send GET /j2x
      Then the response body is "<First-x-Name>John</First-x-Name>"

    # Apigee: reference/policies/json-xml-policy#invalidcharsreplacement
    @assumed
    # Assumed: the page states no default; without the option a name is written as the JSON has it
    Scenario: Without InvalidCharsReplacement the name is not changed
      Given this policy XML:
        """
        <JSONToXML name="JSON-to-XML-1">
          <Options>
            <OmitXmlDeclaration>true</OmitXmlDeclaration>
          </Options>
        </JSONToXML>
        """
      And the backend responds with the body:
        """
        {"First%%%Name": "John"}
        """
      And a proxy "j2x" with base path "/j2x" that runs "" on the request and "JSON-to-XML-1" on the response
      And the inline bundle is deployed to "test"
      When I send GET /j2x
      Then the response body is "<First%%%Name>John</First%%%Name>"

  Rule: Runtime errors

    # Apigee: reference/policies/json-xml-policy#runtime-errors
    Scenario: An empty JSON payload raises ExecutionFailed
      Given this policy XML:
        """
        <JSONToXML name="JSON-to-XML-1"/>
        """
      And a proxy "j2x" with base path "/j2x" that runs "" on the request and "JSON-to-XML-1" on the response
      And the inline bundle is deployed to "test"
      When I send GET /j2x
      Then the response status is 500
      And the fault code is "steps.jsontoxml.ExecutionFailed"

    # Apigee: reference/policies/json-xml-policy#runtime-errors
    Scenario: A malformed JSON payload raises ExecutionFailed
      Given this policy XML:
        """
        <JSONToXML name="JSON-to-XML-1"/>
        """
      And the backend responds with the body:
        """
        {"order": {"id": "7"
        """
      And a proxy "j2x" with base path "/j2x" that runs "" on the request and "JSON-to-XML-1" on the response
      And the inline bundle is deployed to "test"
      When I send GET /j2x
      Then the response status is 500
      And the fault code is "steps.jsontoxml.ExecutionFailed"
      And the fault name is "ExecutionFailed"

    # Apigee: reference/policies/json-xml-policy#runtime-errors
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
        <JSONToXML name="JSON-to-XML-1">
          <Source>response</Source>
          <OutputVariable>converted</OutputVariable>
        </JSONToXML>
        """
      And the backend responds with the body:
        """
        {"order": {"id": "7"}}
        """
      And a proxy "j2x" with base path "/j2x" that runs "" on the request and "AM-String, JSON-to-XML-1" on the response
      And the inline bundle is deployed to "test"
      When I send GET /j2x
      Then the response status is 500
      And the fault code is "steps.jsontoxml.InCompatibleTypes"

    # Apigee: reference/policies/json-xml-policy#runtime-errors
    Scenario: A string Source with a message OutputVariable raises InCompatibleTypes
      Given this policy XML:
        """
        <AssignMessage name="AM-Json">
          <AssignVariable>
            <Name>json.text</Name>
            <Value>{"order": {"id": "7"}}</Value>
          </AssignVariable>
        </AssignMessage>
        """
      And this policy XML:
        """
        <JSONToXML name="JSON-to-XML-1">
          <Source>json.text</Source>
          <OutputVariable>response</OutputVariable>
        </JSONToXML>
        """
      And a proxy "j2x" with base path "/j2x" that runs "" on the request and "AM-Json, JSON-to-XML-1" on the response
      And the inline bundle is deployed to "test"
      When I send GET /j2x
      Then the response status is 500
      And the fault code is "steps.jsontoxml.InCompatibleTypes"

    # Apigee: reference/policies/json-xml-policy#runtime-errors
    Scenario: A Source that is neither a message nor a string raises InvalidSourceType
      Given this policy XML:
        """
        <JSONToXML name="JSON-to-XML-1">
          <Source>response.status.code</Source>
          <OutputVariable>xml.text</OutputVariable>
        </JSONToXML>
        """
      And a proxy "j2x" with base path "/j2x" that runs "" on the request and "JSON-to-XML-1" on the response
      And the inline bundle is deployed to "test"
      When I send GET /j2x
      Then the response status is 500
      And the fault code is "steps.jsontoxml.InvalidSourceType"

    # Apigee: reference/policies/json-xml-policy#runtime-errors
    # Apigee: reference/policies/json-xml-policy#outputvariable
    Scenario: A string Source without an OutputVariable raises OutputVariableIsNotAvailable
      Given this policy XML:
        """
        <AssignMessage name="AM-Json">
          <AssignVariable>
            <Name>json.text</Name>
            <Value>{"order": {"id": "7"}}</Value>
          </AssignVariable>
        </AssignMessage>
        """
      And this policy XML:
        """
        <JSONToXML name="JSON-to-XML-1">
          <Source>json.text</Source>
        </JSONToXML>
        """
      And a proxy "j2x" with base path "/j2x" that runs "" on the request and "AM-Json, JSON-to-XML-1" on the response
      And the inline bundle is deployed to "test"
      When I send GET /j2x
      Then the response status is 500
      And the fault code is "steps.jsontoxml.OutputVariableIsNotAvailable"

    # Apigee: reference/policies/json-xml-policy#runtime-errors
    # Apigee: reference/policies/json-xml-policy#example-error-response
    # The example's errorcode reads "steps.json2xml.SourceUnavailable"; the runtime errors table, which is the
    # reference for fault codes, has "steps.jsontoxml.SourceUnavailable".
    Scenario: A Source that is not defined raises SourceUnavailable with the documented fault string
      Given this policy XML:
        """
        <JSONToXML name="JSON-to-XML-1">
          <Source>xyz</Source>
        </JSONToXML>
        """
      And a proxy "j2x" with base path "/j2x" that runs "JSON-to-XML-1" on the request
      And the inline bundle is deployed to "test"
      When I send GET /j2x
      Then the response status is 500
      And the fault code is "steps.jsontoxml.SourceUnavailable"
      And the fault string is "JSONToXML[JSON-to-XML-1]: Source xyz is not available"

    # Apigee: reference/policies/json-xml-policy#runtime-errors
    Scenario: The response as Source in a request flow is out of scope and raises SourceUnavailable
      Given this policy XML:
        """
        <JSONToXML name="JSON-to-XML-1">
          <Source>response</Source>
        </JSONToXML>
        """
      And a proxy "j2x" with base path "/j2x" that runs "JSON-to-XML-1" on the request
      And the inline bundle is deployed to "test"
      When I send GET /j2x
      Then the response status is 500
      And the fault code is "steps.jsontoxml.SourceUnavailable"
      And the backend received 0 requests

    # Apigee: reference/policies/json-xml-policy#deployment-errors
    # The page documents no deployment error ("None").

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
        <AssignMessage name="AM-BadJSON">
          <Set>
            <Payload contentType="text/plain">bad json: {fault.name} {jsontoxml.JSON-to-XML-1.failed}</Payload>
          </Set>
        </AssignMessage>
        """
      And a proxy "j2x" with base path "/j2x" that runs "JSON-to-XML-1" on the request
      And this proxy endpoint XML:
        """
        <ProxyEndpoint name="default">
          <FaultRules>
            <FaultRule name="JSON To XML Faults">
              <Step>
                <Name>AM-SourceUnavailableMessage</Name>
                <Condition>(fault.name Matches "SourceUnavailable") </Condition>
              </Step>
              <Step>
                <Name>AM-BadJSON</Name>
                <Condition>(fault.name = "ExecutionFailed")</Condition>
              </Step>
              <Condition>(jsontoxml.JSON-to-XML-1.failed = true) </Condition>
            </FaultRule>
          </FaultRules>
          <PreFlow name="PreFlow">
            <Request>
              <Step>
                <Name>JSON-to-XML-1</Name>
              </Step>
            </Request>
          </PreFlow>
          <HTTPProxyConnection>
            <BasePath>/j2x</BasePath>
          </HTTPProxyConnection>
          <RouteRule name="default">
            <TargetEndpoint>default</TargetEndpoint>
          </RouteRule>
        </ProxyEndpoint>
        """

    # Apigee: reference/policies/json-xml-policy#fault-variables
    # Apigee: reference/policies/json-xml-policy#example-fault-rule
    Scenario: The documented fault rule sees jsontoxml.JSON-to-XML-1.failed and fault.name ExecutionFailed
      Given this policy XML:
        """
        <JSONToXML name="JSON-to-XML-1"/>
        """
      And the inline bundle is deployed to "test"
      And the request header "Content-Type" is "application/json"
      When I send POST /j2x with body:
        """
        {"order":
        """
      Then the response status is 500
      And the response body is "bad json: ExecutionFailed true"

    # Apigee: reference/policies/json-xml-policy#fault-variables
    # Apigee: reference/policies/json-xml-policy#example-fault-rule
    Scenario: The documented fault rule sees fault.name SourceUnavailable
      Given this policy XML:
        """
        <JSONToXML name="JSON-to-XML-1">
          <Source>xyz</Source>
        </JSONToXML>
        """
      And the inline bundle is deployed to "test"
      When I send GET /j2x
      Then the response status is 500
      And the response body is "source unavailable: SourceUnavailable"

  Rule: Gateway tooling

    @gateway-only
    Scenario: The conversion is the same from the YAML form of the bundle
      Given this policy XML:
        """
        <JSONToXML name="JSON-to-XML-1">
          <Options>
            <OmitXmlDeclaration>true</OmitXmlDeclaration>
            <NamespaceBlockName>#namespaces</NamespaceBlockName>
            <DefaultNamespaceNodeName>$default</DefaultNamespaceNodeName>
            <NamespaceSeparator>:</NamespaceSeparator>
            <AttributePrefix>@</AttributePrefix>
          </Options>
        </JSONToXML>
        """
      And the backend responds with the body:
        """
        {"population": {"#namespaces": {"$default": "urn:people"}, "@year": 1500, "person": "John Smith"}}
        """
      And a proxy "j2x" with base path "/j2x" that runs "" on the request and "JSON-to-XML-1" on the response
      And the inline bundle is converted to YAML and deployed to "test"
      When I send GET /j2x
      Then the response body is '<population xmlns="urn:people" year="1500"><person>John Smith</person></population>'

    @gateway-only
    Scenario: migrate-check reports a fully configured JSONToXML as supported
      Given this policy XML:
        """
        <JSONToXML async="false" continueOnError="false" enabled="true" name="JSON-to-XML-1">
            <DisplayName>JSON to XML 1</DisplayName>
            <Source>request</Source>
            <OutputVariable>request</OutputVariable>
            <Options>
                <OmitXmlDeclaration>false</OmitXmlDeclaration>
                <DefaultNamespaceNodeName>$default</DefaultNamespaceNodeName>
                <NamespaceSeparator>:</NamespaceSeparator>
                <AttributeBlockName>#attrs</AttributeBlockName>
                <AttributePrefix>@</AttributePrefix>
                <ObjectRootElementName>Root</ObjectRootElementName>
                <ArrayRootElementName>Array</ArrayRootElementName>
                <ArrayItemElementName>Item</ArrayItemElementName>
                <Indent>false</Indent>
                <TextNodeName>#text</TextNodeName>
                <NullValue>I_AM_NULL</NullValue>
                <InvalidCharsReplacement>_</InvalidCharsReplacement>
            </Options>
        </JSONToXML>
        """
      And a proxy "j2x" with base path "/j2x" that runs "JSON-to-XML-1" on the request
      When I run migrate-check on the inline bundle
      Then the migration report lists "JSON-to-XML-1" as "supported"

    @gateway-only
    Scenario: migrate-check names an option the gateway does not know
      Given this policy XML:
        """
        <JSONToXML name="JSON-to-XML-1">
          <Options>
            <StripLevels>1</StripLevels>
          </Options>
        </JSONToXML>
        """
      And a proxy "j2x" with base path "/j2x" that runs "JSON-to-XML-1" on the request
      When I run migrate-check on the inline bundle
      Then the migration report lists "JSON-to-XML-1" as "partially supported"
      And the migration report mentions "StripLevels"
