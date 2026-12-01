Feature: ExtractVariables takes values out of the path, parameters, headers and variables
  The policy applies a pattern to a part of a message, or to a variable, and
  sets a flow variable for every {name} in the pattern that matches. The
  payload forms (JSONPayload, XMLPayload) are in extract_variables_payload.feature,
  the faults and deployment errors in extract_variables_errors.feature.

  Rule: URIPath

    # Apigee: reference/policies/extract-variables-policy#uris
    # Apigee: reference/policies/extract-variables-policy#scope
    Scenario: The documented URI sample sets urirequest.id from the path after the base path
      Given this policy XML:
        """
        <ExtractVariables name="ExtractVariables-1">
           <DisplayName>Extract a portion of the url path</DisplayName>
           <Source>request</Source>
           <URIPath>
              <Pattern ignoreCase="true">/accounts/{id}</Pattern>
           </URIPath>
           <VariablePrefix>urirequest</VariablePrefix>
           <IgnoreUnresolvedVariables>true</IgnoreUnresolvedVariables>
        </ExtractVariables>
        """
      And this policy XML:
        """
        <AssignMessage name="AM-Show">
          <Set><Payload contentType="text/plain">id=[{urirequest.id}]</Payload></Set>
          <IgnoreUnresolvedVariables>true</IgnoreUnresolvedVariables>
        </AssignMessage>
        """
      And a proxy "svc1" with base path "/svc1" that runs "ExtractVariables-1" on the request and "AM-Show" on the response
      And the inline bundle is deployed to "test"
      When I send GET /svc1/accounts/12797282
      Then the response body is "id=[12797282]"

    # Apigee: reference/policies/extract-variables-policy#uripathelement-attributes
    Scenario: ignoreCase is false unless set, so a path in another case does not match
      Given this policy XML:
        """
        <ExtractVariables name="EV-Case">
          <URIPath>
            <Pattern>/accounts/{plain}</Pattern>
          </URIPath>
          <URIPath>
            <Pattern ignoreCase="true">/accounts/{relaxed}</Pattern>
          </URIPath>
        </ExtractVariables>
        """
      And this policy XML:
        """
        <AssignMessage name="AM-Show">
          <Set><Payload contentType="text/plain">plain=[{plain}] relaxed=[{relaxed}]</Payload></Set>
          <IgnoreUnresolvedVariables>true</IgnoreUnresolvedVariables>
        </AssignMessage>
        """
      And a proxy "svc1" with base path "/svc1" that runs "EV-Case" on the request and "AM-Show" on the response
      And the inline bundle is deployed to "test"
      When I send GET /svc1/ACCOUNTS/7
      Then the response body is "plain=[] relaxed=[7]"
      When I send GET /svc1/accounts/8
      Then the response body is "plain=[8] relaxed=[8]"

    # Apigee: reference/policies/extract-variables-policy#uripathelement
    Scenario: Of the two documented URIPath patterns the one with more path segments is used
      Given this policy XML:
        """
        <ExtractVariables name="EV-Accounts">
          <URIPath>
             <Pattern ignoreCase="false">/accounts/{id}</Pattern>
             <Pattern ignoreCase="false">/accounts/{id}/transactions/{index}</Pattern>
          </URIPath>
        </ExtractVariables>
        """
      And this policy XML:
        """
        <AssignMessage name="AM-Show">
          <Set><Payload contentType="text/plain">id=[{id}] index=[{index}]</Payload></Set>
          <IgnoreUnresolvedVariables>true</IgnoreUnresolvedVariables>
        </AssignMessage>
        """
      And a proxy "svc1" with base path "/svc1" that runs "EV-Accounts" on the request and "AM-Show" on the response
      And the inline bundle is deployed to "test"
      When I send GET /svc1/accounts/12
      Then the response body is "id=[12] index=[]"
      When I send GET /svc1/accounts/12/transactions/3
      Then the response body is "id=[12] index=[3]"

    # Apigee: reference/policies/extract-variables-policy#uripathelement
    Scenario: URIPath and QueryParam do nothing when the source is a response
      Given this policy XML:
        """
        <ExtractVariables name="EV-OnResponse">
          <Source>response</Source>
          <URIPath>
            <Pattern>/accounts/{id}</Pattern>
          </URIPath>
          <QueryParam name="code">
            <Pattern>{code}</Pattern>
          </QueryParam>
        </ExtractVariables>
        """
      And this policy XML:
        """
        <AssignMessage name="AM-Show">
          <Set><Payload contentType="text/plain">id=[{id}] code=[{code}]</Payload></Set>
          <IgnoreUnresolvedVariables>true</IgnoreUnresolvedVariables>
        </AssignMessage>
        """
      And a proxy "svc1" with base path "/svc1" that runs "" on the request and "EV-OnResponse, AM-Show" on the response
      And the inline bundle is deployed to "test"
      When I send GET /svc1/accounts/12?code=abc
      Then the response status is 200
      And the response body is "id=[] code=[]"

  Rule: Several patterns, several variables and wildcards in a URIPath

    Background:
      Given this policy XML:
        """
        <AssignMessage name="AM-Show">
          <Set><Payload contentType="text/plain">pathSeg=[{urirequest.pathSeg}] pathSeg1=[{urirequest.pathSeg1}] pathSeg2=[{urirequest.pathSeg2}] id=[{id}]</Payload></Set>
          <IgnoreUnresolvedVariables>true</IgnoreUnresolvedVariables>
        </AssignMessage>
        """

    # Apigee: reference/policies/extract-variables-policy#aboutmatchingandvariablecreation-matchinguripathsqueryparametersheadersformparametersandvariables
    Scenario: A single pattern sets the variable to what follows /a/
      Given this policy XML:
        """
        <ExtractVariables name="ExtractVariables-1">
           <Source>request</Source>
           <URIPath>
              <Pattern ignoreCase="true">/a/{pathSeg}</Pattern>
           </URIPath>
           <VariablePrefix>urirequest</VariablePrefix>
           <IgnoreUnresolvedVariables>true</IgnoreUnresolvedVariables>
        </ExtractVariables>
        """
      And a proxy "myco" with base path "/basepath/v1" that runs "ExtractVariables-1" on the request and "AM-Show" on the response
      And the inline bundle is deployed to "test"
      When I send GET /basepath/v1/a/b
      Then the response body is "pathSeg=[b] pathSeg1=[] pathSeg2=[] id=[]"

    # Apigee: reference/policies/extract-variables-policy#specifying-multiple-patterns
    Scenario: With three patterns the matching one with the longest path is used, and none matching sets nothing
      Given this policy XML:
        """
        <ExtractVariables name="ExtractVariables-1">
          <Source>request</Source>
          <URIPath>
            <Pattern ignoreCase="true">/a/{pathSeg}</Pattern>
            <Pattern ignoreCase="true">/a/b/{pathSeg}</Pattern>
            <Pattern ignoreCase="true">/a/b/c/{pathSeg}</Pattern>
          </URIPath>
          <VariablePrefix>urirequest</VariablePrefix>
          <IgnoreUnresolvedVariables>true</IgnoreUnresolvedVariables>
        </ExtractVariables>
        """
      And a proxy "myco" with base path "/basepath/v1" that runs "ExtractVariables-1" on the request and "AM-Show" on the response
      And the inline bundle is deployed to "test"
      When I send GET /basepath/v1/a/b
      Then the response body is "pathSeg=[b] pathSeg1=[] pathSeg2=[] id=[]"
      When I send GET /basepath/v1/a/b/c/d
      Then the response body is "pathSeg=[d] pathSeg1=[] pathSeg2=[] id=[]"
      When I send GET /basepath/v1/x/y
      Then the response body is "pathSeg=[] pathSeg1=[] pathSeg2=[] id=[]"

    # Apigee: reference/policies/extract-variables-policy#specifying-patterns-with-multiple-variables
    Scenario: A pattern with two variables sets both
      Given this policy XML:
        """
        <ExtractVariables name="ExtractVariables-1">
          <Source>request</Source>
          <URIPath>
            <Pattern ignoreCase="true">/a/{pathSeg}</Pattern>
            <Pattern ignoreCase="true">/a/b/{pathSeg}</Pattern>
            <Pattern ignoreCase="true">/a/{pathSeg1}/c/{pathSeg2}</Pattern>
          </URIPath>
          <VariablePrefix>urirequest</VariablePrefix>
          <IgnoreUnresolvedVariables>true</IgnoreUnresolvedVariables>
        </ExtractVariables>
        """
      And a proxy "myco" with base path "/basepath/v1" that runs "ExtractVariables-1" on the request and "AM-Show" on the response
      And the inline bundle is deployed to "test"
      When I send GET /basepath/v1/a/b/c/d
      Then the response body is "pathSeg=[] pathSeg1=[b] pathSeg2=[d] id=[]"

    # Apigee: reference/policies/extract-variables-policy#using-special-characters-in-the-pattern
    Scenario: In a path * matches one segment and ** any number of segments
      Given this policy XML:
        """
        <ExtractVariables name="EV-Wildcards">
          <URIPath>
            <Pattern ignoreCase="true">/a/*/{id}</Pattern>
            <Pattern ignoreCase="true">/a/**/{id}</Pattern>
          </URIPath>
        </ExtractVariables>
        """
      And a proxy "myco" with base path "/basepath/v1" that runs "EV-Wildcards" on the request and "AM-Show" on the response
      And the inline bundle is deployed to "test"
      When I send GET /basepath/v1/a/b/c
      Then the response body is "pathSeg=[] pathSeg1=[] pathSeg2=[] id=[c]"
      When I send GET /basepath/v1/a/foo/bar
      Then the response body is "pathSeg=[] pathSeg1=[] pathSeg2=[] id=[bar]"
      When I send GET /basepath/v1/a/foo/bar/baz/c
      Then the response body is "pathSeg=[] pathSeg1=[] pathSeg2=[] id=[c]"

    # Apigee: reference/policies/extract-variables-policy#using-special-characters-in-the-pattern
    Scenario: A single * does not match two segments
      Given this policy XML:
        """
        <ExtractVariables name="EV-OneSegment">
          <URIPath>
            <Pattern ignoreCase="true">/a/*/{id}</Pattern>
          </URIPath>
        </ExtractVariables>
        """
      And a proxy "myco" with base path "/basepath/v1" that runs "EV-OneSegment" on the request and "AM-Show" on the response
      And the inline bundle is deployed to "test"
      When I send GET /basepath/v1/a/foo/bar/baz/c
      Then the response body is "pathSeg=[] pathSeg1=[] pathSeg2=[] id=[]"

  Rule: QueryParam

    # Apigee: reference/policies/extract-variables-policy#query-params
    Scenario: The documented query parameter sample sets queryinfo.dbncode
      Given this policy XML:
        """
        <ExtractVariables name="ExtractVariables-2">
           <DisplayName>Extract a value from a query parameter</DisplayName>
           <Source>request</Source>
           <QueryParam name="code">
              <Pattern ignoreCase="true">DBN{dbncode}</Pattern>
           </QueryParam>
           <VariablePrefix>queryinfo</VariablePrefix>
           <IgnoreUnresolvedVariables>true</IgnoreUnresolvedVariables>
        </ExtractVariables>
        """
      And this policy XML:
        """
        <AssignMessage async="false" continueOnError="false" enabled="true" name="GetURIPath">
          <DisplayName>GetQP</DisplayName>
          <Set>
           <Payload contentType="text/xml">
            <ExtractQP>{queryinfo.dbncode}</ExtractQP>
           </Payload>
          </Set>
          <IgnoreUnresolvedVariables>true</IgnoreUnresolvedVariables>
          <AssignTo createNew="false" transport="http" type="request"/>
        </AssignMessage>
        """
      And a proxy "accounts" with base path "/accounts" that runs "ExtractVariables-2, GetURIPath" on the request
      And the inline bundle is deployed to "test"
      When I send POST /accounts/12797282?code=DBN88271
      Then the backend received a request with the body:
        """
        <ExtractQP>88271</ExtractQP>
        """

    # Apigee: reference/policies/extract-variables-policy#multiple-parameters
    Scenario: The documented sample reads two query parameters with the same name
      Given this policy XML:
        """
        <ExtractVariables name="ExtractVariables-2">
          <DisplayName>Extract a value from a query parameter</DisplayName>
          <Source>request</Source>
          <QueryParam name="w">
            <Pattern ignoreCase="true">{firstWeather}</Pattern>
          </QueryParam>
          <QueryParam name="w.2">
            <Pattern ignoreCase="true">{secondWeather}</Pattern>
          </QueryParam>
          <VariablePrefix>queryinfo</VariablePrefix>
          <IgnoreUnresolvedVariables>true</IgnoreUnresolvedVariables>
        </ExtractVariables>
        """
      And this policy XML:
        """
        <AssignMessage async="false" continueOnError="false" enabled="true" name="GetURIPath">
          <DisplayName>GetQP</DisplayName>
          <Set>
            <Payload contentType="text/xml">
              <ExtractQP1>{queryinfo.firstWeather}</ExtractQP1>
              <ExtractQP2>{queryinfo.secondWeather}</ExtractQP2>
            </Payload>
          </Set>
          <IgnoreUnresolvedVariables>true</IgnoreUnresolvedVariables>
          <AssignTo createNew="false" transport="http" type="request"/>
        </AssignMessage>
        """
      And a proxy "weather" with base path "/weather" that runs "ExtractVariables-2, GetURIPath" on the request
      And the inline bundle is deployed to "test"
      When I send POST /weather?w=Boston&w=Chicago
      Then the backend received a request with the body:
        """
        <ExtractQP1>Boston</ExtractQP1>
              <ExtractQP2>Chicago</ExtractQP2>
        """

    # Apigee: reference/policies/extract-variables-policy#matching-multiple-instances-in-the-pattern
    # Apigee: reference/policies/extract-variables-policy#queryparamelement
    Scenario: w.2 is the second query parameter named w, and is empty when there is none
      Given this policy XML:
        """
        <ExtractVariables name="ExtractVariables-1">
          <Source>request</Source>
          <QueryParam name="w.2">
            <Pattern ignoreCase="true">{secondW}</Pattern>
          </QueryParam>
          <VariablePrefix>urirequest</VariablePrefix>
          <IgnoreUnresolvedVariables>true</IgnoreUnresolvedVariables>
        </ExtractVariables>
        """
      And this policy XML:
        """
        <AssignMessage name="AM-Show">
          <Set><Payload contentType="text/plain">secondW=[{urirequest.secondW}]</Payload></Set>
          <IgnoreUnresolvedVariables>true</IgnoreUnresolvedVariables>
        </AssignMessage>
        """
      And a proxy "myco" with base path "/basepath/v1" that runs "ExtractVariables-1" on the request and "AM-Show" on the response
      And the inline bundle is deployed to "test"
      When I send GET /basepath/v1/a/b/c/d?w=1&w=2
      Then the response body is "secondW=[2]"
      When I send GET /basepath/v1/a/b/c/d?w=1
      Then the response body is "secondW=[]"

    # Apigee: reference/policies/extract-variables-policy#using-special-characters-in-the-pattern
    Scenario: % makes a brace literal, so the pattern matches "{user} Steve" and not "user Steve"
      Given this policy XML:
        """
        <ExtractVariables name="EV-Escaped">
          <QueryParam name="q">
            <Pattern ignoreCase="true">%{user%} {name}</Pattern>
          </QueryParam>
        </ExtractVariables>
        """
      And this policy XML:
        """
        <AssignMessage name="AM-Show">
          <Set><Payload contentType="text/plain">name=[{name}]</Payload></Set>
          <IgnoreUnresolvedVariables>true</IgnoreUnresolvedVariables>
        </AssignMessage>
        """
      And a proxy "myco" with base path "/basepath/v1" that runs "EV-Escaped" on the request and "AM-Show" on the response
      And the inline bundle is deployed to "test"
      When I send GET /basepath/v1?q=%7Buser%7D%20Steve
      Then the response body is "name=[Steve]"
      When I send GET /basepath/v1?q=user%20Steve
      Then the response body is "name=[]"

  Rule: Header

    # Apigee: reference/policies/extract-variables-policy#headers
    Scenario: The documented header sample takes the token out of the Authorization header
      Given this policy XML:
        """
        <ExtractVariables name='ExtractVariable-OauthToken'>
          <Source>request</Source>
          <Header name="Authorization">
            <Pattern ignoreCase="false">Bearer {oauthtoken}</Pattern>
          </Header>
          <VariablePrefix>clientrequest</VariablePrefix>
          <IgnoreUnresolvedVariables>true</IgnoreUnresolvedVariables>
        </ExtractVariables>
        """
      And this policy XML:
        """
        <AssignMessage async="false" continueOnError="false" enabled="true" name="GetURIPath">
          <DisplayName>GetHeader</DisplayName>
          <Set>
            <Payload contentType="text/xml">
              <ExtractHeader>{clientrequest.oauthtoken}</ExtractHeader>
            </Payload>
          </Set>
          <IgnoreUnresolvedVariables>true</IgnoreUnresolvedVariables>
          <AssignTo createNew="false" transport="http" type="request"/>
        </AssignMessage>
        """
      And a proxy "tokens" with base path "/tokens" that runs "ExtractVariable-OauthToken, GetURIPath" on the request
      And the inline bundle is deployed to "test"
      And the request header "Authorization" is "Bearer TU08xptfFfeM7aS0xHqlxTgEAdAM"
      When I send POST /tokens
      Then the backend received a request with the body:
        """
        <ExtractHeader>TU08xptfFfeM7aS0xHqlxTgEAdAM</ExtractHeader>
        """

    # Apigee: reference/policies/extract-variables-policy#headers
    # Apigee: reference/policies/extract-variables-policy#elementreference
    Scenario: With ignoreCase false a header in another case does not match and no variable is created
      Given this policy XML:
        """
        <ExtractVariables name='ExtractVariable-OauthToken'>
          <Source>request</Source>
          <Header name="Authorization">
            <Pattern ignoreCase="false">Bearer {oauthtoken}</Pattern>
          </Header>
          <VariablePrefix>clientrequest</VariablePrefix>
          <IgnoreUnresolvedVariables>true</IgnoreUnresolvedVariables>
        </ExtractVariables>
        """
      And this policy XML:
        """
        <AssignMessage name="AM-Show">
          <Set><Payload contentType="text/plain">token=[{clientrequest.oauthtoken}]</Payload></Set>
          <IgnoreUnresolvedVariables>true</IgnoreUnresolvedVariables>
        </AssignMessage>
        """
      And a proxy "tokens" with base path "/tokens" that runs "ExtractVariable-OauthToken" on the request and "AM-Show" on the response
      And the inline bundle is deployed to "test"
      And the request header "Authorization" is "bearer abc"
      When I send GET /tokens
      Then the response body is "token=[]"

    # Apigee: reference/policies/extract-variables-policy#headerelement
    Scenario: A header is read from a response message
      Given this policy XML:
        """
        <ExtractVariables name="EV-ResponseHeader">
          <Source>response</Source>
          <Header name="X-Rate">
            <Pattern>limit={limit}</Pattern>
          </Header>
        </ExtractVariables>
        """
      And this policy XML:
        """
        <AssignMessage name="AM-Show">
          <Set><Payload contentType="text/plain">limit=[{limit}]</Payload></Set>
          <IgnoreUnresolvedVariables>true</IgnoreUnresolvedVariables>
        </AssignMessage>
        """
      And a proxy "rates" with base path "/rates" that runs "" on the request and "EV-ResponseHeader, AM-Show" on the response
      And the inline bundle is deployed to "test"
      And the backend responds with the header "X-Rate" set to "limit=40"
      When I send GET /rates
      Then the response body is "limit=[40]"

    # Apigee: reference/policies/extract-variables-policy#headerelement
    Scenario: myHeader.2 is the second header named myHeader
      Given this policy XML:
        """
        <ExtractVariables name="EV-SecondHeader">
          <Header name="myHeader">
             <Pattern ignoreCase="true">{firstHeader}</Pattern>
          </Header>
          <Header name="myHeader.2">
             <Pattern ignoreCase="true">{secondHeader}</Pattern>
          </Header>
        </ExtractVariables>
        """
      And this policy XML:
        """
        <AssignMessage name="AM-Show">
          <Set><Payload contentType="text/plain">first=[{firstHeader}] second=[{secondHeader}]</Payload></Set>
          <IgnoreUnresolvedVariables>true</IgnoreUnresolvedVariables>
        </AssignMessage>
        """
      And a proxy "headers" with base path "/headers" that runs "EV-SecondHeader" on the request and "AM-Show" on the response
      And the inline bundle is deployed to "test"
      When I send GET /headers with headers:
        | myHeader | one |
        | myHeader | two |
      Then the response body is "first=[one] second=[two]"

    # Apigee: reference/policies/extract-variables-policy#headerelement
    @assumed
    # Assumed: the page says .values lists "all the headers in the array" and not how; they are joined with a comma, as one HTTP header line would carry them
    Scenario: myHeader.values lists every header named myHeader
      Given this policy XML:
        """
        <ExtractVariables name="EV-AllHeaders">
          <Header name="myHeader.values">
             <Pattern ignoreCase="true">{myHeaders}</Pattern>
          </Header>
        </ExtractVariables>
        """
      And this policy XML:
        """
        <AssignMessage name="AM-Show">
          <Set><Payload contentType="text/plain">all=[{myHeaders}]</Payload></Set>
          <IgnoreUnresolvedVariables>true</IgnoreUnresolvedVariables>
        </AssignMessage>
        """
      And a proxy "headers" with base path "/headers" that runs "EV-AllHeaders" on the request and "AM-Show" on the response
      And the inline bundle is deployed to "test"
      When I send GET /headers with headers:
        | myHeader | one |
        | myHeader | two |
      Then the response body is "all=[one,two]"

    # Apigee: reference/policies/extract-variables-policy#using-special-characters-in-the-pattern
    Scenario: In a header pattern * matches any number of characters
      Given this policy XML:
        """
        <ExtractVariables name="EV-Charset">
          <Header name="Content-Type">
            <Pattern>*;charset={encoding}</Pattern>
          </Header>
        </ExtractVariables>
        """
      And this policy XML:
        """
        <AssignMessage name="AM-Show">
          <Set><Payload contentType="text/plain">encoding=[{encoding}]</Payload></Set>
          <IgnoreUnresolvedVariables>true</IgnoreUnresolvedVariables>
        </AssignMessage>
        """
      And a proxy "charset" with base path "/charset" that runs "EV-Charset" on the request and "AM-Show" on the response
      And the inline bundle is deployed to "test"
      When I send POST /charset with headers:
        | Content-Type | text/xml;charset=UTF-16 |
      Then the response body is "encoding=[UTF-16]"
      When I send POST /charset with headers:
        | Content-Type | application/xml;charset=ASCII |
      Then the response body is "encoding=[ASCII]"

  Rule: FormParam

    Background:
      Given this policy XML:
        """
        <ExtractVariables name="EV-Greeting">
          <FormParam name="greeting">
              <Pattern>hello {user}</Pattern>
          </FormParam>
        </ExtractVariables>
        """
      And this policy XML:
        """
        <AssignMessage name="AM-Show">
          <Set><Payload contentType="text/plain">user=[{user}]</Payload></Set>
          <IgnoreUnresolvedVariables>true</IgnoreUnresolvedVariables>
        </AssignMessage>
        """
      And a proxy "forms" with base path "/forms" that runs "EV-Greeting" on the request and "AM-Show" on the response
      And the inline bundle is deployed to "test"

    # Apigee: reference/policies/extract-variables-policy#formparamelement
    Scenario: The documented form parameter pattern takes the user out of the greeting
      Given the request header "Content-Type" is "application/x-www-form-urlencoded"
      When I send POST /forms with body:
        """
        greeting=hello+Jane&other=1
        """
      Then the response body is "user=[Jane]"

    # Apigee: reference/policies/extract-variables-policy#formparamelement
    Scenario: Form parameters are not extracted when the Content-Type is not a form
      Given the request header "Content-Type" is "text/plain"
      When I send POST /forms with body:
        """
        greeting=hello+Jane&other=1
        """
      Then the response body is "user=[]"

  Rule: Variable

    Background:
      Given this policy XML:
        """
        <AssignMessage name="AM-MyVar">
          <AssignVariable>
            <Name>myVar</Name>
            <Value>hello Jane Doe</Value>
          </AssignVariable>
        </AssignMessage>
        """
      And this policy XML:
        """
        <AssignMessage name="AM-Show">
          <Set><Payload contentType="text/plain">user=[{user}] firstName=[{firstName}] lastName=[{lastName}]</Payload></Set>
          <IgnoreUnresolvedVariables>true</IgnoreUnresolvedVariables>
        </AssignMessage>
        """

    # Apigee: reference/policies/extract-variables-policy#variableelement
    @assumed
    # Assumed: the Presence row asks for one of URIPath, QueryParam, Header, FormParam, JSONPayload or XMLPayload beside a Variable; the documented snippet has none, and a policy with only a Variable is accepted
    Scenario: The documented pattern takes a value out of a variable
      Given this policy XML:
        """
        <ExtractVariables name="EV-FromVariable">
          <Variable name="myVar">
              <Pattern>hello {user}</Pattern>
          </Variable>
        </ExtractVariables>
        """
      And a proxy "vars" with base path "/vars" that runs "AM-MyVar, EV-FromVariable" on the request and "AM-Show" on the response
      And the inline bundle is deployed to "test"
      When I send GET /vars
      Then the response body is "user=[Jane Doe] firstName=[] lastName=[]"

    # Apigee: reference/policies/extract-variables-policy#variableelement
    Scenario: The documented pattern takes two values out of a variable
      Given this policy XML:
        """
        <ExtractVariables name="EV-TwoValues">
          <Header name="Accept">
            <Pattern>{accept}</Pattern>
          </Header>
          <Variable name="myVar">
             <Pattern>hello {firstName} {lastName}</Pattern>
          </Variable>
        </ExtractVariables>
        """
      And a proxy "vars" with base path "/vars" that runs "AM-MyVar, EV-TwoValues" on the request and "AM-Show" on the response
      And the inline bundle is deployed to "test"
      When I send GET /vars
      Then the response body is "user=[] firstName=[Jane] lastName=[Doe]"

    # Apigee: reference/policies/extract-variables-policy#elementreference
    Scenario: The element reference's Variable reads request.content
      Given this policy XML:
        """
        <ExtractVariables name="EV-Content">
          <Header name="Accept">
            <Pattern>{accept}</Pattern>
          </Header>
          <Variable name="request.content">
             <Pattern>hello {user}</Pattern>
          </Variable>
        </ExtractVariables>
        """
      And a proxy "vars" with base path "/vars" that runs "EV-Content" on the request and "AM-Show" on the response
      And the inline bundle is deployed to "test"
      When I send POST /vars with body:
        """
        hello world
        """
      Then the response body is "user=[world] firstName=[] lastName=[]"

  Rule: VariablePrefix

    # Apigee: reference/policies/extract-variables-policy#variableprefixelement
    Scenario: Without a VariablePrefix the variable is named user, with myprefix it is myprefix.user
      Given this policy XML:
        """
        <ExtractVariables name="EV-NoPrefix">
          <QueryParam name="who">
            <Pattern>{user}</Pattern>
          </QueryParam>
        </ExtractVariables>
        """
      And this policy XML:
        """
        <ExtractVariables name="EV-Prefix">
          <QueryParam name="other">
            <Pattern>{user}</Pattern>
          </QueryParam>
          <VariablePrefix>myprefix</VariablePrefix>
        </ExtractVariables>
        """
      And this policy XML:
        """
        <AssignMessage name="AM-Show">
          <Set><Payload contentType="text/plain">user=[{user}] myprefix.user=[{myprefix.user}]</Payload></Set>
          <IgnoreUnresolvedVariables>true</IgnoreUnresolvedVariables>
        </AssignMessage>
        """
      And a proxy "prefix" with base path "/prefix" that runs "EV-NoPrefix, EV-Prefix" on the request and "AM-Show" on the response
      And the inline bundle is deployed to "test"
      When I send GET /prefix?who=ann&other=bob
      Then the response body is "user=[ann] myprefix.user=[bob]"

  Rule: The last write to a variable wins

    # Apigee: reference/policies/extract-variables-policy#aboutmatchingandvariablecreation-writingtothesamevariableinmultipleplaces
    Scenario: A token in the query parameter is overwritten by one in the header
      Given this policy XML:
        """
        <ExtractVariables name="EV-Token">
          <QueryParam name="token">
            <Pattern ignoreCase="true">{tokenValue}</Pattern>
          </QueryParam>
          <Header name="Token">
            <Pattern ignoreCase="true">{tokenValue}</Pattern>
          </Header>
        </ExtractVariables>
        """
      And this policy XML:
        """
        <AssignMessage name="AM-Show">
          <Set><Payload contentType="text/plain">token=[{tokenValue}]</Payload></Set>
          <IgnoreUnresolvedVariables>true</IgnoreUnresolvedVariables>
        </AssignMessage>
        """
      And a proxy "token" with base path "/token" that runs "EV-Token" on the request and "AM-Show" on the response
      And the inline bundle is deployed to "test"
      When I send GET /token?token=from-query
      Then the response body is "token=[from-query]"
      When I send GET /token?token=from-query with headers:
        | Token | from-header |
      Then the response body is "token=[from-header]"

  Rule: Source

    Background:
      Given this policy XML:
        """
        <AssignMessage name="AM-Show">
          <Set><Payload contentType="text/plain">side=[{side}]</Payload></Set>
          <IgnoreUnresolvedVariables>true</IgnoreUnresolvedVariables>
        </AssignMessage>
        """

    # Apigee: reference/policies/extract-variables-policy#sourceelement
    Scenario: Without a Source the policy reads the request in the request flow
      Given this policy XML:
        """
        <ExtractVariables name="EV-Message">
          <Header name="X-Side">
            <Pattern>{side}</Pattern>
          </Header>
        </ExtractVariables>
        """
      And a proxy "source" with base path "/source" that runs "EV-Message" on the request and "AM-Show" on the response
      And the inline bundle is deployed to "test"
      And the request header "X-Side" is "request"
      And the backend responds with the header "X-Side" set to "response"
      When I send GET /source
      Then the response body is "side=[request]"

    # Apigee: reference/policies/extract-variables-policy#sourceelement
    Scenario: Without a Source the policy reads the response in the response flow
      Given this policy XML:
        """
        <ExtractVariables name="EV-Message">
          <Header name="X-Side">
            <Pattern>{side}</Pattern>
          </Header>
        </ExtractVariables>
        """
      And a proxy "source" with base path "/source" that runs "" on the request and "EV-Message, AM-Show" on the response
      And the inline bundle is deployed to "test"
      And the request header "X-Side" is "request"
      And the backend responds with the header "X-Side" set to "response"
      When I send GET /source
      Then the response body is "side=[response]"

    # Apigee: reference/policies/extract-variables-policy#sourceelement-attributes
    Scenario: clearPayload="true" empties the source message after the extraction
      Given this policy XML:
        """
        <ExtractVariables name="EV-Clear">
          <Source clearPayload="true">request</Source>
          <Variable name="request.content">
            <Pattern>side {side}</Pattern>
          </Variable>
          <Header name="Accept">
            <Pattern>{accept}</Pattern>
          </Header>
        </ExtractVariables>
        """
      And a proxy "source" with base path "/source" that runs "EV-Clear" on the request and "AM-Show" on the response
      And the inline bundle is deployed to "test"
      When I send POST /source with body:
        """
        side cleared
        """
      Then the response body is "side=[cleared]"
      And the backend received a request with the body:
        """
        """

    # Apigee: reference/policies/extract-variables-policy#sourceelement-attributes
    Scenario: clearPayload is false unless set, so the payload is kept
      Given this policy XML:
        """
        <ExtractVariables name="EV-Keep">
          <Source>request</Source>
          <Variable name="request.content">
            <Pattern>side {side}</Pattern>
          </Variable>
          <Header name="Accept">
            <Pattern>{accept}</Pattern>
          </Header>
        </ExtractVariables>
        """
      And a proxy "source" with base path "/source" that runs "EV-Keep" on the request and "AM-Show" on the response
      And the inline bundle is deployed to "test"
      When I send POST /source with body:
        """
        side kept
        """
      Then the response body is "side=[kept]"
      And the backend received a request with the body:
        """
        side kept
        """
