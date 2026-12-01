Feature: Deployments listed at organization, environment, proxy and revision level
  Each list is a `ListDeploymentsResponse` (`{"deployments": [...]}`).
  The organization and environment lists hold API proxies unless
  `sharedFlows=true`.

  Background:
    Given the target server "weather-backend-1" in "test" points at the backend
    And the target server "weather-backend-2" in "test" points at the backend
    And the target server "weather-backend-dr" in "test" points at the backend
    And the Apigee bundle "examples/weatherapi" is deployed to "test"
    And the Apigee bundle "examples/security-sharedflow" is deployed to "test"

  # Apigee: reference/apis/apigee/rest/v1/organizations.deployments/list#query-parameters
  Scenario: The organization's deployments are its API proxies unless sharedFlows is true
    When I call the management API GET /deployments
    Then the management API status is 200
    And the management API JSON at "deployments" has 1 items
    And the management API JSON at "deployments[0].apiProxy" is "weatherapi"
    When I call the management API GET /deployments?sharedFlows=true
    Then the management API JSON at "deployments" has 1 items
    And the management API JSON at "deployments[0].apiProxy" is "security"

  # Apigee: reference/apis/apigee/rest/v1/organizations.environments.deployments/list#query-parameters
  Scenario: An environment's deployments are its API proxies unless sharedFlows is true
    When I call the management API GET /environments/test/deployments
    Then the management API JSON at "deployments" has 1 items
    And the management API JSON at "deployments[0].environment" is "test"
    When I call the management API GET /environments/test/deployments?sharedFlows=true
    Then the management API JSON at "deployments[0].apiProxy" is "security"

  # Apigee: reference/apis/apigee/rest/v1/organizations.apis.deployments/list
  # Apigee: reference/apis/apigee/rest/v1/organizations.sharedflows.deployments/list
  Scenario: The deployments of one API proxy and of one shared flow
    When I call the management API GET /apis/weatherapi/deployments
    Then the management API status is 200
    And the management API JSON at "deployments" has 1 items
    And the management API JSON at "deployments[0].revision" is "1"
    When I call the management API GET /sharedflows/security/deployments
    Then the management API JSON at "deployments[0].apiProxy" is "security"

  # Apigee: reference/apis/apigee/rest/v1/organizations.environments.apis.deployments/list
  # Apigee: reference/apis/apigee/rest/v1/organizations.apis.revisions.deployments/list
  Scenario: The deployments of a proxy in an environment, and of one revision
    When I call the management API GET /environments/test/apis/weatherapi/deployments
    Then the management API JSON at "deployments" has 1 items
    When I call the management API GET /apis/weatherapi/revisions/1/deployments
    Then the management API JSON at "deployments" has 1 items
    When I call the management API GET /apis/weatherapi/revisions/2/deployments
    Then the management API JSON at "deployments" has 0 items

  # Apigee: reference/apis/apigee/rest/v1/organizations.apis.deployments/list
  Scenario: A proxy that is not deployed has no deployments
    When I call the management API GET /environments/test/apis/weatherapi/revisions/1/deployments
    And I call the management API DELETE /environments/test/apis/weatherapi/revisions/1/deployments
    And I call the management API GET /apis/weatherapi/deployments
    Then the management API JSON at "deployments" has 0 items
