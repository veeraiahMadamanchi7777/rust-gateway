Feature: References through the management API
  `environments/{env}/references`: create, get, update, delete and list.
  A reference is stored as the record the runtime reads for `ref://`.

  Background:
    When I call the management API POST /environments/test/keystores with body:
      """
      {"name": "keystore-2026"}
      """
    And I call the management API POST /environments/test/keystores with body:
      """
      {"name": "keystore-2027"}
      """

  # Apigee: reference/apis/apigee/rest/v1/organizations.environments.references/create#response-body
  # Apigee: reference/apis/apigee/rest/v1/organizations.environments.references#Reference
  Scenario: Creating a reference returns it
    When I call the management API POST /environments/test/references with body:
      """
      {"name": "client-keystore", "description": "this year's", "resourceType": "KeyStore", "refers": "keystore-2026"}
      """
    Then the management API status is 200
    And the management API JSON at "name" is "client-keystore"
    And the management API JSON at "description" is "this year's"
    And the management API JSON at "resourceType" is "KeyStore"
    And the management API JSON at "refers" is "keystore-2026"

  # Apigee: reference/apis/apigee/rest/v1/organizations.environments.references/get#response-body
  Scenario: A reference can be read back
    When I call the management API POST /environments/test/references with body:
      """
      {"name": "client-keystore", "resourceType": "TrustStore", "refers": "keystore-2026"}
      """
    And I call the management API GET /environments/test/references/client-keystore
    Then the management API status is 200
    And the management API JSON at "resourceType" is "TrustStore"
    And the management API JSON at "refers" is "keystore-2026"

  # Apigee: reference/apis/apigee/rest/v1/organizations.environments.references/list
  Scenario: The list is a JSON array of the environment's references
    When I call the management API POST /environments/test/references with body:
      """
      {"name": "alpha", "resourceType": "KeyStore", "refers": "keystore-2026"}
      """
    And I call the management API POST /environments/test/references with body:
      """
      {"name": "bravo", "resourceType": "KeyStore", "refers": "keystore-2027"}
      """
    And I call the management API GET /environments/test/references
    Then the management API status is 200
    And the management API JSON at "[0]" is "alpha"
    And the management API JSON at "[1]" is "bravo"

  # Apigee: reference/apis/apigee/rest/v1/organizations.environments.references/update
  Scenario: update replaces the whole reference
    When I call the management API POST /environments/test/references with body:
      """
      {"name": "client-keystore", "description": "old", "resourceType": "KeyStore", "refers": "keystore-2026"}
      """
    And I call the management API PUT /environments/test/references/client-keystore with body:
      """
      {"name": "client-keystore", "resourceType": "KeyStore", "refers": "keystore-2027"}
      """
    Then the management API status is 200
    And the management API JSON at "refers" is "keystore-2027"
    When I call the management API GET /environments/test/references/client-keystore
    Then the management API JSON at "refers" is "keystore-2027"
    And the management API JSON at "description" is "null"

  # Apigee: reference/apis/apigee/rest/v1/organizations.environments.references/delete#response-body
  Scenario: Deleting a reference returns it, and it is gone
    When I call the management API POST /environments/test/references with body:
      """
      {"name": "client-keystore", "resourceType": "KeyStore", "refers": "keystore-2026"}
      """
    And I call the management API DELETE /environments/test/references/client-keystore
    Then the management API status is 200
    And the management API JSON at "refers" is "keystore-2026"
    When I call the management API GET /environments/test/references/client-keystore
    Then the management API status is 404

  @assumed
  # Assumed: refers must name a keystore of the environment (documented); the status of one that does not is not given, 400
  # Apigee: reference/apis/apigee/rest/v1/organizations.environments.references#Reference
  Scenario: A reference must refer to a keystore that exists in the environment
    When I call the management API POST /environments/test/references with body:
      """
      {"name": "client-keystore", "resourceType": "KeyStore", "refers": "missing"}
      """
    Then the management API status is 400
    When I call the management API POST /environments/test/references with body:
      """
      {"name": "client-keystore", "resourceType": "KeyStore", "refers": "keystore-2026"}
      """
    And I call the management API PUT /environments/test/references/client-keystore with body:
      """
      {"name": "client-keystore", "resourceType": "KeyStore", "refers": "missing"}
      """
    Then the management API status is 400

  @assumed
  # Assumed: resourceType is KeyStore or TrustStore and name matches [\w\s-.]+ (documented); the status otherwise is not given, 400
  # Apigee: reference/apis/apigee/rest/v1/organizations.environments.references#Reference
  Scenario: resourceType, name and refers are checked
    When I call the management API POST /environments/test/references with body:
      """
      {"name": "client-keystore", "resourceType": "Certificate", "refers": "keystore-2026"}
      """
    Then the management API status is 400
    When I call the management API POST /environments/test/references with body:
      """
      {"name": "bad/name", "resourceType": "KeyStore", "refers": "keystore-2026"}
      """
    Then the management API status is 400
    When I call the management API POST /environments/test/references with body:
      """
      {"name": "client-keystore", "resourceType": "KeyStore"}
      """
    Then the management API status is 400

  @assumed
  # Assumed: the reference gives no errors; 404 for an unknown reference, 409 for a taken name
  Scenario: An unknown reference is not found and a name is taken once
    When I call the management API GET /environments/test/references/missing
    Then the management API status is 404
    When I call the management API POST /environments/test/references with body:
      """
      {"name": "twice", "resourceType": "KeyStore", "refers": "keystore-2026"}
      """
    And I call the management API POST /environments/test/references with body:
      """
      {"name": "twice", "resourceType": "KeyStore", "refers": "keystore-2026"}
      """
    Then the management API status is 409
