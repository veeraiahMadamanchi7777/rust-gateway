Feature: Query parameters are decoded once, when the request arrives
  Policies read a query parameter as the client meant it; the target
  receives the query string encoded again.

  Background:
    Given this policy XML:
      """
      <AssignMessage name="Copy-Query">
        <Set>
          <Headers>
            <Header name="x-q">{request.queryparam.q}</Header>
            <Header name="x-uri">{request.uri}</Header>
          </Headers>
        </Set>
        <AssignTo createNew="false" transport="http" type="request"/>
      </AssignMessage>
      """
    And a proxy "qp" with base path "/qp" that runs "Copy-Query" on the request
    And the inline bundle is deployed to "test"

  # Apigee: reference/variables-reference (request.queryparam.{param_name}: "The value of a
  # particular query parameter found in the request")
  @assumed
  # Assumed: the page shows no encoded example; the value is read decoded, as the
  # ExtractVariables page's QueryParam examples are (extract-variables-policy, "Using
  # special characters in the pattern": %7Buser%7D%20Steve matches "{user} Steve").
  Scenario: A flow variable gives a query parameter decoded
    When I send GET /qp?q=hello%20world%26more
    Then the response status is 200
    And the backend received a request with header "x-q" equal to "hello world&more"

  # Apigee: reference/variables-reference (request.uri: "the complete URI ... including
  # query parameters")
  @assumed
  # Assumed: the page does not say how request.uri encodes a decoded value; a character
  # that would change the query's meaning is escaped again.
  Scenario: request.uri and the target's query string carry the parameter encoded again
    When I send GET /qp?q=hello%20world%26more
    Then the response status is 200
    And the backend received a request with header "x-uri" equal to "/qp?q=hello%20world%26more"
    And the backend received a request with query parameter "q" equal to "hello%20world%26more"
