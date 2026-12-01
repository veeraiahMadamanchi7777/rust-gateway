Feature: Keystores and truststores through the management API
  `environments/{env}/keystores`: create, list, get and delete. A keystore
  is stored as the record the runtime reads, holding its aliases.

  # Apigee: reference/apis/apigee/rest/v1/organizations.environments.keystores/create#request-body
  # Apigee: reference/apis/apigee/rest/v1/organizations.environments.keystores#Keystore
  Scenario: Creating a keystore returns it, with no aliases yet
    When I call the management API POST /environments/test/keystores with body:
      """
      {"name": "payments-keystore"}
      """
    Then the management API status is 200
    And the management API JSON at "name" is "payments-keystore"
    And the management API JSON at "aliases" has 0 items

  # Apigee: reference/apis/apigee/rest/v1/organizations.environments.keystores/create#query-parameters
  Scenario: The name query parameter overrides the name in the body
    When I call the management API POST /environments/test/keystores?name=from-query with body:
      """
      {"name": "from-body"}
      """
    Then the management API status is 200
    And the management API JSON at "name" is "from-query"
    When I call the management API GET /environments/test/keystores/from-query
    Then the management API status is 200

  # Apigee: reference/apis/apigee/rest/v1/organizations.environments.keystores/list#response-body
  Scenario: The list is the names of the environment's keystores
    When I call the management API POST /environments/test/keystores with body:
      """
      {"name": "alpha"}
      """
    And I call the management API POST /environments/test/keystores with body:
      """
      {"name": "bravo"}
      """
    And I call the management API GET /environments/test/keystores
    Then the management API status is 200
    And the management API JSON at "[0]" is "alpha"
    And the management API JSON at "[1]" is "bravo"

  # Apigee: reference/apis/apigee/rest/v1/organizations.environments.keystores/get#response-body
  Scenario: Getting a keystore lists its aliases by name
    Given the certificate "gateway-client" from the test CA is kept as "client"
    When I call the management API POST /environments/test/keystores with body:
      """
      {"name": "payments-keystore"}
      """
    And I call the management API POST /environments/test/keystores/payments-keystore/aliases?alias=client-1&format=keycertfile with the form:
      | field    | value          |
      | certFile | ${client.cert} |
      | keyFile  | ${client.key}  |
    And I call the management API GET /environments/test/keystores/payments-keystore
    Then the management API status is 200
    And the management API JSON at "name" is "payments-keystore"
    And the management API JSON at "aliases[0]" is "client-1"

  # Apigee: reference/apis/apigee/rest/v1/organizations.environments.keystores/delete#response-body
  Scenario: Deleting a keystore returns it, and it is gone
    When I call the management API POST /environments/test/keystores with body:
      """
      {"name": "old-keystore"}
      """
    And I call the management API DELETE /environments/test/keystores/old-keystore
    Then the management API status is 200
    And the management API JSON at "name" is "old-keystore"
    When I call the management API GET /environments/test/keystores/old-keystore
    Then the management API status is 404

  @assumed
  # Assumed: the reference gives no error for an unknown keystore; 404 NOT_FOUND, as Google APIs answer
  Scenario: An unknown keystore is not found
    When I call the management API GET /environments/test/keystores/missing
    Then the management API status is 404
    And the management API JSON at "error.status" is "NOT_FOUND"

  @assumed
  # Assumed: the reference gives no error for a second keystore of the same name; 409 ALREADY_EXISTS
  Scenario: A keystore name is taken only once
    When I call the management API POST /environments/test/keystores with body:
      """
      {"name": "twice"}
      """
    And I call the management API POST /environments/test/keystores with body:
      """
      {"name": "twice"}
      """
    Then the management API status is 409
    And the management API JSON at "error.status" is "ALREADY_EXISTS"

  @assumed
  # Assumed: the name pattern [\w[:space:].-]{1,255} is documented, the status of a name outside it is not; 400
  Scenario: A keystore name outside the documented pattern is refused
    When I call the management API POST /environments/test/keystores with body:
      """
      {"name": "bad/name"}
      """
    Then the management API status is 400
    And the management API JSON at "error.status" is "INVALID_ARGUMENT"

  @assumed
  # Assumed: the reference does not say what happens in an environment that does not exist; 404
  Scenario: A keystore cannot be created in an unknown environment
    When I call the management API POST /environments/nowhere/keystores with body:
      """
      {"name": "payments-keystore"}
      """
    Then the management API status is 404
