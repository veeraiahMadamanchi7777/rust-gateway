Feature: ExtractVariables takes values out of JSON and XML payloads
  <JSONPayload> evaluates a JSONPath and <XMLPayload> an XPath 1.0 expression
  for every <Variable>, and sets the variable to what it selects.

  Rule: JSONPayload

    Background:
      Given this policy XML:
        """
        <AssignMessage name="AM-Vars">
          <AssignVariable>
            <Name>example</Name>
            <Value>$.rss.channel.title</Value>
          </AssignVariable>
        </AssignMessage>
        """
      And this policy XML:
        """
        <AssignMessage name="AM-Show">
          <Set><Payload contentType="text/plain">name=[{name}] flag=[{flag}] whole=[{whole}] big=[{big}] ratio=[{ratio}] exact=[{exact}] part=[{part}]</Payload></Set>
          <IgnoreUnresolvedVariables>true</IgnoreUnresolvedVariables>
        </AssignMessage>
        """

    # Apigee: reference/policies/extract-variables-policy#json
    @assumed
    # Assumed: the page prints the values as the payload has them (37.42291810); a float variable holds the number, so the last zero is not kept
    Scenario: The documented JSON sample sets the latitude and longitude of the response
      Given this policy XML:
        """
        <ExtractVariables name="ExtractVariables-3">
          <Source>response</Source>
          <JSONPayload>
            <Variable name="latitude" type="float">
              <JSONPath>$.results[0].geometry.location.lat</JSONPath>
            </Variable>
            <Variable name="longitude" type="float">
              <JSONPath>$.results[0].geometry.location.lng</JSONPath>
            </Variable>
          </JSONPayload>
          <VariablePrefix>geocoderesponse</VariablePrefix>
        </ExtractVariables>
        """
      And this policy XML:
        """
        <AssignMessage async="false" continueOnError="false" enabled="true" name="GetURIPath">
          <DisplayName>GetJSONVar</DisplayName>
          <Add>
            <Headers>
              <Header name="latitude">{geocoderesponse.latitude}</Header>
              <Header name="longitude">{geocoderesponse.longitude}</Header>
            </Headers>
          </Add>
          <IgnoreUnresolvedVariables>true</IgnoreUnresolvedVariables>
          <AssignTo createNew="false" transport="http" type="response"/>
        </AssignMessage>
        """
      And a proxy "geocode" with base path "/geocode" that runs "" on the request and "ExtractVariables-3, GetURIPath" on the response
      And the inline bundle is deployed to "test"
      And the backend responds with the header "Content-Type" set to "application/json"
      And the backend responds with the body:
        """
        {
          "results": [{
            "geometry": {
              "location": {
                "lat": 37.42291810,
                "lng": -122.08542120
              },
              "location_type": "ROOFTOP",
              "viewport": {
                "northeast": {
                  "lat": 37.42426708029149,
                  "lng": -122.0840722197085
                },
                "southwest": {
                  "lat": 37.42156911970850,
                  "lng": -122.0867701802915
                }
              }
            }
          }]
        }
        """
      When I send GET /geocode
      Then the response header "latitude" is "37.4229181"
      And the response header "longitude" is "-122.0854212"

    # Apigee: reference/policies/extract-variables-policy#attributes
    # Apigee: reference/policies/extract-variables-policy#aboutmatchingandvariablecreation-matchingjsonandxml
    Scenario: Every Variable is evaluated, each with its documented type
      Given this policy XML:
        """
        <ExtractVariables name="EV-Types">
          <JSONPayload>
            <Variable name="name" type="string">
              <JSONPath>$.order.name</JSONPath>
            </Variable>
            <Variable name="flag" type="boolean">
              <JSONPath>$.order.paid</JSONPath>
            </Variable>
            <Variable name="whole" type="integer">
              <JSONPath>$.order.items</JSONPath>
            </Variable>
            <Variable name="big" type="long">
              <JSONPath>$.order.id</JSONPath>
            </Variable>
            <Variable name="ratio" type="float">
              <JSONPath>$.order.discount</JSONPath>
            </Variable>
            <Variable name="exact" type="double">
              <JSONPath>$.order.total</JSONPath>
            </Variable>
            <Variable name="part" type="nodeset">
              <JSONPath>$.order.address</JSONPath>
            </Variable>
          </JSONPayload>
        </ExtractVariables>
        """
      And a proxy "orders" with base path "/orders" that runs "EV-Types" on the request and "AM-Show" on the response
      And the inline bundle is deployed to "test"
      And the request header "Content-Type" is "application/json"
      When I send POST /orders with body:
        """
        {"order": {"name": "desk", "paid": true, "items": 3, "id": 9007199254740993,
                   "discount": 0.25, "total": 1249.5, "address": {"city": "Paris"}}}
        """
      Then the response body is 'name=[desk] flag=[true] whole=[3] big=[9007199254740993] ratio=[0.25] exact=[1249.5] part=[{"city":"Paris"}]'

    # Apigee: reference/policies/extract-variables-policy#attributes
    @assumed
    # Assumed: the type attribute has no documented default (N/A); a variable without a type holds the value as text
    Scenario: A Variable without a type holds the value as text
      Given this policy XML:
        """
        <ExtractVariables name="EV-Untyped">
          <JSONPayload>
            <Variable name="name">
              <JSONPath>$.rss.channel.title</JSONPath>
            </Variable>
            <Variable name="whole">
              <JSONPath>$.rss.channel.items</JSONPath>
            </Variable>
          </JSONPayload>
        </ExtractVariables>
        """
      And a proxy "rss" with base path "/rss" that runs "EV-Untyped" on the request and "AM-Show" on the response
      And the inline bundle is deployed to "test"
      And the request header "Content-Type" is "application/json"
      When I send POST /rss with body:
        """
        {"rss": {"channel": {"title": "News", "items": 12}}}
        """
      Then the response body is "name=[News] flag=[] whole=[12] big=[] ratio=[] exact=[] part=[]"

    # Apigee: reference/policies/extract-variables-policy#jsonpayloadelement-jsonpayloadvariablejsonpathelement
    Scenario: A JSONPath written as a message template is resolved from the variable
      Given this policy XML:
        """
        <ExtractVariables name="EV-Template">
          <JSONPayload>
             <Variable name="name" type="string">
                <JSONPath>{example}</JSONPath>
             </Variable>
          </JSONPayload>
        </ExtractVariables>
        """
      And a proxy "rss" with base path "/rss" that runs "AM-Vars, EV-Template" on the request and "AM-Show" on the response
      And the inline bundle is deployed to "test"
      And the request header "Content-Type" is "application/json"
      When I send POST /rss with body:
        """
        {"rss": {"channel": {"title": "News"}}}
        """
      Then the response body is "name=[News] flag=[] whole=[] big=[] ratio=[] exact=[] part=[]"

    # Apigee: reference/policies/extract-variables-policy#jsonpayloadelement
    Scenario: JSON is extracted only when the Content-Type is application/json
      Given this policy XML:
        """
        <ExtractVariables name="EV-Json">
          <JSONPayload>
            <Variable name="name">
              <JSONPath>$.rss.channel.title</JSONPath>
            </Variable>
          </JSONPayload>
        </ExtractVariables>
        """
      And a proxy "rss" with base path "/rss" that runs "EV-Json" on the request and "AM-Show" on the response
      And the inline bundle is deployed to "test"
      And the request body is:
        """
        {"rss": {"channel": {"title": "News"}}}
        """
      When I send POST /rss with headers:
        | Content-Type | text/plain |
      Then the response status is 200
      And the response body is "name=[] flag=[] whole=[] big=[] ratio=[] exact=[] part=[]"
      When I send POST /rss with headers:
        | Content-Type | application/json |
      Then the response body is "name=[News] flag=[] whole=[] big=[] ratio=[] exact=[] part=[]"

    # Apigee: reference/policies/extract-variables-policy#sourceelement
    @assumed
    # Assumed: the page says the source may be any variable holding a JSON object and names no Content-Type for it; a text variable is read as JSON
    Scenario: JSON is extracted from a variable named in Source
      Given this policy XML:
        """
        <AssignMessage name="AM-Json">
          <AssignVariable>
            <Name>calloutData</Name>
            <Value>{"rss": {"channel": {"title": "From a variable"}}}</Value>
          </AssignVariable>
        </AssignMessage>
        """
      And this policy XML:
        """
        <ExtractVariables name="EV-JsonVariable">
          <Source>calloutData</Source>
          <JSONPayload>
            <Variable name="name">
              <JSONPath>$.rss.channel.title</JSONPath>
            </Variable>
          </JSONPayload>
        </ExtractVariables>
        """
      And a proxy "rss" with base path "/rss" that runs "AM-Json, EV-JsonVariable" on the request and "AM-Show" on the response
      And the inline bundle is deployed to "test"
      When I send GET /rss
      Then the response body is "name=[From a variable] flag=[] whole=[] big=[] ratio=[] exact=[] part=[]"

  Rule: XMLPayload

    Background:
      Given this policy XML:
        """
        <AssignMessage name="AM-Show">
          <Set><Payload contentType="text/plain">name=[{name}] flag=[{flag}] whole=[{whole}] big=[{big}] ratio=[{ratio}] exact=[{exact}] part=[{part}]</Payload></Set>
          <IgnoreUnresolvedVariables>true</IgnoreUnresolvedVariables>
        </AssignMessage>
        """

    # Apigee: reference/policies/extract-variables-policy#xml
    Scenario: The documented XML sample sets the travel mode, duration and time unit
      Given this policy XML:
        """
        <ExtractVariables name="ExtractVariables-4">
           <Source>response</Source>
           <XMLPayload>
              <Namespaces>
                 <Namespace prefix="dir">urn:43BFF88D-D204-4427-B6BA-140AF393142F</Namespace>
              </Namespaces>
              <Variable name="travelmode" type="string">
                 <XPath>/dir:Directions/dir:route/dir:leg/dir:step/@mode</XPath>
              </Variable>
              <Variable name="duration" type="string">
                 <XPath>/dir:Directions/dir:route/dir:leg/dir:step/dir:duration/dir:value</XPath>
              </Variable>
              <Variable name="timeunit" type="string">
                 <XPath>/dir:Directions/dir:route/dir:leg/dir:step/dir:duration/dir:text</XPath>
              </Variable>
           </XMLPayload>
           <VariablePrefix>directionsresponse</VariablePrefix>
        </ExtractVariables>
        """
      And this policy XML:
        """
        <AssignMessage async="false" continueOnError="false" enabled="true" name="GetURIPath">
          <DisplayName>GetXMLVar</DisplayName>
          <Add>
            <Headers>
              <Header name="tmode">{directionsresponse.travelmode}</Header>
              <Header name="duration">{directionsresponse.duration}</Header>
              <Header name="timeunit">{directionsresponse.timeunit}</Header>
            </Headers>
          </Add>
          <IgnoreUnresolvedVariables>true</IgnoreUnresolvedVariables>
          <AssignTo createNew="false" transport="http" type="response"/>
        </AssignMessage>
        """
      And a proxy "directions" with base path "/directions" that runs "" on the request and "ExtractVariables-4, GetURIPath" on the response
      And the inline bundle is deployed to "test"
      And the backend responds with the header "Content-Type" set to "application/xml"
      And the backend responds with the body:
        """
        <Directions xmlns="urn:43BFF88D-D204-4427-B6BA-140AF393142F">
           <status>OK</status>
           <route>
              <summary>I-40 W</summary>
              <leg>
                 <step mode="DRIVING">
                    <start_location>
                       <lat>41.8507300</lat>
                       <lng>-87.6512600</lng>
                    </start_location>
                    <end_location>
                       <lat>41.8525800</lat>
                       <lng>-87.6514100</lng>
                    </end_location>
                    <duration>
                        <value>19</value>
                        <text>minutes</text>
                    </duration>
                 </step>
              </leg>
           </route>
        </Directions>
        """
      When I send GET /directions
      Then the response header "tmode" is "DRIVING"
      And the response header "duration" is "19"
      And the response header "timeunit" is "minutes"

    # Apigee: reference/policies/extract-variables-policy#xmlpayloadelement-xmlpayloadnamespaceselement
    Scenario: A namespace declared in Namespaces is used in the XPath
      Given this policy XML:
        """
        <ExtractVariables name="EV-Namespaces">
          <XMLPayload stopPayloadProcessing="false">
            <Namespaces>
               <Namespace prefix="apigee">http://www.apigee.com</Namespace>
               <Namespace prefix="gmail">http://mail.google.com</Namespace>
            </Namespaces>
            <Variable name="name" type="string">
              <XPath>/apigee:Directions/apigee:route/apigee:leg/apigee:name</XPath>
            </Variable>
          </XMLPayload>
        </ExtractVariables>
        """
      And a proxy "directions" with base path "/directions" that runs "EV-Namespaces" on the request and "AM-Show" on the response
      And the inline bundle is deployed to "test"
      And the request header "Content-Type" is "application/xml"
      When I send POST /directions with body:
        """
        <d:Directions xmlns:d="http://www.apigee.com"><d:route><d:leg><d:name>North</d:name></d:leg></d:route></d:Directions>
        """
      Then the response body is "name=[North] flag=[] whole=[] big=[] ratio=[] exact=[] part=[]"

    # Apigee: reference/policies/extract-variables-policy#xmlpayloadelement-xmlpayloadnamespaceselement
    Scenario: Without namespaces in the XPath the Namespaces element is left out
      Given this policy XML:
        """
        <ExtractVariables name="EV-NoNamespaces">
          <XMLPayload stopPayloadProcessing="false">
            <!-- <Namespaces/> -->
            <Variable name="name" type="string">
              <XPath>/Directions/route/leg/name</XPath>
            </Variable>
          </XMLPayload>
        </ExtractVariables>
        """
      And a proxy "directions" with base path "/directions" that runs "EV-NoNamespaces" on the request and "AM-Show" on the response
      And the inline bundle is deployed to "test"
      And the request header "Content-Type" is "application/xml"
      When I send POST /directions with body:
        """
        <Directions><route><leg><name>South</name></leg></route></Directions>
        """
      Then the response body is "name=[South] flag=[] whole=[] big=[] ratio=[] exact=[] part=[]"

    # Apigee: reference/policies/extract-variables-policy#attributes_2
    Scenario: Every documented type of an XML Variable
      Given this policy XML:
        """
        <ExtractVariables name="EV-XmlTypes">
          <XMLPayload>
            <Variable name="name" type="string">
              <XPath>/order/name</XPath>
            </Variable>
            <Variable name="flag" type="boolean">
              <XPath>/order/items > 2</XPath>
            </Variable>
            <Variable name="whole" type="integer">
              <XPath>/order/items</XPath>
            </Variable>
            <Variable name="big" type="long">
              <XPath>/order/@id</XPath>
            </Variable>
            <Variable name="ratio" type="float">
              <XPath>/order/discount</XPath>
            </Variable>
            <Variable name="exact" type="double">
              <XPath>/order/total</XPath>
            </Variable>
            <Variable name="part" type="nodeset">
              <XPath>/order/address</XPath>
            </Variable>
          </XMLPayload>
        </ExtractVariables>
        """
      And a proxy "orders" with base path "/orders" that runs "EV-XmlTypes" on the request and "AM-Show" on the response
      And the inline bundle is deployed to "test"
      And the request header "Content-Type" is "application/xml"
      When I send POST /orders with body:
        """
        <order id="9007199254740"><name>desk</name><items>3</items><discount>0.25</discount><total>1249.5</total><address kind="home"><city>Paris</city></address></order>
        """
      Then the response body is 'name=[desk] flag=[true] whole=[3] big=[9007199254740] ratio=[0.25] exact=[1249.5] part=[<address kind="home"><city>Paris</city></address>]'

    # Apigee: reference/policies/extract-variables-policy#attributes_2
    # Apigee: reference/policies/extract-variables-policy#elementreference
    Scenario: The type of an XML Variable is boolean unless set
      Given this policy XML:
        """
        <ExtractVariables name="EV-DefaultType">
          <XMLPayload stopPayloadProcessing="false">
            <Namespaces/>
            <Variable name="flag">
               <XPath>/test/example</XPath>
            </Variable>
            <Variable name="name" type="boolean">
               <XPath>/test/example</XPath>
            </Variable>
          </XMLPayload>
        </ExtractVariables>
        """
      And a proxy "test" with base path "/test" that runs "EV-DefaultType" on the request and "AM-Show" on the response
      And the inline bundle is deployed to "test"
      And the request header "Content-Type" is "text/xml"
      When I send POST /test with body:
        """
        <test><example>some text</example></test>
        """
      Then the response body is "name=[true] flag=[true] whole=[] big=[] ratio=[] exact=[] part=[]"

    # Apigee: reference/policies/extract-variables-policy#aboutmatchingandvariablecreation-matchingjsonandxml
    Scenario: An XPath that selects nothing creates no variable, whatever its type
      Given this policy XML:
        """
        <ExtractVariables name="EV-Nothing">
          <XMLPayload>
            <Variable name="name" type="string">
              <XPath>/test/missing</XPath>
            </Variable>
            <Variable name="flag" type="boolean">
              <XPath>/test/missing</XPath>
            </Variable>
            <Variable name="whole" type="integer">
              <XPath>/test/missing</XPath>
            </Variable>
            <Variable name="part" type="nodeset">
              <XPath>/test/missing</XPath>
            </Variable>
            <Variable name="exact" type="double">
              <XPath>/test/number</XPath>
            </Variable>
          </XMLPayload>
        </ExtractVariables>
        """
      And a proxy "test" with base path "/test" that runs "EV-Nothing" on the request and "AM-Show" on the response
      And the inline bundle is deployed to "test"
      And the request header "Content-Type" is "text/xml"
      When I send POST /test with body:
        """
        <test><number>1.5</number></test>
        """
      Then the response status is 200
      And the response body is "name=[] flag=[] whole=[] big=[] ratio=[] exact=[1.5] part=[]"

    # Apigee: reference/policies/extract-variables-policy#xmlpayloadelement-attributes
    Scenario: stopPayloadProcessing="true" stops after one variable is populated
      Given this policy XML:
        """
        <ExtractVariables name="EV-Stop">
          <XMLPayload stopPayloadProcessing="true">
            <Variable name="flag" type="string">
              <XPath>/test/missing</XPath>
            </Variable>
            <Variable name="name" type="string">
              <XPath>/test/example</XPath>
            </Variable>
            <Variable name="whole" type="integer">
              <XPath>/test/number</XPath>
            </Variable>
          </XMLPayload>
        </ExtractVariables>
        """
      And a proxy "test" with base path "/test" that runs "EV-Stop" on the request and "AM-Show" on the response
      And the inline bundle is deployed to "test"
      And the request header "Content-Type" is "text/xml"
      When I send POST /test with body:
        """
        <test><example>first</example><number>2</number></test>
        """
      Then the response body is "name=[first] flag=[] whole=[] big=[] ratio=[] exact=[] part=[]"

    # Apigee: reference/policies/extract-variables-policy#xmlpayloadelement-attributes
    Scenario: stopPayloadProcessing is false unless set, so every variable is populated
      Given this policy XML:
        """
        <ExtractVariables name="EV-All">
          <XMLPayload>
            <Variable name="name" type="string">
              <XPath>/test/example</XPath>
            </Variable>
            <Variable name="whole" type="integer">
              <XPath>/test/number</XPath>
            </Variable>
          </XMLPayload>
        </ExtractVariables>
        """
      And a proxy "test" with base path "/test" that runs "EV-All" on the request and "AM-Show" on the response
      And the inline bundle is deployed to "test"
      And the request header "Content-Type" is "text/xml"
      When I send POST /test with body:
        """
        <test><example>first</example><number>2</number></test>
        """
      Then the response body is "name=[first] flag=[] whole=[2] big=[] ratio=[] exact=[] part=[]"

    # Apigee: reference/policies/extract-variables-policy#xmlpayloadelement-xmlpayloadvariablexpathelement
    Scenario: An XPath is not a message template: braces are matched as written
      Given this policy XML:
        """
        <AssignMessage name="AM-Vars">
          <AssignVariable>
            <Name>wanted</Name>
            <Value>second</Value>
          </AssignVariable>
        </AssignMessage>
        """
      And this policy XML:
        """
        <ExtractVariables name="EV-Literal">
          <XMLPayload>
            <Variable name="name" type="string">
              <XPath>/test/item[@key='{wanted}']</XPath>
            </Variable>
          </XMLPayload>
        </ExtractVariables>
        """
      And a proxy "test" with base path "/test" that runs "AM-Vars, EV-Literal" on the request and "AM-Show" on the response
      And the inline bundle is deployed to "test"
      And the request header "Content-Type" is "text/xml"
      When I send POST /test with body:
        """
        <test><item key="second">from the variable</item><item key="{wanted}">as written</item></test>
        """
      Then the response body is "name=[as written] flag=[] whole=[] big=[] ratio=[] exact=[] part=[]"

    # Apigee: reference/policies/extract-variables-policy#xmlpayloadelement-xmlpayloadvariablexpathelement
    Scenario: The documented alternatives to the unsupported axes: match by attribute and by index
      Given this policy XML:
        """
        <ExtractVariables name="EV-Attributes">
          <XMLPayload>
            <Variable name="name" type="string">
              <XPath>/Attributes/Attribute[@Name='foo_attribute']/Value</XPath>
            </Variable>
            <Variable name="part" type="string">
              <XPath>/Attributes/Attribute[4]/Value</XPath>
            </Variable>
          </XMLPayload>
        </ExtractVariables>
        """
      And a proxy "test" with base path "/test" that runs "EV-Attributes" on the request and "AM-Show" on the response
      And the inline bundle is deployed to "test"
      And the request header "Content-Type" is "text/xml"
      When I send POST /test with body:
        """
        <Attributes>
          <Attribute Name="a"><Value>1</Value></Attribute>
          <Attribute Name="foo_attribute"><Value>foo</Value></Attribute>
          <Attribute Name="c"><Value>3</Value></Attribute>
          <Attribute Name="d"><Value>fourth</Value></Attribute>
        </Attributes>
        """
      Then the response body is "name=[foo] flag=[] whole=[] big=[] ratio=[] exact=[] part=[fourth]"

    # Apigee: reference/policies/extract-variables-policy#xmlpayloadelement
    # Apigee: reference/policies/extract-variables-policy#xml
    Scenario: XML is extracted only for text/xml, application/xml and application/*+xml
      Given this policy XML:
        """
        <ExtractVariables name="EV-Xml">
          <XMLPayload>
            <Variable name="name" type="string">
              <XPath>/test/example</XPath>
            </Variable>
          </XMLPayload>
        </ExtractVariables>
        """
      And this policy XML:
        """
        <AssignMessage name="AM-Name">
          <Set><Payload contentType="text/plain">name=[{name}]</Payload></Set>
          <IgnoreUnresolvedVariables>true</IgnoreUnresolvedVariables>
        </AssignMessage>
        """
      And a proxy "test" with base path "/test" that runs "EV-Xml" on the request and "AM-Name" on the response
      And the inline bundle is deployed to "test"
      And the request body is:
        """
        <test><example>found</example></test>
        """
      When I send POST /test with headers:
        | Content-Type | text/xml |
      Then the response body is "name=[found]"
      When I send POST /test with headers:
        | Content-Type | application/xml |
      Then the response body is "name=[found]"
      When I send POST /test with headers:
        | Content-Type | application/soap+xml |
      Then the response body is "name=[found]"
      When I send POST /test with headers:
        | Content-Type | text/plain |
      Then the response status is 200
      And the response body is "name=[]"
      When I send POST /test with headers:
        | Content-Type | application/json |
      Then the response body is "name=[]"

    # Apigee: reference/policies/extract-variables-policy#xmlpayloadelement
    @assumed
    # Assumed: the page lists the media types and says nothing of parameters; "text/xml; charset=utf-8" counts as text/xml
    Scenario: A charset parameter on the Content-Type does not stop the extraction
      Given this policy XML:
        """
        <ExtractVariables name="EV-Xml">
          <XMLPayload>
            <Variable name="name" type="string">
              <XPath>/test/example</XPath>
            </Variable>
          </XMLPayload>
        </ExtractVariables>
        """
      And a proxy "test" with base path "/test" that runs "EV-Xml" on the request and "AM-Show" on the response
      And the inline bundle is deployed to "test"
      And the request header "Content-Type" is "text/xml; charset=utf-8"
      When I send POST /test with body:
        """
        <test><example>found</example></test>
        """
      Then the response body is "name=[found] flag=[] whole=[] big=[] ratio=[] exact=[] part=[]"

    # Apigee: reference/policies/extract-variables-policy#sourceelement
    @assumed
    # Assumed: the page says the source may be a variable holding an XML object (an AccessEntity result) and names no Content-Type for it; a text variable is read as XML
    Scenario: XML is extracted from a variable named in Source
      Given this policy XML:
        """
        <AssignMessage name="AM-Xml">
          <AssignVariable>
            <Name>entity</Name>
            <Value>&lt;Developer&gt;&lt;Email&gt;ann@example.com&lt;/Email&gt;&lt;/Developer&gt;</Value>
          </AssignVariable>
        </AssignMessage>
        """
      And this policy XML:
        """
        <ExtractVariables name="EV-XmlVariable">
          <Source>entity</Source>
          <XMLPayload>
            <Variable name="name" type="string">
              <XPath>/Developer/Email</XPath>
            </Variable>
          </XMLPayload>
        </ExtractVariables>
        """
      And a proxy "test" with base path "/test" that runs "AM-Xml, EV-XmlVariable" on the request and "AM-Show" on the response
      And the inline bundle is deployed to "test"
      When I send GET /test
      Then the response body is "name=[ann@example.com] flag=[] whole=[] big=[] ratio=[] exact=[] part=[]"

    @gateway-only
    Scenario: An XMLPayload policy works the same from the YAML form of the bundle
      Given this policy XML:
        """
        <ExtractVariables name="EV-Converted">
          <XMLPayload stopPayloadProcessing="false">
            <Namespaces>
               <Namespace prefix="apigee">http://www.apigee.com</Namespace>
            </Namespaces>
            <Variable name="name" type="string">
              <XPath>/apigee:test/apigee:example</XPath>
            </Variable>
          </XMLPayload>
        </ExtractVariables>
        """
      And a proxy "test" with base path "/test" that runs "EV-Converted" on the request and "AM-Show" on the response
      And the inline bundle is converted to YAML and deployed to "test"
      And the request header "Content-Type" is "text/xml"
      When I send POST /test with body:
        """
        <test xmlns="http://www.apigee.com"><example>converted</example></test>
        """
      Then the response body is "name=[converted] flag=[] whole=[] big=[] ratio=[] exact=[] part=[]"
