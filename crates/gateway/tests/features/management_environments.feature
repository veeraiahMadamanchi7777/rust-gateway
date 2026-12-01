Feature: Environments through the management API
  Create (an `Operation`), get, list, update (PUT or POST: the whole
  environment, properties included), `modifyEnvironment` (PATCH of
  `nodeConfig`) and delete (an `Operation`).

  # Apigee: reference/apis/apigee/rest/v1/organizations.environments/create
  Scenario: Creating an environment answers a finished Operation holding it
    When I call the management API POST /environments with body:
      """
      {"name": "staging", "displayName": "Staging", "description": "pre-production",
       "properties": {"property": [{"name": "region", "value": "eu"}]}}
      """
    Then the management API status is 200
    And the management API JSON at "done" is "true"
    And the management API JSON at "response.name" is "staging"
    When I call the management API GET /environments/staging
    Then the management API JSON at "displayName" is "Staging"
    And the management API JSON at "description" is "pre-production"
    And the management API JSON at "state" is "ACTIVE"
    And the management API JSON at "properties.property[0].value" is "eu"
    And the management API JSON at "createdAt" is a string of digits

  # Apigee: reference/apis/apigee/rest/v1/organizations.environments/create#query-parameters
  Scenario: The name query parameter names the environment
    When I call the management API POST /environments?name=qa with body:
      """
      {}
      """
    Then the management API status is 200
    When I call the management API GET /environments/qa
    Then the management API status is 200

  @assumed
  # Assumed: the name pattern ^[.\p{Alnum}-_]{1,255}$ is documented, the status of a name outside it is not; 400
  # Apigee: reference/apis/apigee/rest/v1/organizations.environments#Environment
  Scenario: An environment name outside the documented pattern is refused
    When I call the management API POST /environments with body:
      """
      {"name": "bad name"}
      """
    Then the management API status is 400

  # Apigee: reference/apis/apigee/rest/v1/organizations.environments/update
  Scenario: update replaces the environment; properties left out are removed
    When I call the management API POST /environments with body:
      """
      {"name": "staging", "properties": {"property": [{"name": "a", "value": "1"}, {"name": "b", "value": "2"}]}}
      """
    And I call the management API PUT /environments/staging with body:
      """
      {"name": "staging", "description": "changed", "properties": {"property": [{"name": "b", "value": "3"}]}}
      """
    Then the management API status is 200
    And the management API JSON at "description" is "changed"
    And the management API JSON at "properties.property" has 1 items
    And the management API JSON at "properties.property[0].value" is "3"
    And the management API JSON at "state" is "ACTIVE"
    When I call the management API GET /environments/staging
    Then the management API JSON at "properties.property[0].name" is "b"

  # Apigee: reference/apis/apigee/rest/v1/organizations.environments/updateEnvironment
  Scenario: POST to an environment updates it as PUT does
    When I call the management API POST /environments with body:
      """
      {"name": "staging"}
      """
    And I call the management API POST /environments/staging with body:
      """
      {"name": "staging", "displayName": "Stage"}
      """
    Then the management API status is 200
    And the management API JSON at "displayName" is "Stage"

  @assumed
  # Assumed: deploymentType and apiProxyType "cannot be changed" (documented); asking for a change is refused, 400
  # Apigee: reference/apis/apigee/rest/v1/organizations.environments#Environment
  Scenario: The deployment type cannot be changed
    When I call the management API POST /environments with body:
      """
      {"name": "staging", "deploymentType": "PROXY"}
      """
    And I call the management API PUT /environments/staging with body:
      """
      {"name": "staging", "deploymentType": "ARCHIVE"}
      """
    Then the management API status is 400

  # Apigee: reference/apis/apigee/rest/v1/organizations.environments/modifyEnvironment#query-parameters
  Scenario: modifyEnvironment changes nodeConfig and answers an Operation
    When I call the management API POST /environments with body:
      """
      {"name": "staging"}
      """
    And I call the management API PATCH /environments/staging?updateMask=nodeConfig with body:
      """
      {"nodeConfig": {"minNodeCount": "2", "maxNodeCount": "4"}}
      """
    Then the management API status is 200
    And the management API JSON at "done" is "true"
    When I call the management API GET /environments/staging
    Then the management API JSON at "nodeConfig.maxNodeCount" is "4"

  @assumed
  # Assumed: only nodeConfig can be updated this way (documented); another field in the mask is refused, 400
  # Apigee: reference/apis/apigee/rest/v1/organizations.environments/modifyEnvironment#query-parameters
  Scenario: modifyEnvironment refuses fields other than nodeConfig
    When I call the management API POST /environments with body:
      """
      {"name": "staging"}
      """
    And I call the management API PATCH /environments/staging?updateMask=description with body:
      """
      {"description": "no"}
      """
    Then the management API status is 400

  # Apigee: reference/apis/apigee/rest/v1/organizations.environments/delete
  Scenario: Deleting an environment answers an Operation
    When I call the management API POST /environments with body:
      """
      {"name": "staging"}
      """
    And I call the management API DELETE /environments/staging
    Then the management API status is 200
    And the management API JSON at "done" is "true"
    When I call the management API GET /environments/staging
    Then the management API status is 404

  # Apigee: reference/apis/apigee/rest/v1/organizations.environments/update
  # Apigee: reference/api-proxy-configuration-reference#environment-level-ssl-enforcement
  Scenario: A property set by update is in service at once
    Given a TLS backend whose certificate is from an unknown CA
    And a proxy "tls" with base path "/tls" that runs "" on the request
    And this target endpoint XML:
      """
      <TargetEndpoint name="default">
        <HTTPTargetConnection>
          <SSLInfo>
            <Enabled>true</Enabled>
            <IgnoreValidationErrors>true</IgnoreValidationErrors>
          </SSLInfo>
          <URL>https://${tls.backend}/v1</URL>
        </HTTPTargetConnection>
      </TargetEndpoint>
      """
    And the inline bundle is deployed to "test"
    When I send GET /tls/charges
    Then the response status is 200
    When I call the management API PUT /environments/test with body:
      """
      {"name": "test", "properties": {"property": [{"name": "features.SSLInfo.Enforce", "value": "true"}]}}
      """
    And I send GET /tls/charges
    Then the response status is 503
