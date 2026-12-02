Feature: Debug sessions through the management API
  `environments/{env}/apis/{api}/revisions/{rev}/debugsessions`: create,
  get, list, the recorded transactions (`data`), one transaction, and
  `deleteData`. Requests to the proxy are recorded while a session is open.

  Background:
    Given this policy XML:
      """
      <AssignMessage name="AM-Tag">
        <Set><Headers><Header name="X-Tag">traced</Header></Headers></Set>
        <AssignTo createNew="false" type="request"/>
      </AssignMessage>
      """
    And a proxy "orders" with base path "/orders" that runs "AM-Tag" on the request
    And the inline bundle is deployed to "test"

  # Apigee: reference/apis/apigee/rest/v1/organizations.environments.apis.revisions.debugsessions/create
  # Apigee: reference/apis/apigee/rest/v1/organizations.environments.apis.revisions.debugsessions#DebugSession
  Scenario: A created session has the documented defaults
    When I call the management API POST /environments/test/apis/orders/revisions/1/debugsessions with body:
      """
      {"name": "session-1"}
      """
    Then the management API status is 200
    And the management API JSON at "name" is "session-1"
    And the management API JSON at "validity" is "10"
    And the management API JSON at "count" is "10"
    And the management API JSON at "tracesize" is "5120"

  # Apigee: reference/apis/apigee/rest/v1/organizations.environments.apis.revisions.debugsessions/create#query-parameters
  Scenario: The timeout in the body wins over the timeout query parameter
    When I call the management API POST /environments/test/apis/orders/revisions/1/debugsessions?timeout=120 with body:
      """
      {"name": "from-query"}
      """
    Then the management API JSON at "timeout" is "120"
    When I call the management API POST /environments/test/apis/orders/revisions/1/debugsessions?timeout=120 with body:
      """
      {"name": "from-body", "timeout": "300"}
      """
    Then the management API JSON at "timeout" is "300"

  @assumed
  # Assumed: the reference does not say what a session without a name is called; a generated id
  Scenario: A session without a name gets one
    When I call the management API POST /environments/test/apis/orders/revisions/1/debugsessions with body:
      """
      {}
      """
    Then the management API status is 200
    And the management API JSON at "name" is kept as "generated"
    When I call the management API GET /environments/test/apis/orders/revisions/1/debugsessions/${generated}
    Then the management API status is 200

  # Apigee: reference/apis/apigee/rest/v1/organizations.environments.apis.revisions.debugsessions/get
  # Apigee: reference/apis/apigee/rest/v1/organizations.environments.apis.revisions.debugsessions/list
  Scenario: A session can be read, and the open sessions listed
    When I call the management API POST /environments/test/apis/orders/revisions/1/debugsessions with body:
      """
      {"name": "session-1", "count": 5}
      """
    And I call the management API GET /environments/test/apis/orders/revisions/1/debugsessions/session-1
    Then the management API JSON at "count" is "5"
    When I call the management API GET /environments/test/apis/orders/revisions/1/debugsessions
    Then the management API JSON at "sessions" has 1 items
    And the management API JSON at "sessions[0].id" is "session-1"
    And the management API JSON at "sessions[0].timestampMs" is a string of digits

  # Apigee: reference/apis/apigee/rest/v1/organizations.environments.apis.revisions.debugsessions.data/list
  # Apigee: reference/apis/apigee/rest/v1/organizations.environments.apis.revisions.debugsessions.data/get
  Scenario: Requests to the proxy are recorded and each transaction can be read
    When I call the management API POST /environments/test/apis/orders/revisions/1/debugsessions with body:
      """
      {"name": "session-1"}
      """
    And I send GET /orders/1
    And I send GET /orders/2
    And I call the management API GET /environments/test/apis/orders/revisions/1/debugsessions/session-1/data
    Then the management API JSON at "" has 2 items
    And the management API JSON at "[0]" is kept as "tx"
    When I call the management API GET /environments/test/apis/orders/revisions/1/debugsessions/session-1/data/${tx}
    Then the management API status is 200
    And the management API JSON at "completed" is "true"
    And the management API JSON at "point[0].results[0].ActionResult" is "RequestMessage"
    And the management API JSON at "point[0].results[0].verb" is "GET"
    And the debug transaction has an "Execution" point for "AM-Tag"
    And the debug transaction ends with a response of status "200"

  # Apigee: reference/apis/apigee/rest/v1/organizations.environments.apis.revisions.debugsessions.data/list#query-parameters
  Scenario: limit caps how many transaction ids are listed
    When I call the management API POST /environments/test/apis/orders/revisions/1/debugsessions with body:
      """
      {"name": "session-1"}
      """
    And I send GET /orders/1
    And I send GET /orders/2
    And I call the management API GET /environments/test/apis/orders/revisions/1/debugsessions/session-1/data?limit=1
    Then the management API JSON at "" has 1 items

  # Apigee: reference/apis/apigee/rest/v1/organizations.environments.apis.revisions.debugsessions#DebugSession
  Scenario: count is the number of requests traced
    When I call the management API POST /environments/test/apis/orders/revisions/1/debugsessions with body:
      """
      {"name": "session-1", "count": 1}
      """
    And I send GET /orders/1
    And I send GET /orders/2
    And I call the management API GET /environments/test/apis/orders/revisions/1/debugsessions/session-1/data
    Then the management API JSON at "" has 1 items

  # Apigee: reference/apis/apigee/rest/v1/organizations.environments.apis.revisions.debugsessions/deleteData
  Scenario: deleteData empties the session, which goes on recording
    When I call the management API POST /environments/test/apis/orders/revisions/1/debugsessions with body:
      """
      {"name": "session-1"}
      """
    And I send GET /orders/1
    And I call the management API DELETE /environments/test/apis/orders/revisions/1/debugsessions/session-1/data
    Then the management API status is 200
    And the management API JSON at "" is "{}"
    When I call the management API GET /environments/test/apis/orders/revisions/1/debugsessions/session-1/data
    Then the management API JSON at "" has 0 items
    When I send GET /orders/2
    And I call the management API GET /environments/test/apis/orders/revisions/1/debugsessions/session-1/data
    Then the management API JSON at "" has 1 items

  @assumed
  # Assumed: validity and count are 1 to 15 and tracesize 0 to 5120 (documented); the status of a value outside is not given, 400
  # Apigee: reference/apis/apigee/rest/v1/organizations.environments.apis.revisions.debugsessions#DebugSession
  Scenario: Values outside the documented ranges are refused
    When I call the management API POST /environments/test/apis/orders/revisions/1/debugsessions with body:
      """
      {"name": "too-many", "count": 16}
      """
    Then the management API status is 400
    When I call the management API POST /environments/test/apis/orders/revisions/1/debugsessions with body:
      """
      {"name": "too-long", "validity": 0}
      """
    Then the management API status is 400

  # Apigee: reference/apis/apigee/rest/v1/organizations.environments.apis.revisions.debugsessions#DebugSession
  Scenario: A filter records only the requests its condition holds for
    When I call the management API POST /environments/test/apis/orders/revisions/1/debugsessions with body:
      """
      {"name": "filtered", "filter": "request.verb = \"POST\" and request.header.X-Debug = \"on\""}
      """
    Then the management API status is 200
    And the management API JSON at "filter" is 'request.verb = "POST" and request.header.X-Debug = "on"'
    When I send GET /orders/1 with headers:
      | X-Debug | on |
    And I send POST /orders/2 with headers:
      | X-Debug | off |
    And I send POST /orders/3 with headers:
      | X-Debug | on |
    And I call the management API GET /environments/test/apis/orders/revisions/1/debugsessions/filtered/data
    Then the management API JSON at "" has 1 items
    And the management API JSON at "[0]" is kept as "tx"
    When I call the management API GET /environments/test/apis/orders/revisions/1/debugsessions/filtered/data/${tx}
    Then the management API JSON at "point[0].results[0].verb" is "POST"

  # Apigee: reference/apis/apigee/rest/v1/organizations.environments.apis.revisions.debugsessions#DebugSession
  Scenario: The filter is evaluated against the request the client sent
    When I call the management API POST /environments/test/apis/orders/revisions/1/debugsessions with body:
      """
      {"name": "tagged", "filter": "request.header.X-Tag = \"traced\""}
      """
    And I send GET /orders/1
    And I call the management API GET /environments/test/apis/orders/revisions/1/debugsessions/tagged/data
    Then the management API JSON at "" has 0 items

  # Apigee: reference/apis/apigee/rest/v1/organizations.environments.apis.revisions.debugsessions/deleteData
  Scenario: deleteData keeps the session's filter
    When I call the management API POST /environments/test/apis/orders/revisions/1/debugsessions with body:
      """
      {"name": "posts", "filter": "request.verb = \"POST\""}
      """
    And I call the management API DELETE /environments/test/apis/orders/revisions/1/debugsessions/posts/data
    And I send GET /orders/1
    And I call the management API GET /environments/test/apis/orders/revisions/1/debugsessions/posts/data
    Then the management API JSON at "" has 0 items

  @assumed
  # Assumed: the filter has the syntax of a flow Condition (documented); the status of one that does not parse is not given, 400
  Scenario: A filter that is not a condition is refused
    When I call the management API POST /environments/test/apis/orders/revisions/1/debugsessions with body:
      """
      {"name": "broken", "filter": "request.verb = "}
      """
    Then the management API status is 400

  @assumed
  # Assumed: the reference gives no error for a revision that is not deployed in the environment; 404
  Scenario: A session needs the revision deployed in the environment
    When I call the management API POST /environments/test/apis/orders/revisions/9/debugsessions with body:
      """
      {"name": "nowhere"}
      """
    Then the management API status is 404
