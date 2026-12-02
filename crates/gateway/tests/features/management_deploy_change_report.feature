Feature: The dry-run reports of a deployment change
  `deployments:generateDeployChangeReport` and
  `deployments:generateUndeployChangeReport` answer a
  `DeploymentChangeReport` (`validationErrors`, `routingChanges`,
  `routingConflicts`) and change nothing. The environment "test" is
  attached to the environment group "default".

  Background:
    Given a proxy "orders" with base path "/orders"
    And the inline bundle is deployed to "test"

  # Apigee: reference/apis/apigee/rest/v1/organizations.environments.apis.revisions.deployments/generateDeployChangeReport
  # Apigee: reference/apis/apigee/rest/v1/DeploymentChangeReport
  Scenario: A base path another proxy already claims is a routing conflict
    Given a proxy "orders-v2" with base path "/orders"
    And the inline bundle is imported
    When I call the management API POST /environments/test/apis/orders-v2/revisions/1/deployments:generateDeployChangeReport
    Then the management API status is 200
    And the management API JSON at "routingConflicts" has 1 items
    And the management API JSON at "routingConflicts[0].environmentGroup" is "default"
    And the management API JSON at "routingConflicts[0].conflictingDeployment.apiProxy" is "orders"
    And the management API JSON at "routingConflicts[0].conflictingDeployment.basepath" is "/orders"
    And the management API JSON at "routingConflicts[0].conflictingDeployment.revision" is "1"
    And the management API JSON at "routingConflicts[0].conflictingDeployment.environment" is "test"

  # Apigee: reference/apis/apigee/rest/v1/organizations.environments.apis.revisions.deployments/generateDeployChangeReport
  # Apigee: reference/apis/apigee/rest/v1/DeploymentChangeReport
  Scenario: A longer base path takes traffic from a deployment with a shorter one
    Given a proxy "order-items" with base path "/orders/items"
    And the inline bundle is imported
    When I call the management API POST /environments/test/apis/order-items/revisions/1/deployments:generateDeployChangeReport
    Then the management API status is 200
    And the management API JSON at "routingConflicts" has 0 items
    And the management API JSON at "routingChanges" has 1 items
    And the management API JSON at "routingChanges[0].environmentGroup" is "default"
    And the management API JSON at "routingChanges[0].fromDeployment.apiProxy" is "orders"
    And the management API JSON at "routingChanges[0].fromDeployment.basepath" is "/orders"
    And the management API JSON at "routingChanges[0].toDeployment.apiProxy" is "order-items"
    And the management API JSON at "routingChanges[0].toDeployment.basepath" is "/orders/items"

  # Apigee: reference/apis/apigee/rest/v1/organizations.environments.apis.revisions.deployments/generateDeployChangeReport
  Scenario: The report is a dry run: nothing is deployed
    Given a proxy "billing" with base path "/billing"
    And the inline bundle is imported
    When I call the management API POST /environments/test/apis/billing/revisions/1/deployments:generateDeployChangeReport
    Then the management API status is 200
    And the management API JSON at "routingConflicts" has 0 items
    And the management API JSON at "routingChanges" has 0 items
    When I call the management API GET /environments/test/apis/billing/deployments
    Then the management API JSON at "deployments" has 0 items

  # Apigee: reference/apis/apigee/rest/v1/organizations.environments.apis.revisions.deployments/generateDeployChangeReport
  # Apigee: reference/apis/apigee/rest/v1/DeploymentChangeReport
  # Assumed: the type and subject of a violation are not documented; the
  # report lists the refusal the deploy call would answer.
  @assumed
  Scenario: A deployment that would be refused is reported as a validation error
    Given a proxy "orders" with base path "/orders"
    And the inline bundle is imported
    When I call the management API POST /environments/test/apis/orders/revisions/2/deployments:generateDeployChangeReport
    Then the management API status is 200
    And the management API JSON at "validationErrors.violations" has 1 items
    When I call the management API POST /environments/test/apis/orders/revisions/2/deployments:generateDeployChangeReport?override=true
    Then the management API JSON at "validationErrors.violations" has 0 items
    And the management API JSON at "routingChanges" has 1 items
    And the management API JSON at "routingChanges[0].fromDeployment.revision" is "1"
    And the management API JSON at "routingChanges[0].toDeployment.revision" is "2"

  # Apigee: reference/apis/apigee/rest/v1/organizations.environments.apis.revisions.deployments/generateDeployChangeReport
  Scenario: A revision that does not exist is not found
    When I call the management API POST /environments/test/apis/orders/revisions/9/deployments:generateDeployChangeReport
    Then the management API status is 404

  # Apigee: reference/apis/apigee/rest/v1/organizations.environments.apis.revisions.deployments/generateUndeployChangeReport
  # Apigee: reference/apis/apigee/rest/v1/DeploymentChangeReport
  Scenario: Undeploying leaves the base path to no deployment, and stays a dry run
    When I call the management API POST /environments/test/apis/orders/revisions/1/deployments:generateUndeployChangeReport
    Then the management API status is 200
    And the management API JSON at "routingChanges" has 1 items
    And the management API JSON at "routingChanges[0].fromDeployment.apiProxy" is "orders"
    And the management API JSON at "routingChanges[0].fromDeployment.basepath" is "/orders"
    And the management API JSON at "routingChanges[0].toDeployment" is "null"
    When I call the management API GET /environments/test/apis/orders/deployments
    Then the management API JSON at "deployments" has 1 items
