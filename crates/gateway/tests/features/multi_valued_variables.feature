Feature: Indexed and multi-valued message variables
  Headers, query parameters and form parameters can carry several values.
  The variables reference names each value by its index, all of them as a
  collection or a string, and their count.

  Background:
    Given this policy XML:
      """
      <AssignMessage name="Copy-Values">
        <IgnoreUnresolvedVariables>true</IgnoreUnresolvedVariables>
        <Set>
          <Headers>
            <Header name="x-cc-1">{request.header.cache-control.1}</Header>
            <Header name="x-cc-2">{request.header.cache-control.2}</Header>
            <Header name="x-cc-count">{request.header.cache-control.values.count}</Header>
            <Header name="x-cc-string">{request.header.cache-control.values.string}</Header>
            <Header name="x-a-1">{request.queryparam.a.1}</Header>
            <Header name="x-a-2">{request.queryparam.a.2}</Header>
            <Header name="x-a-values">{request.queryparam.a.values}</Header>
            <Header name="x-a-count">{request.queryparam.a.values.count}</Header>
            <Header name="x-q-names">{request.queryparams.names.string}</Header>
            <Header name="x-f-count">{request.formparam.f.values.count}</Header>
            <Header name="x-f-2">{request.formparam.f.2}</Header>
            <Header name="x-fs-count">{request.formparams.count}</Header>
            <Header name="x-fs-names">{request.formparams.names.string}</Header>
          </Headers>
        </Set>
        <AssignTo createNew="false" transport="http" type="request"/>
      </AssignMessage>
      """
    And a proxy "mv" with base path "/mv" that runs "Copy-Values" on the request
    And the inline bundle is deployed to "test"

  # Apigee: reference/variables-reference (request.header.{header_name}.{N}: "Apigee splits
  # header text values by commas. The index starts at 1 for the left-most value.")
  Scenario: A header's values are split by commas and indexed from 1
    When I send GET /mv with headers:
      | Cache-Control | public, maxage=16544 |
    Then the response status is 200
    And the backend received a request with header "x-cc-1" equal to "public"
    And the backend received a request with header "x-cc-2" equal to "maxage=16544"

  # Apigee: reference/variables-reference (request.header.{header_name}.values.count and
  # .values.string: "the return value ... is public, maxage=16544")
  Scenario: A header's values are counted and read as one string
    When I send GET /mv with headers:
      | Cache-Control | public, maxage=16544 |
    Then the response status is 200
    And the backend received a request with header "x-cc-count" equal to "2"
    And the backend received a request with header "x-cc-string" equal to "public, maxage=16544"

  # Apigee: reference/variables-reference (request.queryparam.{param_name}.{N}: "if the
  # request.querystring is a=hello&a=world, then the return value of request.queryparam.a.1
  # is hello"; .values: "a=hello&b=lovely&a=world ... is ['hello', 'world']")
  Scenario: A repeated query parameter is indexed, listed and counted
    When I send GET /mv?a=hello&b=lovely&a=world
    Then the response status is 200
    And the backend received a request with header "x-a-1" equal to "hello"
    And the backend received a request with header "x-a-2" equal to "world"
    And the backend received a request with header "x-a-values" equal to "['hello', 'world']"
    And the backend received a request with header "x-a-count" equal to "2"

  # Apigee: reference/variables-reference (request.queryparams.names.string: "A
  # comma-separated list of the names of all the query parameters in the request")
  @assumed
  # Assumed: a name repeated in the query string is listed once, in first-seen order.
  Scenario: The names of the query parameters as one string
    When I send GET /mv?a=hello&b=lovely&a=world
    Then the response status is 200
    And the backend received a request with header "x-q-names" equal to "a,b"

  # Apigee: reference/variables-reference (message.formparam.{param_name}.values.count,
  # message.formparams.count, message.formparams.names.string)
  @assumed
  # Assumed: formparams.count counts distinct names, as headers.count does; an indexed
  # form parameter follows the query parameter rule.
  Scenario: Form parameters are indexed and counted
    Given the request header "Content-Type" is "application/x-www-form-urlencoded"
    When I send POST /mv with body:
      """
      f=one&g=x&f=two
      """
    Then the response status is 200
    And the backend received a request with header "x-f-count" equal to "2"
    And the backend received a request with header "x-f-2" equal to "two"
    And the backend received a request with header "x-fs-count" equal to "2"
    And the backend received a request with header "x-fs-names" equal to "f,g"
