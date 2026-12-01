Feature: XMLThreatProtection rejects XML payloads that exceed configured limits
  The policy screens the XML payload of a message against limits on the
  length of names and values and on the structure of the document. A
  document over a limit never reaches the backend.

  Background:
    Given the request header "Content-Type" is "application/xml"

  # Apigee: reference/policies/xml-threat-protection-policy#elementreference
  Rule: The policy of the element reference

    Background:
      Given this policy XML:
        """
        <XMLThreatProtection async="false" continueOnError="false" enabled="true" name="XML-Threat-Protection-1">
           <DisplayName>XML Threat Protection 1</DisplayName>
           <NameLimits>
              <Element>10</Element>
              <Attribute>10</Attribute>
              <NamespacePrefix>10</NamespacePrefix>
              <ProcessingInstructionTarget>10</ProcessingInstructionTarget>
           </NameLimits>
           <Source>request</Source>
           <StructureLimits>
              <NodeDepth>5</NodeDepth>
              <AttributeCountPerElement>2</AttributeCountPerElement>
              <NamespaceCountPerElement>3</NamespaceCountPerElement>
              <ChildCount includeComment="true" includeElement="true" includeProcessingInstruction="true" includeText="true">3</ChildCount>
           </StructureLimits>
           <ValueLimits>
              <Text>15</Text>
              <Attribute>10</Attribute>
              <NamespaceURI>10</NamespaceURI>
              <Comment>10</Comment>
              <ProcessingInstructionData>10</ProcessingInstructionData>
           </ValueLimits>
        </XMLThreatProtection>
        """
      And a proxy "xtp" with base path "/xtp" that runs "XML-Threat-Protection-1" on the request
      And the inline bundle is deployed to "test"

    Scenario: The documented policy lets a document within every limit through
      When I send POST /xtp with body:
        """
        <book category="WEB"><title>Learning XML</title><author>Erik T. Ray</author><year>2003</year></book>
        """
      Then the response status is 200
      And the backend received 1 request
      And the backend received a request with the body:
        """
        <book category="WEB"><title>Learning XML</title><author>Erik T. Ray</author><year>2003</year></book>
        """

    # Apigee: reference/policies/xml-threat-protection-policy#runtime-errors
    Scenario: The documented policy rejects a document over one of its limits
      When I send POST /xtp with body:
        """
        <book category="WEB"><title>Learning XML</title><author>Erik T. Ray</author><year>2003</year><price>39.95</price></book>
        """
      Then the response status is 500
      And the fault code is "steps.xmlthreatprotection.ExecutionFailed"
      And the backend received 0 requests

    @gateway-only
    Scenario: migrate-check lists the documented policy as supported
      Given this policy XML:
        """
        <XMLThreatProtection async="false" continueOnError="false" enabled="true" name="XML-Threat-Protection-1">
           <DisplayName>XML Threat Protection 1</DisplayName>
           <NameLimits>
              <Element>10</Element>
              <Attribute>10</Attribute>
              <NamespacePrefix>10</NamespacePrefix>
              <ProcessingInstructionTarget>10</ProcessingInstructionTarget>
           </NameLimits>
           <Source>request</Source>
           <StructureLimits>
              <NodeDepth>5</NodeDepth>
              <AttributeCountPerElement>2</AttributeCountPerElement>
              <NamespaceCountPerElement>3</NamespaceCountPerElement>
              <ChildCount includeComment="true" includeElement="true" includeProcessingInstruction="true" includeText="true">3</ChildCount>
           </StructureLimits>
           <ValueLimits>
              <Text>15</Text>
              <Attribute>10</Attribute>
              <NamespaceURI>10</NamespaceURI>
              <Comment>10</Comment>
              <ProcessingInstructionData>10</ProcessingInstructionData>
           </ValueLimits>
        </XMLThreatProtection>
        """
      And a proxy "xtp" with base path "/xtp" that runs "XML-Threat-Protection-1" on the request
      When I run migrate-check on the inline bundle
      Then the migration report lists "XML-Threat-Protection-1" as "supported"
      And the migrate-check exit code is 0

  # Apigee: reference/policies/xml-threat-protection-policy#namelimitselementelement
  # Apigee: reference/policies/xml-threat-protection-policy#runtime-errors
  Rule: An element name may have at most <NameLimits>/<Element> characters

    Background:
      Given this policy XML:
        """
        <XMLThreatProtection name="XTP">
          <NameLimits>
            <Element>10</Element>
          </NameLimits>
        </XMLThreatProtection>
        """
      And a proxy "xtp" with base path "/xtp" that runs "XTP" on the request
      And the inline bundle is deployed to "test"

    Scenario: A document within <Element>10</Element> reaches the backend
      When I send POST /xtp with body:
        """
        <book category="WEB">
           <title>Learning XML</title>
           <author>Erik T. Ray</author>
           <year>2003</year>
        </book>
        """
      Then the response status is 200
      And the backend received 1 request

    Scenario: A document over <Element>10</Element> is rejected with ExecutionFailed
      When I send POST /xtp with body:
        """
        <book>
           <publication_year>2003</publication_year>
        </book>
        """
      Then the response status is 500
      And the fault code is "steps.xmlthreatprotection.ExecutionFailed"
      And the fault name is "ExecutionFailed"
      And the backend received 0 requests

    @assumed
    # Assumed: the page gives the shape of the fault string only; the wording "Exceeded element name length" and the line (where the offending node starts) are this gateway's
    Scenario: The fault string for <Element>10</Element> names the limit and the line
      When I send POST /xtp with body:
        """
        <book>
           <publication_year>2003</publication_year>
        </book>
        """
      Then the fault string is "XMLThreatProtection[XTP]: Execution failed. reason: XMLThreatProtection[XTP]: Exceeded element name length at line 2"

  # Apigee: reference/policies/xml-threat-protection-policy#namelimitsattributeelement
  # Apigee: reference/policies/xml-threat-protection-policy#runtime-errors
  Rule: An attribute name may have at most <NameLimits>/<Attribute> characters

    Background:
      Given this policy XML:
        """
        <XMLThreatProtection name="XTP">
          <NameLimits>
            <Attribute>10</Attribute>
          </NameLimits>
        </XMLThreatProtection>
        """
      And a proxy "xtp" with base path "/xtp" that runs "XTP" on the request
      And the inline bundle is deployed to "test"

    Scenario: A document within <Attribute>10</Attribute> reaches the backend
      When I send POST /xtp with body:
        """
        <book category="WEB">
           <title>Learning XML</title>
           <author>Erik T. Ray</author>
           <year>2003</year>
        </book>
        """
      Then the response status is 200
      And the backend received 1 request

    Scenario: A document over <Attribute>10</Attribute> is rejected with ExecutionFailed
      When I send POST /xtp with body:
        """
        <book classification="WEB"/>
        """
      Then the response status is 500
      And the fault code is "steps.xmlthreatprotection.ExecutionFailed"
      And the fault name is "ExecutionFailed"
      And the backend received 0 requests

    @assumed
    # Assumed: the page gives the shape of the fault string only; the wording "Exceeded attribute name length" and the line (where the offending node starts) are this gateway's
    Scenario: The fault string for <Attribute>10</Attribute> names the limit and the line
      When I send POST /xtp with body:
        """
        <book classification="WEB"/>
        """
      Then the fault string is "XMLThreatProtection[XTP]: Execution failed. reason: XMLThreatProtection[XTP]: Exceeded attribute name length at line 1"

  # Apigee: reference/policies/xml-threat-protection-policy#namelimitsnamespaceprefixelement
  # Apigee: reference/policies/xml-threat-protection-policy#runtime-errors
  Rule: A namespace prefix may have at most <NameLimits>/<NamespacePrefix> characters

    Background:
      Given this policy XML:
        """
        <XMLThreatProtection name="XTP">
          <NameLimits>
            <NamespacePrefix>10</NamespacePrefix>
          </NameLimits>
        </XMLThreatProtection>
        """
      And a proxy "xtp" with base path "/xtp" that runs "XTP" on the request
      And the inline bundle is deployed to "test"

    Scenario: A document within <NamespacePrefix>10</NamespacePrefix> reaches the backend
      When I send POST /xtp with body:
        """
        <ns1:myelem xmlns:ns1="http://ns1.com"/>
        """
      Then the response status is 200
      And the backend received 1 request

    Scenario: A document over <NamespacePrefix>10</NamespacePrefix> is rejected with ExecutionFailed
      When I send POST /xtp with body:
        """
        <namespace01:myelem xmlns:namespace01="http://ns1.com"/>
        """
      Then the response status is 500
      And the fault code is "steps.xmlthreatprotection.ExecutionFailed"
      And the fault name is "ExecutionFailed"
      And the backend received 0 requests

    @assumed
    # Assumed: the page gives the shape of the fault string only; the wording "Exceeded namespace prefix length" and the line (where the offending node starts) are this gateway's
    Scenario: The fault string for <NamespacePrefix>10</NamespacePrefix> names the limit and the line
      When I send POST /xtp with body:
        """
        <namespace01:myelem xmlns:namespace01="http://ns1.com"/>
        """
      Then the fault string is "XMLThreatProtection[XTP]: Execution failed. reason: XMLThreatProtection[XTP]: Exceeded namespace prefix length at line 1"

  # Apigee: reference/policies/xml-threat-protection-policy#namelimitsprocessinginstructiontargetelement
  # Apigee: reference/policies/xml-threat-protection-policy#runtime-errors
  Rule: A processing instruction target may have at most <NameLimits>/<ProcessingInstructionTarget> characters

    Background:
      Given this policy XML:
        """
        <XMLThreatProtection name="XTP">
          <NameLimits>
            <ProcessingInstructionTarget>10</ProcessingInstructionTarget>
          </NameLimits>
        </XMLThreatProtection>
        """
      And a proxy "xtp" with base path "/xtp" that runs "XTP" on the request
      And the inline bundle is deployed to "test"

    Scenario: A document within <ProcessingInstructionTarget>10</ProcessingInstructionTarget> reaches the backend
      When I send POST /xtp with body:
        """
        <?style type="text/xsl" href="style.xsl"?>
        <book/>
        """
      Then the response status is 200
      And the backend received 1 request

    Scenario: A document over <ProcessingInstructionTarget>10</ProcessingInstructionTarget> is rejected with ExecutionFailed
      When I send POST /xtp with body:
        """
        <?xml-stylesheet type="text/xsl" href="style.xsl"?>
        <book/>
        """
      Then the response status is 500
      And the fault code is "steps.xmlthreatprotection.ExecutionFailed"
      And the fault name is "ExecutionFailed"
      And the backend received 0 requests

    @assumed
    # Assumed: the page gives the shape of the fault string only; the wording "Exceeded processing instruction target length" and the line (where the offending node starts) are this gateway's
    Scenario: The fault string for <ProcessingInstructionTarget>10</ProcessingInstructionTarget> names the limit and the line
      When I send POST /xtp with body:
        """
        <?xml-stylesheet type="text/xsl" href="style.xsl"?>
        <book/>
        """
      Then the fault string is "XMLThreatProtection[XTP]: Execution failed. reason: XMLThreatProtection[XTP]: Exceeded processing instruction target length at line 1"

  # Apigee: reference/policies/xml-threat-protection-policy#structurallimitsnodedepthelement
  # Apigee: reference/policies/xml-threat-protection-policy#runtime-errors
  Rule: Elements may be nested at most <StructureLimits>/<NodeDepth> deep

    Background:
      Given this policy XML:
        """
        <XMLThreatProtection name="XTP">
          <StructureLimits>
            <NodeDepth>5</NodeDepth>
          </StructureLimits>
        </XMLThreatProtection>
        """
      And a proxy "xtp" with base path "/xtp" that runs "XTP" on the request
      And the inline bundle is deployed to "test"

    Scenario: A document within <NodeDepth>5</NodeDepth> reaches the backend
      When I send POST /xtp with body:
        """
        <a><b><c><d><e>5</e></d></c></b></a>
        """
      Then the response status is 200
      And the backend received 1 request

    Scenario: A document over <NodeDepth>5</NodeDepth> is rejected with ExecutionFailed
      When I send POST /xtp with body:
        """
        <a><b><c><d><e>
        <f>6</f>
        </e></d></c></b></a>
        """
      Then the response status is 500
      And the fault code is "steps.xmlthreatprotection.ExecutionFailed"
      And the fault name is "ExecutionFailed"
      And the backend received 0 requests

    @assumed
    # Assumed: the page gives the shape of the fault string only; the wording "Exceeded node depth" and the line (where the offending node starts) are this gateway's
    Scenario: The fault string for <NodeDepth>5</NodeDepth> names the limit and the line
      When I send POST /xtp with body:
        """
        <a><b><c><d><e>
        <f>6</f>
        </e></d></c></b></a>
        """
      Then the fault string is "XMLThreatProtection[XTP]: Execution failed. reason: XMLThreatProtection[XTP]: Exceeded node depth at line 2"

  # Apigee: reference/policies/xml-threat-protection-policy#structurallimitsattributecountperelementelement
  # Apigee: reference/policies/xml-threat-protection-policy#runtime-errors
  Rule: An element may have at most <StructureLimits>/<AttributeCountPerElement> attributes

    Background:
      Given this policy XML:
        """
        <XMLThreatProtection name="XTP">
          <StructureLimits>
            <AttributeCountPerElement>2</AttributeCountPerElement>
          </StructureLimits>
        </XMLThreatProtection>
        """
      And a proxy "xtp" with base path "/xtp" that runs "XTP" on the request
      And the inline bundle is deployed to "test"

    Scenario: A document within <AttributeCountPerElement>2</AttributeCountPerElement> reaches the backend
      When I send POST /xtp with body:
        """
        <book category="WEB" lang="en">
           <title>Learning XML</title>
           <author>Erik T. Ray</author>
           <year>2003</year>
        </book>
        """
      Then the response status is 200
      And the backend received 1 request

    Scenario: A document over <AttributeCountPerElement>2</AttributeCountPerElement> is rejected with ExecutionFailed
      When I send POST /xtp with body:
        """
        <book category="WEB" lang="en" year="2003"/>
        """
      Then the response status is 500
      And the fault code is "steps.xmlthreatprotection.ExecutionFailed"
      And the fault name is "ExecutionFailed"
      And the backend received 0 requests

    @assumed
    # Assumed: the page gives the shape of the fault string only; the wording "Exceeded attribute count per element" and the line (where the offending node starts) are this gateway's
    Scenario: The fault string for <AttributeCountPerElement>2</AttributeCountPerElement> names the limit and the line
      When I send POST /xtp with body:
        """
        <book category="WEB" lang="en" year="2003"/>
        """
      Then the fault string is "XMLThreatProtection[XTP]: Execution failed. reason: XMLThreatProtection[XTP]: Exceeded attribute count per element at line 1"

  # Apigee: reference/policies/xml-threat-protection-policy#structurallimitsnamespacecountperelementelement
  # Apigee: reference/policies/xml-threat-protection-policy#runtime-errors
  Rule: An element may define at most <StructureLimits>/<NamespaceCountPerElement> namespaces

    Background:
      Given this policy XML:
        """
        <XMLThreatProtection name="XTP">
          <StructureLimits>
            <NamespaceCountPerElement>2</NamespaceCountPerElement>
          </StructureLimits>
        </XMLThreatProtection>
        """
      And a proxy "xtp" with base path "/xtp" that runs "XTP" on the request
      And the inline bundle is deployed to "test"

    Scenario: A document within <NamespaceCountPerElement>2</NamespaceCountPerElement> reaches the backend
      When I send POST /xtp with body:
        """
        <e1 attr1="val1" attr2="val2">
            <e2 xmlns="http://apigee.com" xmlns:yahoo="http://yahoo.com" one="1" yahoo:two="2"/>
        </e1>
        """
      Then the response status is 200
      And the backend received 1 request

    Scenario: A document over <NamespaceCountPerElement>2</NamespaceCountPerElement> is rejected with ExecutionFailed
      When I send POST /xtp with body:
        """
        <e1 attr1="val1" attr2="val2">
            <e2 xmlns="http://apigee.com" xmlns:yahoo="http://yahoo.com" xmlns:g="http://google.com" one="1"/>
        </e1>
        """
      Then the response status is 500
      And the fault code is "steps.xmlthreatprotection.ExecutionFailed"
      And the fault name is "ExecutionFailed"
      And the backend received 0 requests

    @assumed
    # Assumed: the page gives the shape of the fault string only; the wording "Exceeded namespace count per element" and the line (where the offending node starts) are this gateway's
    Scenario: The fault string for <NamespaceCountPerElement>2</NamespaceCountPerElement> names the limit and the line
      When I send POST /xtp with body:
        """
        <e1 attr1="val1" attr2="val2">
            <e2 xmlns="http://apigee.com" xmlns:yahoo="http://yahoo.com" xmlns:g="http://google.com" one="1"/>
        </e1>
        """
      Then the fault string is "XMLThreatProtection[XTP]: Execution failed. reason: XMLThreatProtection[XTP]: Exceeded namespace count per element at line 2"

  # Apigee: reference/policies/xml-threat-protection-policy#structurallimitschildcountelement
  # Apigee: reference/policies/xml-threat-protection-policy#runtime-errors
  Rule: An element may have at most <StructureLimits>/<ChildCount> children

    Background:
      Given this policy XML:
        """
        <XMLThreatProtection name="XTP">
          <StructureLimits>
            <ChildCount>3</ChildCount>
          </StructureLimits>
        </XMLThreatProtection>
        """
      And a proxy "xtp" with base path "/xtp" that runs "XTP" on the request
      And the inline bundle is deployed to "test"

    Scenario: A document within <ChildCount>3</ChildCount> reaches the backend
      When I send POST /xtp with body:
        """
        <book><title>Learning XML</title><author>Erik T. Ray</author><year>2003</year></book>
        """
      Then the response status is 200
      And the backend received 1 request

    Scenario: A document over <ChildCount>3</ChildCount> is rejected with ExecutionFailed
      When I send POST /xtp with body:
        """
        <book><title>Learning XML</title><author>Erik T. Ray</author><year>2003</year><price>39.95</price></book>
        """
      Then the response status is 500
      And the fault code is "steps.xmlthreatprotection.ExecutionFailed"
      And the fault name is "ExecutionFailed"
      And the backend received 0 requests

    @assumed
    # Assumed: the page gives the shape of the fault string only; the wording "Exceeded child count" and the line (where the offending node starts) are this gateway's
    Scenario: The fault string for <ChildCount>3</ChildCount> names the limit and the line
      When I send POST /xtp with body:
        """
        <book><title>Learning XML</title><author>Erik T. Ray</author><year>2003</year><price>39.95</price></book>
        """
      Then the fault string is "XMLThreatProtection[XTP]: Execution failed. reason: XMLThreatProtection[XTP]: Exceeded child count at line 1"

  # Apigee: reference/policies/xml-threat-protection-policy#valuelimitstextelement
  # Apigee: reference/policies/xml-threat-protection-policy#runtime-errors
  Rule: A text node may have at most <ValueLimits>/<Text> characters

    Background:
      Given this policy XML:
        """
        <XMLThreatProtection name="XTP">
          <ValueLimits>
            <Text>15</Text>
          </ValueLimits>
        </XMLThreatProtection>
        """
      And a proxy "xtp" with base path "/xtp" that runs "XTP" on the request
      And the inline bundle is deployed to "test"

    Scenario: A document within <Text>15</Text> reaches the backend
      When I send POST /xtp with body:
        """
        <book category="WEB">
           <title>Learning XML</title>
           <author>Erik T. Ray</author>
           <year>2003</year>
        </book>
        """
      Then the response status is 200
      And the backend received 1 request

    Scenario: A document over <Text>15</Text> is rejected with ExecutionFailed
      When I send POST /xtp with body:
        """
        <book category="WEB">
           <title>Learning XML</title>
           <author>Erik T. Ray and others</author>
           <year>2003</year>
        </book>
        """
      Then the response status is 500
      And the fault code is "steps.xmlthreatprotection.ExecutionFailed"
      And the fault name is "ExecutionFailed"
      And the backend received 0 requests

    @assumed
    # Assumed: the page gives the shape of the fault string only; the wording "Exceeded text length" and the line (where the offending node starts) are this gateway's
    Scenario: The fault string for <Text>15</Text> names the limit and the line
      When I send POST /xtp with body:
        """
        <book category="WEB">
           <title>Learning XML</title>
           <author>Erik T. Ray and others</author>
           <year>2003</year>
        </book>
        """
      Then the fault string is "XMLThreatProtection[XTP]: Execution failed. reason: XMLThreatProtection[XTP]: Exceeded text length at line 3"

  # Apigee: reference/policies/xml-threat-protection-policy#valuelimitsattributeelement
  # Apigee: reference/policies/xml-threat-protection-policy#runtime-errors
  Rule: An attribute value may have at most <ValueLimits>/<Attribute> characters

    Background:
      Given this policy XML:
        """
        <XMLThreatProtection name="XTP">
          <ValueLimits>
            <Attribute>10</Attribute>
          </ValueLimits>
        </XMLThreatProtection>
        """
      And a proxy "xtp" with base path "/xtp" that runs "XTP" on the request
      And the inline bundle is deployed to "test"

    Scenario: A document within <Attribute>10</Attribute> reaches the backend
      When I send POST /xtp with body:
        """
        <book category="WEB">
           <title>Learning XML</title>
           <author>Erik T. Ray</author>
           <year>2003</year>
        </book>
        """
      Then the response status is 200
      And the backend received 1 request

    Scenario: A document over <Attribute>10</Attribute> is rejected with ExecutionFailed
      When I send POST /xtp with body:
        """
        <book category="WEB DEVELOPMENT">
           <title>Learning XML</title>
           <author>Erik T. Ray</author>
           <year>2003</year>
        </book>
        """
      Then the response status is 500
      And the fault code is "steps.xmlthreatprotection.ExecutionFailed"
      And the fault name is "ExecutionFailed"
      And the backend received 0 requests

    @assumed
    # Assumed: the page gives the shape of the fault string only; the wording "Exceeded attribute value length" and the line (where the offending node starts) are this gateway's
    Scenario: The fault string for <Attribute>10</Attribute> names the limit and the line
      When I send POST /xtp with body:
        """
        <book category="WEB DEVELOPMENT">
           <title>Learning XML</title>
           <author>Erik T. Ray</author>
           <year>2003</year>
        </book>
        """
      Then the fault string is "XMLThreatProtection[XTP]: Execution failed. reason: XMLThreatProtection[XTP]: Exceeded attribute value length at line 1"

  # Apigee: reference/policies/xml-threat-protection-policy#valuelimitsnamespaceurielement
  # Apigee: reference/policies/xml-threat-protection-policy#runtime-errors
  Rule: A namespace URI may have at most <ValueLimits>/<NamespaceURI> characters

    Background:
      Given this policy XML:
        """
        <XMLThreatProtection name="XTP">
          <ValueLimits>
            <NamespaceURI>10</NamespaceURI>
          </ValueLimits>
        </XMLThreatProtection>
        """
      And a proxy "xtp" with base path "/xtp" that runs "XTP" on the request
      And the inline bundle is deployed to "test"

    Scenario: A document within <NamespaceURI>10</NamespaceURI> reaches the backend
      When I send POST /xtp with body:
        """
        <ns1:myelem xmlns:ns1="urn:ns1"/>
        """
      Then the response status is 200
      And the backend received 1 request

    Scenario: A document over <NamespaceURI>10</NamespaceURI> is rejected with ExecutionFailed
      When I send POST /xtp with body:
        """
        <ns1:myelem xmlns:ns1="http://ns1.com"/>
        """
      Then the response status is 500
      And the fault code is "steps.xmlthreatprotection.ExecutionFailed"
      And the fault name is "ExecutionFailed"
      And the backend received 0 requests

    @assumed
    # Assumed: the page gives the shape of the fault string only; the wording "Exceeded namespace URI length" and the line (where the offending node starts) are this gateway's
    Scenario: The fault string for <NamespaceURI>10</NamespaceURI> names the limit and the line
      When I send POST /xtp with body:
        """
        <ns1:myelem xmlns:ns1="http://ns1.com"/>
        """
      Then the fault string is "XMLThreatProtection[XTP]: Execution failed. reason: XMLThreatProtection[XTP]: Exceeded namespace URI length at line 1"

  # Apigee: reference/policies/xml-threat-protection-policy#valuelimitscommentelement
  # Apigee: reference/policies/xml-threat-protection-policy#runtime-errors
  Rule: A comment may have at most <ValueLimits>/<Comment> characters

    Background:
      Given this policy XML:
        """
        <XMLThreatProtection name="XTP">
          <ValueLimits>
            <Comment>10</Comment>
          </ValueLimits>
        </XMLThreatProtection>
        """
      And a proxy "xtp" with base path "/xtp" that runs "XTP" on the request
      And the inline bundle is deployed to "test"

    Scenario: A document within <Comment>10</Comment> reaches the backend
      When I send POST /xtp with body:
        """
        <book category="WEB">
           <!-- a comment -->
           <title>Learning XML</title>
           <author>Erik T. Ray</author>
           <year>2003</year>
        </book>
        """
      Then the response status is 200
      And the backend received 1 request

    Scenario: A document over <Comment>10</Comment> is rejected with ExecutionFailed
      When I send POST /xtp with body:
        """
        <book category="WEB">
           <!-- This is a comment -->
           <title>Learning XML</title>
           <author>Erik T. Ray</author>
           <year>2003</year>
        </book>
        """
      Then the response status is 500
      And the fault code is "steps.xmlthreatprotection.ExecutionFailed"
      And the fault name is "ExecutionFailed"
      And the backend received 0 requests

    @assumed
    # Assumed: the page gives the shape of the fault string only; the wording "Exceeded comment length" and the line (where the offending node starts) are this gateway's
    Scenario: The fault string for <Comment>10</Comment> names the limit and the line
      When I send POST /xtp with body:
        """
        <book category="WEB">
           <!-- This is a comment -->
           <title>Learning XML</title>
           <author>Erik T. Ray</author>
           <year>2003</year>
        </book>
        """
      Then the fault string is "XMLThreatProtection[XTP]: Execution failed. reason: XMLThreatProtection[XTP]: Exceeded comment length at line 2"

  # Apigee: reference/policies/xml-threat-protection-policy#valuelimitsprocessinginstructiondataelement
  # Apigee: reference/policies/xml-threat-protection-policy#runtime-errors
  Rule: Processing instruction data may have at most <ValueLimits>/<ProcessingInstructionData> characters

    Background:
      Given this policy XML:
        """
        <XMLThreatProtection name="XTP">
          <ValueLimits>
            <ProcessingInstructionData>10</ProcessingInstructionData>
          </ValueLimits>
        </XMLThreatProtection>
        """
      And a proxy "xtp" with base path "/xtp" that runs "XTP" on the request
      And the inline bundle is deployed to "test"

    Scenario: A document within <ProcessingInstructionData>10</ProcessingInstructionData> reaches the backend
      When I send POST /xtp with body:
        """
        <?xml-stylesheet href="a.xsl"?>
        <book/>
        """
      Then the response status is 200
      And the backend received 1 request

    Scenario: A document over <ProcessingInstructionData>10</ProcessingInstructionData> is rejected with ExecutionFailed
      When I send POST /xtp with body:
        """
        <?xml-stylesheet type="text/xsl" href="style.xsl"?>
        <book/>
        """
      Then the response status is 500
      And the fault code is "steps.xmlthreatprotection.ExecutionFailed"
      And the fault name is "ExecutionFailed"
      And the backend received 0 requests

    @assumed
    # Assumed: the page gives the shape of the fault string only; the wording "Exceeded processing instruction data length" and the line (where the offending node starts) are this gateway's
    Scenario: The fault string for <ProcessingInstructionData>10</ProcessingInstructionData> names the limit and the line
      When I send POST /xtp with body:
        """
        <?xml-stylesheet type="text/xsl" href="style.xsl"?>
        <book/>
        """
      Then the fault string is "XMLThreatProtection[XTP]: Execution failed. reason: XMLThreatProtection[XTP]: Exceeded processing instruction data length at line 1"

  # Apigee: reference/policies/xml-threat-protection-policy#structurallimitsattributecountperelementelement
  Scenario: Attributes that define namespaces are not counted as attributes
    Given this policy XML:
      """
      <XMLThreatProtection name="XTP">
        <StructureLimits>
          <AttributeCountPerElement>2</AttributeCountPerElement>
        </StructureLimits>
      </XMLThreatProtection>
      """
    And a proxy "xtp" with base path "/xtp" that runs "XTP" on the request
    And the inline bundle is deployed to "test"
    When I send POST /xtp with body:
      """
      <e1 attr1="val1" attr2="val2">
          <e2 xmlns="http://apigee.com" xmlns:yahoo="http://yahoo.com" one="1" yahoo:two="2"/>
      </e1>
      """
    Then the response status is 200

  # Apigee: reference/policies/xml-threat-protection-policy#structurallimitsnamespacecountperelementelement
  Scenario: Namespaces are counted on the element that defines them, not on its children
    Given this policy XML:
      """
      <XMLThreatProtection name="XTP">
        <StructureLimits>
          <NamespaceCountPerElement>2</NamespaceCountPerElement>
        </StructureLimits>
      </XMLThreatProtection>
      """
    And a proxy "xtp" with base path "/xtp" that runs "XTP" on the request
    And the inline bundle is deployed to "test"
    When I send POST /xtp with body:
      """
      <e1 xmlns="http://apigee.com" xmlns:yahoo="http://yahoo.com">
          <e2 xmlns:a="urn:a" xmlns:b="urn:b" one="1" yahoo:two="2"/>
      </e1>
      """
    Then the response status is 200

  # Apigee: reference/policies/xml-threat-protection-policy#structurallimitschildcountelement-attributes
  Rule: <ChildCount> counts comments, elements, processing instructions and text unless told otherwise

    # The body below has four children in <a>: a comment, a processing
    # instruction, an element and a text node.

    Scenario: By default every kind of child is counted
      Given this policy XML:
        """
        <XMLThreatProtection name="XTP">
          <StructureLimits>
            <ChildCount>3</ChildCount>
          </StructureLimits>
        </XMLThreatProtection>
        """
      And a proxy "xtp" with base path "/xtp" that runs "XTP" on the request
      And the inline bundle is deployed to "test"
      When I send POST /xtp with body:
        """
        <a><!-- c --><?p d?><b/>text</a>
        """
      Then the response status is 500
      And the fault code is "steps.xmlthreatprotection.ExecutionFailed"

    Scenario: includeComment="false" leaves comments out of the count
      Given this policy XML:
        """
        <XMLThreatProtection name="XTP">
          <StructureLimits>
            <ChildCount includeComment="false">3</ChildCount>
          </StructureLimits>
        </XMLThreatProtection>
        """
      And a proxy "xtp" with base path "/xtp" that runs "XTP" on the request
      And the inline bundle is deployed to "test"
      When I send POST /xtp with body:
        """
        <a><!-- c --><?p d?><b/>text</a>
        """
      Then the response status is 200
      When I send POST /xtp with body:
        """
        <a><!-- c --><?p d?><b/>text<b/></a>
        """
      Then the response status is 500

    Scenario: includeElement="false" leaves elements out of the count
      Given this policy XML:
        """
        <XMLThreatProtection name="XTP">
          <StructureLimits>
            <ChildCount includeElement="false">3</ChildCount>
          </StructureLimits>
        </XMLThreatProtection>
        """
      And a proxy "xtp" with base path "/xtp" that runs "XTP" on the request
      And the inline bundle is deployed to "test"
      When I send POST /xtp with body:
        """
        <a><!-- c --><?p d?><b/>text</a>
        """
      Then the response status is 200
      When I send POST /xtp with body:
        """
        <a><!-- c --><?p d?><b/>text<!-- e --></a>
        """
      Then the response status is 500

    # The element reference writes the attribute includeProcessingInstruction,
    # the attribute table includeProcessingInstructions; both are read.
    # Apigee: reference/policies/xml-threat-protection-policy#elementreference
    Scenario: includeProcessingInstruction="false" leaves processing instructions out of the count
      Given this policy XML:
        """
        <XMLThreatProtection name="XTP">
          <StructureLimits>
            <ChildCount includeProcessingInstruction="false">3</ChildCount>
          </StructureLimits>
        </XMLThreatProtection>
        """
      And a proxy "xtp" with base path "/xtp" that runs "XTP" on the request
      And the inline bundle is deployed to "test"
      When I send POST /xtp with body:
        """
        <a><!-- c --><?p d?><b/>text</a>
        """
      Then the response status is 200
      When I send POST /xtp with body:
        """
        <a><!-- c --><?p d?><b/>text<b/></a>
        """
      Then the response status is 500

    Scenario: includeProcessingInstructions="false", as the attribute table spells it, does the same
      Given this policy XML:
        """
        <XMLThreatProtection name="XTP">
          <StructureLimits>
            <ChildCount includeProcessingInstructions="false">3</ChildCount>
          </StructureLimits>
        </XMLThreatProtection>
        """
      And a proxy "xtp" with base path "/xtp" that runs "XTP" on the request
      And the inline bundle is deployed to "test"
      When I send POST /xtp with body:
        """
        <a><!-- c --><?p d?><b/>text</a>
        """
      Then the response status is 200

    Scenario: includeText="false" leaves text out of the count
      Given this policy XML:
        """
        <XMLThreatProtection name="XTP">
          <StructureLimits>
            <ChildCount includeText="false">3</ChildCount>
          </StructureLimits>
        </XMLThreatProtection>
        """
      And a proxy "xtp" with base path "/xtp" that runs "XTP" on the request
      And the inline bundle is deployed to "test"
      When I send POST /xtp with body:
        """
        <a><!-- c --><?p d?><b/>text</a>
        """
      Then the response status is 200
      When I send POST /xtp with body:
        """
        <a><!-- c --><?p d?><b/>text<b/></a>
        """
      Then the response status is 500

    @assumed
    # Assumed: the page does not say whether the whitespace between child elements is a text child; whitespace-only text is not counted
    Scenario: The line breaks and indentation between child elements are not counted as text
      Given this policy XML:
        """
        <XMLThreatProtection name="XTP">
          <StructureLimits>
            <ChildCount>3</ChildCount>
          </StructureLimits>
        </XMLThreatProtection>
        """
      And a proxy "xtp" with base path "/xtp" that runs "XTP" on the request
      And the inline bundle is deployed to "test"
      When I send POST /xtp with body:
        """
        <book category="WEB">
           <title>Learning XML</title>
           <author>Erik T. Ray</author>
           <year>2003</year>
        </book>
        """
      Then the response status is 200

  # Apigee: reference/policies/xml-threat-protection-policy#namelimitselementelement
  # Apigee: reference/policies/xml-threat-protection-policy#structurallimitsnodedepthelement
  # Apigee: reference/policies/xml-threat-protection-policy#valuelimitstextelement
  Rule: A limit that is not given, or is -1, is not enforced

    Scenario: A policy with no limits lets any well-formed document through
      Given this policy XML:
        """
        <XMLThreatProtection name="XTP"/>
        """
      And a proxy "xtp" with base path "/xtp" that runs "XTP" on the request
      And the inline bundle is deployed to "test"
      When I send POST /xtp with body:
        """
        <?a-rather-long-processing-instruction-target with rather long processing instruction data?>
        <a-rather-long-element-name a-rather-long-attribute-name="a rather long attribute value" b="2" c="3" d="4"
            xmlns:a-rather-long-prefix="http://a.rather.long.namespace.example.com/uri" xmlns:b="urn:b" xmlns:c="urn:c">
          <!-- a rather long comment, longer than any limit used on this page -->
          <l2><l3><l4><l5><l6><l7>a rather long text, longer than any limit used on this page</l7></l6></l5></l4></l3></l2>
          <c/><c/><c/><c/><c/>
        </a-rather-long-element-name>
        """
      Then the response status is 200
      And the backend received 1 request

    Scenario: Every limit written as -1 lets the same document through
      Given this policy XML:
        """
        <XMLThreatProtection name="XTP">
          <NameLimits>
            <Element>-1</Element>
            <Attribute>-1</Attribute>
            <NamespacePrefix>-1</NamespacePrefix>
            <ProcessingInstructionTarget>-1</ProcessingInstructionTarget>
          </NameLimits>
          <StructureLimits>
            <NodeDepth>-1</NodeDepth>
            <AttributeCountPerElement>-1</AttributeCountPerElement>
            <NamespaceCountPerElement>-1</NamespaceCountPerElement>
            <ChildCount>-1</ChildCount>
          </StructureLimits>
          <ValueLimits>
            <Text>-1</Text>
            <Attribute>-1</Attribute>
            <NamespaceURI>-1</NamespaceURI>
            <Comment>-1</Comment>
            <ProcessingInstructionData>-1</ProcessingInstructionData>
          </ValueLimits>
        </XMLThreatProtection>
        """
      And a proxy "xtp" with base path "/xtp" that runs "XTP" on the request
      And the inline bundle is deployed to "test"
      When I send POST /xtp with body:
        """
        <?a-rather-long-processing-instruction-target with rather long processing instruction data?>
        <a-rather-long-element-name a-rather-long-attribute-name="a rather long attribute value" b="2" c="3" d="4"
            xmlns:a-rather-long-prefix="http://a.rather.long.namespace.example.com/uri" xmlns:b="urn:b" xmlns:c="urn:c">
          <!-- a rather long comment, longer than any limit used on this page -->
          <l2><l3><l4><l5><l6><l7>a rather long text, longer than any limit used on this page</l7></l6></l5></l4></l3></l2>
          <c/><c/><c/><c/><c/>
        </a-rather-long-element-name>
        """
      Then the response status is 200

    @assumed
    # Assumed: the page names -1 only; a limit of 0 is enforced as written, so nothing of that kind is allowed
    Scenario: A limit of 0 is enforced as written
      Given this policy XML:
        """
        <XMLThreatProtection name="XTP">
          <StructureLimits>
            <AttributeCountPerElement>0</AttributeCountPerElement>
          </StructureLimits>
        </XMLThreatProtection>
        """
      And a proxy "xtp" with base path "/xtp" that runs "XTP" on the request
      And the inline bundle is deployed to "test"
      When I send POST /xtp with body:
        """
        <book><title>Learning XML</title></book>
        """
      Then the response status is 200
      When I send POST /xtp with body:
        """
        <book category="WEB"/>
        """
      Then the response status is 500
      And the fault code is "steps.xmlthreatprotection.ExecutionFailed"

  # Apigee: reference/policies/xml-threat-protection-policy#errorcodes
  Rule: The policy executes only if the Content-Type is application/xml

    Background:
      Given this policy XML:
        """
        <XMLThreatProtection name="XTP">
          <NameLimits>
            <Element>3</Element>
          </NameLimits>
        </XMLThreatProtection>
        """
      And a proxy "xtp" with base path "/xtp" that runs "XTP" on the request
      And the inline bundle is deployed to "test"

    Scenario: A payload with another Content-Type is not screened
      Given the request header "Content-Type" is "text/plain"
      When I send POST /xtp with body:
        """
        <book><title>Learning XML</title></book>
        """
      Then the response status is 200
      And the backend received 1 request

    Scenario: A payload sent as text/xml is not screened either
      Given the request header "Content-Type" is "text/xml"
      When I send POST /xtp with body:
        """
        <book><title>Learning XML</title></book>
        """
      Then the response status is 200

    @assumed
    # Assumed: the page names the media type only; parameters after it and the case of its letters do not matter
    Scenario: A charset parameter after application/xml does not stop the screening
      Given the request header "Content-Type" is "Application/XML; charset=UTF-8"
      When I send POST /xtp with body:
        """
        <book><title>Learning XML</title></book>
        """
      Then the response status is 500
      And the fault code is "steps.xmlthreatprotection.ExecutionFailed"

    @assumed
    # Assumed: the page does not mention a message without a payload; there is nothing to screen, so it passes
    Scenario: A request without a payload passes
      When I send GET /xtp
      Then the response status is 200

  # Apigee: reference/policies/xml-threat-protection-policy#sourceelement
  Rule: <Source> names the message to screen

    Background:
      Given the backend responds with the header "Content-Type" set to "application/xml"
      And the backend responds with the body:
        """
        <reply><publication_year>2003</publication_year></reply>
        """

    Scenario: Without <Source> the request is screened
      Given this policy XML:
        """
        <XMLThreatProtection name="XTP">
          <NameLimits>
            <Element>10</Element>
          </NameLimits>
        </XMLThreatProtection>
        """
      And a proxy "xtp" with base path "/xtp" that runs "XTP" on the request
      And the inline bundle is deployed to "test"
      When I send POST /xtp with body:
        """
        <book><title>Learning XML</title></book>
        """
      Then the response status is 200
      When I send POST /xtp with body:
        """
        <book><publication_year>2003</publication_year></book>
        """
      Then the response status is 500
      And the fault code is "steps.xmlthreatprotection.ExecutionFailed"

    Scenario: <Source>response</Source> screens the response
      Given this policy XML:
        """
        <XMLThreatProtection name="XTP">
          <Source>response</Source>
          <NameLimits>
            <Element>10</Element>
          </NameLimits>
        </XMLThreatProtection>
        """
      And a proxy "xtp" with base path "/xtp" that runs "" on the request and "XTP" on the response
      And the inline bundle is deployed to "test"
      When I send POST /xtp with body:
        """
        <book><title>Learning XML</title></book>
        """
      Then the response status is 500
      And the fault code is "steps.xmlthreatprotection.ExecutionFailed"
      And the backend received 1 request

    Scenario: <Source>message</Source> screens the request in the request flow
      Given this policy XML:
        """
        <XMLThreatProtection name="XTP">
          <Source>message</Source>
          <NameLimits>
            <Element>10</Element>
          </NameLimits>
        </XMLThreatProtection>
        """
      And a proxy "xtp" with base path "/xtp" that runs "XTP" on the request
      And the inline bundle is deployed to "test"
      When I send POST /xtp with body:
        """
        <book><publication_year>2003</publication_year></book>
        """
      Then the response status is 500
      And the fault code is "steps.xmlthreatprotection.ExecutionFailed"
      And the backend received 0 requests

    Scenario: <Source>message</Source> screens the response in the response flow
      Given this policy XML:
        """
        <XMLThreatProtection name="XTP">
          <Source>message</Source>
          <NameLimits>
            <Element>10</Element>
          </NameLimits>
        </XMLThreatProtection>
        """
      And a proxy "xtp" with base path "/xtp" that runs "" on the request and "XTP" on the response
      And the inline bundle is deployed to "test"
      When I send POST /xtp with body:
        """
        <book><title>Learning XML</title></book>
        """
      Then the response status is 500
      And the fault code is "steps.xmlthreatprotection.ExecutionFailed"
      And the backend received 1 request

  # Apigee: reference/policies/xml-threat-protection-policy#runtime-errors
  Rule: The documented runtime errors

    Scenario: A payload that is not a valid XML document is rejected with InvalidXMLPayload
      Given this policy XML:
        """
        <XMLThreatProtection name="XTP">
          <NameLimits>
            <Element>10</Element>
          </NameLimits>
        </XMLThreatProtection>
        """
      And a proxy "xtp" with base path "/xtp" that runs "XTP" on the request
      And the inline bundle is deployed to "test"
      When I send POST /xtp with body:
        """
        <book><title>Learning XML</book>
        """
      Then the response status is 500
      And the fault code is "steps.xmlthreatprotection.InvalidXMLPayload"
      And the fault name is "InvalidXMLPayload"
      And the backend received 0 requests

    @assumed
    # Assumed: the page gives no fault string for InvalidXMLPayload; it follows the shape of the documented example, with the parser's reason
    Scenario: The InvalidXMLPayload fault string carries the parser's reason
      Given this policy XML:
        """
        <XMLThreatProtection name="XTP"/>
        """
      And a proxy "xtp" with base path "/xtp" that runs "XTP" on the request
      And the inline bundle is deployed to "test"
      When I send POST /xtp with body:
        """
        {"not": "xml"}
        """
      Then the fault code is "steps.xmlthreatprotection.InvalidXMLPayload"
      And the response body contains "XMLThreatProtection[XTP]: Execution failed. reason: XMLThreatProtection[XTP]: Invalid XML payload: "

    @assumed
    # Assumed: the page does not mention document type declarations; one is refused, with or without limits, as ExecutionFailed (the document may be valid XML, so it is not InvalidXMLPayload)
    Scenario: A payload with a document type declaration is rejected with ExecutionFailed
      Given this policy XML:
        """
        <XMLThreatProtection name="XTP"/>
        """
      And a proxy "xtp" with base path "/xtp" that runs "XTP" on the request
      And the inline bundle is deployed to "test"
      When I send POST /xtp with body:
        """
        <?xml version="1.0"?>
        <!DOCTYPE lolz [
          <!ENTITY lol "lol">
          <!ENTITY lol2 "&lol;&lol;&lol;&lol;&lol;&lol;&lol;&lol;&lol;&lol;">
        ]>
        <lolz>&lol2;</lolz>
        """
      Then the response status is 500
      And the fault code is "steps.xmlthreatprotection.ExecutionFailed"
      And the fault string is "XMLThreatProtection[XTP]: Execution failed. reason: XMLThreatProtection[XTP]: Document type declaration is not allowed at line 2"
      And the backend received 0 requests

    Scenario: <Source>response</Source> in the request flow is out of scope: SourceUnavailable
      Given this policy XML:
        """
        <XMLThreatProtection name="XTP">
          <Source>response</Source>
        </XMLThreatProtection>
        """
      And a proxy "xtp" with base path "/xtp" that runs "XTP" on the request
      And the inline bundle is deployed to "test"
      When I send POST /xtp with body:
        """
        <book/>
        """
      Then the response status is 500
      And the fault code is "steps.xmlthreatprotection.SourceUnavailable"
      And the fault name is "SourceUnavailable"

    Scenario: A <Source> that is not request, response or message is SourceUnavailable
      Given this policy XML:
        """
        <XMLThreatProtection name="XTP">
          <Source>calloutResponse</Source>
        </XMLThreatProtection>
        """
      And a proxy "xtp" with base path "/xtp" that runs "XTP" on the request
      And the inline bundle is deployed to "test"
      When I send POST /xtp with body:
        """
        <book/>
        """
      Then the response status is 500
      And the fault code is "steps.xmlthreatprotection.SourceUnavailable"

    Scenario: A <Source> that names a variable which is not a message is NonMessageVariable
      Given this policy XML:
        """
        <AssignMessage name="AM-Text">
          <AssignVariable>
            <Name>just.text</Name>
            <Value>&lt;book/&gt;</Value>
          </AssignVariable>
        </AssignMessage>
        """
      And this policy XML:
        """
        <XMLThreatProtection name="XTP">
          <Source>just.text</Source>
        </XMLThreatProtection>
        """
      And a proxy "xtp" with base path "/xtp" that runs "AM-Text, XTP" on the request
      And the inline bundle is deployed to "test"
      When I send POST /xtp with body:
        """
        <book/>
        """
      Then the response status is 500
      And the fault code is "steps.xmlthreatprotection.NonMessageVariable"
      And the fault name is "NonMessageVariable"

    @assumed
    # Assumed: the page gives no fault strings for these two; they follow JSONThreatProtection's wording in this gateway
    Scenario: The fault strings of SourceUnavailable and NonMessageVariable name the source
      Given this policy XML:
        """
        <AssignMessage name="AM-Text">
          <AssignVariable>
            <Name>just.text</Name>
            <Value>text</Value>
          </AssignVariable>
        </AssignMessage>
        """
      And this policy XML:
        """
        <XMLThreatProtection name="XTP-Text">
          <Source>just.text</Source>
        </XMLThreatProtection>
        """
      And a proxy "xtp" with base path "/xtp" that runs "AM-Text, XTP-Text" on the request
      And the inline bundle is deployed to "test"
      When I send GET /xtp
      Then the fault string is "XMLThreatProtection[XTP-Text]: Variable just.text does not resolve to a Message"
      Given this policy XML:
        """
        <XMLThreatProtection name="XTP-Response">
          <Source>response</Source>
        </XMLThreatProtection>
        """
      And a proxy "xtp2" with base path "/xtp2" that runs "XTP-Response" on the request
      And the inline bundle is deployed to "test"
      When I send GET /xtp2
      Then the fault string is "XMLThreatProtection[XTP-Response]: Source response is not available"

  # Apigee: reference/policies/xml-threat-protection-policy#fault-variables
  Rule: Fault variables

    Background:
      Given this policy XML:
        """
        <XMLThreatProtection name="XPT-SecureRequest">
          <NameLimits>
            <Element>10</Element>
          </NameLimits>
        </XMLThreatProtection>
        """

    # Apigee: reference/policies/xml-threat-protection-policy#example-error-response
    Scenario: The error response has the documented shape
      Given a proxy "xtp" with base path "/xtp" that runs "XPT-SecureRequest" on the request
      And the inline bundle is deployed to "test"
      When I send POST /xtp with body:
        """
        <book>
          <publication_year>2003</publication_year>
        </book>
        """
      Then the response status is 500
      And the response JSON at "fault.detail.errorcode" is "steps.xmlthreatprotection.ExecutionFailed"
      And the response body contains "XMLThreatProtection[XPT-SecureRequest]: Execution failed. reason: XMLThreatProtection[XPT-SecureRequest]: Exceeded "
      And the response body contains " at line 2"

    # Apigee: reference/policies/xml-threat-protection-policy#example-fault-rule
    Scenario: The documented fault rule runs on fault.name and xmlattack.XPT-SecureRequest.failed
      Given this policy XML:
        """
        <AssignMessage name="AM-CustomErrorResponse">
          <Set>
            <StatusCode>400</StatusCode>
            <Payload contentType="text/plain">blocked: {fault.name}, failed: {xmlattack.XPT-SecureRequest.failed}</Payload>
          </Set>
          <AssignTo createNew="false" transport="http" type="response"/>
        </AssignMessage>
        """
      And a proxy "xtp" with base path "/xtp" that runs "XPT-SecureRequest" on the request
      And this proxy endpoint XML:
        """
        <ProxyEndpoint name="default">
          <FaultRules>
            <FaultRule name="XML Threat Protection Policy Faults">
                <Step>
                    <Name>AM-CustomErrorResponse</Name>
                    <Condition>(fault.name Matches "ExecutionFailed") </Condition>
                </Step>
                <Condition>(xmlattack.XPT-SecureRequest.failed = true) </Condition>
            </FaultRule>
          </FaultRules>
          <PreFlow name="PreFlow">
            <Request>
              <Step>
                <Name>XPT-SecureRequest</Name>
              </Step>
            </Request>
            <Response/>
          </PreFlow>
          <HTTPProxyConnection>
            <BasePath>/xtp</BasePath>
          </HTTPProxyConnection>
          <RouteRule name="default">
            <TargetEndpoint>default</TargetEndpoint>
          </RouteRule>
        </ProxyEndpoint>
        """
      And the inline bundle is deployed to "test"
      When I send POST /xtp with body:
        """
        <book><publication_year>2003</publication_year></book>
        """
      Then the response status is 400
      And the response body is "blocked: ExecutionFailed, failed: true"
      When I send POST /xtp with body:
        """
        <book><year>2003</year></book>
        """
      Then the response status is 200

    Scenario: The variable is set for the other runtime errors too
      Given this policy XML:
        """
        <XMLThreatProtection continueOnError="true" name="XPT-SecureRequest">
          <NameLimits>
            <Element>10</Element>
          </NameLimits>
        </XMLThreatProtection>
        """
      And this policy XML:
        """
        <AssignMessage name="AM-Show">
          <Set>
            <Headers>
              <Header name="X-Failed">{xmlattack.XPT-SecureRequest.failed}</Header>
            </Headers>
          </Set>
          <IgnoreUnresolvedVariables>true</IgnoreUnresolvedVariables>
          <AssignTo createNew="false" transport="http" type="response"/>
        </AssignMessage>
        """
      And a proxy "xtp" with base path "/xtp" that runs "XPT-SecureRequest" on the request and "AM-Show" on the response
      And the inline bundle is deployed to "test"
      When I send POST /xtp with body:
        """
        <book><title>not closed</book>
        """
      Then the response status is 200
      And the response header "X-Failed" is "true"

  # Apigee: reference/policies/xml-threat-protection-policy#xmlthreatprotectionattributes
  Rule: The attributes common to all policies

    Scenario: continueOnError="true" lets the flow continue after the policy fails
      Given this policy XML:
        """
        <XMLThreatProtection continueOnError="true" name="XTP">
          <NameLimits>
            <Element>3</Element>
          </NameLimits>
        </XMLThreatProtection>
        """
      And a proxy "xtp" with base path "/xtp" that runs "XTP" on the request
      And the inline bundle is deployed to "test"
      When I send POST /xtp with body:
        """
        <book><title>Learning XML</title></book>
        """
      Then the response status is 200
      And the backend received 1 request

    Scenario: enabled="false" turns the policy off
      Given this policy XML:
        """
        <XMLThreatProtection enabled="false" name="XTP">
          <NameLimits>
            <Element>3</Element>
          </NameLimits>
        </XMLThreatProtection>
        """
      And a proxy "xtp" with base path "/xtp" that runs "XTP" on the request
      And the inline bundle is deployed to "test"
      When I send POST /xtp with body:
        """
        <book><title>Learning XML</title></book>
        """
      Then the response status is 200
      And the backend received 1 request

  # The page lists no deployment errors ("None"); these are this gateway's own checks.
  @gateway-only
  Rule: What the gateway cannot honour is named, never ignored

    Scenario: A limit that is not a whole number is refused at deployment
      Given this policy XML:
        """
        <XMLThreatProtection name="XTP">
          <NameLimits>
            <Element>ten</Element>
          </NameLimits>
        </XMLThreatProtection>
        """
      And a proxy "xtp" with base path "/xtp" that runs "XTP" on the request
      When I deploy the inline bundle to "test"
      Then the deployment is refused
      And the deployment error mentions "Element"

    Scenario: A <ChildCount> attribute that is not true or false is refused at deployment
      Given this policy XML:
        """
        <XMLThreatProtection name="XTP">
          <StructureLimits>
            <ChildCount includeText="sometimes">3</ChildCount>
          </StructureLimits>
        </XMLThreatProtection>
        """
      And a proxy "xtp" with base path "/xtp" that runs "XTP" on the request
      When I deploy the inline bundle to "test"
      Then the deployment is refused
      And the deployment error mentions "includeText"

    # The page's headings write <StructuralLimits>; its XML, and Apigee, use <StructureLimits>.
    Scenario: An element the policy does not read is named by migrate-check
      Given this policy XML:
        """
        <XMLThreatProtection name="XTP">
          <StructuralLimits>
            <NodeDepth>5</NodeDepth>
          </StructuralLimits>
        </XMLThreatProtection>
        """
      And a proxy "xtp" with base path "/xtp" that runs "XTP" on the request
      When I run migrate-check on the inline bundle
      Then the migration report lists "XTP" as "partially supported"
      And the migration report mentions "XMLThreatProtection/StructuralLimits"
      And the migrate-check exit code is 1

    Scenario: The policy works the same from the YAML form of the bundle
      Given this policy XML:
        """
        <XMLThreatProtection name="XTP">
          <StructureLimits>
            <ChildCount includeText="false">1</ChildCount>
          </StructureLimits>
          <ValueLimits>
            <Text>5</Text>
          </ValueLimits>
        </XMLThreatProtection>
        """
      And a proxy "xtp" with base path "/xtp" that runs "XTP" on the request
      And the inline bundle is converted to YAML and deployed to "test"
      When I send POST /xtp with body:
        """
        <a>12345<b/></a>
        """
      Then the response status is 200
      When I send POST /xtp with body:
        """
        <a>123456<b/></a>
        """
      Then the response status is 500
      And the fault code is "steps.xmlthreatprotection.ExecutionFailed"
