Feature: Developer apps through the management API
  `developers/{developer}/apps`: create, get, update, approve or revoke,
  generate a key pair, delete. Bodies are Apigee's `DeveloperApp`.

  Background:
    Given a developer "jane@example.com"
    And an API product "weather" for the proxy "weather"
    And an API product "forecast" for the proxy "forecast"

  # Apigee: reference/apis/apigee/rest/v1/organizations.developers.apps/create
  # Apigee: reference/apis/apigee/rest/v1/organizations.developers.apps#DeveloperApp
  Scenario: Creating an app generates a key for its API products
    When I call the management API POST /developers/jane@example.com/apps with body:
      """
      {"name": "weather-app", "apiProducts": ["weather"], "callbackUrl": "https://example.com/cb",
       "attributes": [{"name": "DisplayName", "value": "Weather App"}]}
      """
    Then the management API status is 200
    And the management API JSON at "name" is "weather-app"
    And the management API JSON at "status" is "approved"
    And the management API JSON at "callbackUrl" is "https://example.com/cb"
    And the management API JSON at "attributes[0].value" is "Weather App"
    And the management API JSON at "credentials" has 1 items
    And the management API JSON at "credentials[0].status" is "approved"
    And the management API JSON at "credentials[0].apiProducts[0].apiproduct" is "weather"
    And the management API JSON at "credentials[0].apiProducts[0].status" is "approved"
    And the management API JSON at "credentials[0].expiresAt" is "-1"

  # Apigee: reference/apis/apigee/rest/v1/organizations.developers.apps#DeveloperApp
  Scenario: createdAt and lastModifiedAt are int64 strings, as are a key's times
    When I call the management API POST /developers/jane@example.com/apps with body:
      """
      {"name": "weather-app", "apiProducts": ["weather"]}
      """
    Then the management API JSON at "createdAt" is a string of digits
    And the management API JSON at "lastModifiedAt" is a string of digits
    And the management API JSON at "credentials[0].issuedAt" is a string of digits

  # Apigee: reference/apis/apigee/rest/v1/organizations.developers.apps#DeveloperApp
  Scenario: keyExpiresIn sets when the generated key expires, in milliseconds
    When I call the management API POST /developers/jane@example.com/apps with body:
      """
      {"name": "weather-app", "apiProducts": ["weather"], "keyExpiresIn": "3600000"}
      """
    Then the management API JSON at "credentials[0].expiresAt" is a string of digits
    And the management API JSON at "credentials[0].expiresAt" is "credentials[0].issuedAt" plus 3600000

  # Apigee: reference/apis/apigee/rest/v1/organizations.developers.apps/update
  Scenario: update replaces the attributes and callback URL
    Given an app "weather-app" of developer "jane@example.com" with the API product "weather"
    When I call the management API PUT /developers/jane@example.com/apps/weather-app with body:
      """
      {"name": "weather-app", "callbackUrl": "https://example.com/new",
       "attributes": [{"name": "tier", "value": "gold"}]}
      """
    Then the management API status is 200
    And the management API JSON at "callbackUrl" is "https://example.com/new"
    And the management API JSON at "attributes" has 1 items
    And the management API JSON at "attributes[0].name" is "tier"

  # Apigee: reference/apis/apigee/rest/v1/organizations.developers.apps/update
  Scenario: update with a new API product generates a key for it
    Given an app "weather-app" of developer "jane@example.com" with the API product "weather"
    When I call the management API PUT /developers/jane@example.com/apps/weather-app with body:
      """
      {"name": "weather-app", "apiProducts": ["weather", "forecast"]}
      """
    Then the management API status is 200
    And the management API JSON at "credentials" has 2 items
    And the management API JSON at "credentials[1].apiProducts[0].apiproduct" is "forecast"

  @assumed
  # Assumed: update "cannot update" the app name or its scopes (documented); asking for either is refused, 400
  # Apigee: reference/apis/apigee/rest/v1/organizations.developers.apps/update
  Scenario: update refuses to change the app name or its scopes
    Given an app "weather-app" of developer "jane@example.com" with the API product "weather"
    When I call the management API PUT /developers/jane@example.com/apps/weather-app with body:
      """
      {"name": "renamed-app"}
      """
    Then the management API status is 400
    When I call the management API PUT /developers/jane@example.com/apps/weather-app with body:
      """
      {"name": "weather-app", "scopes": ["read"]}
      """
    Then the management API status is 400

  # Apigee: reference/apis/apigee/rest/v1/organizations.developers.apps/generateKeyPairOrUpdateDeveloperAppStatus
  Scenario: Posting the app without an action generates a new key pair and replaces the attributes and callback URL
    Given an app "weather-app" of developer "jane@example.com" with the API product "weather"
    When I call the management API POST /developers/jane@example.com/apps/weather-app with body:
      """
      {"name": "weather-app", "apiProducts": ["forecast"], "callbackUrl": "https://example.com/rotated",
       "attributes": [{"name": "rotated", "value": "yes"}]}
      """
    Then the management API status is 200
    And the management API JSON at "credentials" has 2 items
    And the management API JSON at "credentials[1].apiProducts[0].apiproduct" is "forecast"
    And the management API JSON at "callbackUrl" is "https://example.com/rotated"
    And the management API JSON at "attributes[0].name" is "rotated"

  # Apigee: reference/apis/apigee/rest/v1/organizations.developers.apps/generateKeyPairOrUpdateDeveloperAppStatus
  Scenario: Revoking an app answers 204, and its keys stop working though they are approved
    Given the target server "weather-backend-1" in "test" points at the backend
    And the target server "weather-backend-2" in "test" points at the backend
    And the target server "weather-backend-dr" in "test" points at the backend
    And the Apigee bundle "examples/weatherapi" is deployed to "test"
    And an API product "weather-product" for the proxy "weatherapi"
    And an app "caller" of developer "jane@example.com" with the API product "weather-product"
    When I call the management API POST /developers/jane@example.com/apps/caller?action=revoke
    Then the management API status is 204
    When I send GET /v1/weather/forecast/paris?apikey=${key}
    Then the response status is 401
    When I call the management API POST /developers/jane@example.com/apps/caller?action=approve
    Then the management API status is 204
    When I send GET /v1/weather/forecast/paris?apikey=${key}
    Then the response status is 200

  @assumed
  # Assumed: the page lists approve and revoke only; another action is refused, 400
  # Apigee: reference/apis/apigee/rest/v1/organizations.developers.apps/generateKeyPairOrUpdateDeveloperAppStatus#query-parameters
  Scenario: An app action other than approve or revoke is refused
    Given an app "weather-app" of developer "jane@example.com" with the API product "weather"
    When I call the management API POST /developers/jane@example.com/apps/weather-app?action=suspend
    Then the management API status is 400

  # Apigee: reference/apis/apigee/rest/v1/organizations.developers.apps/get
  # Apigee: reference/apis/apigee/rest/v1/organizations.developers.apps/delete
  Scenario: An app can be read and deleted
    Given an app "weather-app" of developer "jane@example.com" with the API product "weather"
    When I call the management API GET /developers/jane@example.com/apps/weather-app
    Then the management API status is 200
    And the management API JSON at "credentials[0].consumerKey" is "${key}"
    When I call the management API DELETE /developers/jane@example.com/apps/weather-app
    Then the management API status is 200
    And the management API JSON at "name" is "weather-app"
    When I call the management API GET /developers/jane@example.com/apps/weather-app
    Then the management API status is 404
