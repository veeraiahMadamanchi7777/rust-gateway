# Named management tokens with roles are this gateway's own, a first step
# toward role-based access; Apigee uses Google Cloud IAM instead.
@gateway-only
Feature: Named management tokens with roles
  The admin token keeps working. An admin can create named tokens with the
  role read-only, deployer or admin; they are stored as records (hashed)
  and shown once, when created.

  Background:
    When I call the management API POST /gatewaytokens with body:
      """
      {"name": "viewer", "role": "read-only"}
      """
    Then the management API status is 200
    And the management API JSON at "role" is "read-only"
    And the management API token is kept as "viewer"
    When I call the management API POST /gatewaytokens with body:
      """
      {"name": "ci", "role": "deployer"}
      """
    Then the management API token is kept as "ci"

  Scenario: A read-only token may read
    When I call the management API GET /environments with the token "${viewer}"
    Then the management API status is 200

  Scenario: A read-only token may not change anything
    When I call the management API POST /environments with the token "${viewer}" and body:
      """
      {"name": "prod"}
      """
    Then the management API status is 403
    And the management API JSON at "error.status" is "PERMISSION_DENIED"

  Scenario: A deployer token may import and deploy a bundle
    When I deploy the Apigee bundle "compat/js-headers" to "test" with the token "${ci}"
    Then the deployment succeeds

  Scenario: A deployer token may undeploy
    Given the Apigee bundle "compat/js-headers" is deployed to "test"
    When I call the management API DELETE /environments/test/apis/js-headers/revisions/1/deployments with the token "${ci}"
    Then the management API status is 200

  Scenario: A deployer token may not change other configuration
    When I call the management API POST /apiproducts with the token "${ci}" and body:
      """
      {"name": "gold"}
      """
    Then the management API status is 403

  Scenario: Only an admin may manage tokens
    When I call the management API GET /gatewaytokens with the token "${ci}"
    Then the management API status is 403
    When I call the management API POST /gatewaytokens with the token "${viewer}" and body:
      """
      {"name": "sneaky", "role": "admin"}
      """
    Then the management API status is 403

  Scenario: A named admin token may do what the admin token does
    When I call the management API POST /gatewaytokens with body:
      """
      {"name": "ops", "role": "admin"}
      """
    Then the management API token is kept as "ops"
    When I call the management API POST /environments with the token "${ops}" and body:
      """
      {"name": "prod"}
      """
    Then the management API status is 200

  Scenario: The token value is shown only when it is created
    When I call the management API GET /gatewaytokens/viewer
    Then the management API status is 200
    And the management API JSON at "name" is "viewer"
    And the management API JSON at "token" is "null"
    When I call the management API GET /gatewaytokens
    Then the management API JSON at "tokens[0].name" is "ci"
    And the management API JSON at "tokens[1].role" is "read-only"

  Scenario: A deleted token stops working
    When I call the management API DELETE /gatewaytokens/viewer
    Then the management API status is 200
    When I call the management API GET /environments with the token "${viewer}"
    Then the management API status is 401

  Scenario: An unknown role is refused
    When I call the management API POST /gatewaytokens with body:
      """
      {"name": "odd", "role": "superuser"}
      """
    Then the management API status is 400

  Scenario: An unknown token is refused
    When I call the management API GET /environments with the token "not-a-token"
    Then the management API status is 401
    And the management API JSON at "error.status" is "UNAUTHENTICATED"
