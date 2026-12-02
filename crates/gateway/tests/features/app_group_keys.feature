Feature: The keys of AppGroup apps are verified like developer app keys
  An AppGroup owns apps as a single entity; "API access is managed at the
  credential level for each app", so an AppGroup app's key passes
  VerifyAPIKey on the same terms as a developer app's key.

  Background:
    Given the target server "weather-backend-1" in "test" points at the backend
    And the target server "weather-backend-2" in "test" points at the backend
    And the target server "weather-backend-dr" in "test" points at the backend
    And the Apigee bundle "examples/weatherapi" is deployed to "test"
    And an API product "weather-basic" for the proxy "weatherapi"
    When I call the management API POST /appgroups with body:
      """
      {"name": "partners"}
      """
    And I call the management API POST /appgroups/partners/apps with body:
      """
      {"name": "dashboard", "apiProducts": ["weather-basic"]}
      """
    And the management API JSON at "credentials[0].consumerKey" is kept as "key"

  # Apigee: api-platform/publish/organizing-client-app-ownership ("API access is managed
  # at the credential level for each app")
  # Apigee: reference/policies/verify-api-key-policy
  Scenario: An AppGroup app's key reaches the backend
    When I send GET /v1/weather/forecast/paris?apikey=${key}&units=metric
    Then the response status is 200
    And the backend received a request with path "/data/2.5/forecast/paris"

  # Apigee: reference/apis/apigee/rest/v1/organizations.appgroups.apps/update (action revoke)
  # Apigee: reference/policies/verify-api-key-policy#errorreference
  @assumed
  # Assumed: a revoked AppGroup app is refused as a revoked developer app is (AppNotApproved).
  Scenario: A revoked AppGroup app's key is refused
    When I call the management API PUT /appgroups/partners/apps/dashboard?action=revoke
    And I send GET /v1/weather/current?apikey=${key}
    Then the response status is 401
    And the backend received 0 requests

  # Apigee: reference/apis/apigee/rest/v1/organizations.appgroups.apps/delete
  @assumed
  # Assumed: the key of a deleted app is unknown (InvalidApiKey), as for a developer app.
  Scenario: The key of a deleted AppGroup app is refused
    When I call the management API DELETE /appgroups/partners/apps/dashboard
    And I send GET /v1/weather/current?apikey=${key}
    Then the response status is 401
    And the response JSON at "error" is "invalid_api_key"

  # Apigee: reference/apis/apigee/rest/v1/organizations.appgroups (status: active or inactive)
  @assumed
  # Assumed: an inactive AppGroup's keys are refused as an inactive developer's are
  # (DeveloperStatusNotActive).
  Scenario: The keys of an inactive AppGroup are refused
    When I call the management API PUT /appgroups/partners?action=inactive
    And I send GET /v1/weather/current?apikey=${key}
    Then the response status is 401
    And the backend received 0 requests
