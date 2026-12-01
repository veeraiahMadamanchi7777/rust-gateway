Feature: Developer app keys through the management API
  `developers/{d}/apps/{app}/keys`: create, get, update (add API products,
  attributes, scopes, approve or revoke), replace the scopes, delete; and a
  key's API products approved, revoked or removed.

  Background:
    Given a developer "jane@example.com"
    And an API product "weather" for the proxy "weather"
    And an API product "forecast" for the proxy "forecast"
    And an app "weather-app" of developer "jane@example.com" with the API product "weather"

  # Apigee: reference/apis/apigee/rest/v1/organizations.developers.apps.keys/create
  Scenario: A created key starts approved, with no API products, even when asked otherwise
    When I call the management API POST /developers/jane@example.com/apps/weather-app/keys with body:
      """
      {"consumerKey": "imported-key_1", "consumerSecret": "imported-secret-1", "status": "revoked",
       "apiProducts": ["weather"]}
      """
    Then the management API status is 200
    And the management API JSON at "consumerKey" is "imported-key_1"
    And the management API JSON at "consumerSecret" is "imported-secret-1"
    And the management API JSON at "status" is "approved"
    And the management API JSON at "apiProducts" has 0 items

  @assumed
  # Assumed: keys may hold letters, numbers, underscores and hyphens only (documented); other characters are refused, 400
  # Apigee: reference/apis/apigee/rest/v1/organizations.developers.apps.keys/create
  Scenario: A key with other characters is refused
    When I call the management API POST /developers/jane@example.com/apps/weather-app/keys with body:
      """
      {"consumerKey": "not/allowed", "consumerSecret": "secret"}
      """
    Then the management API status is 400

  # Apigee: reference/apis/apigee/rest/v1/organizations.developers.apps.keys/updateDeveloperAppKey
  Scenario: updateDeveloperAppKey adds API products and replaces the key's attributes
    When I call the management API POST /developers/jane@example.com/apps/weather-app/keys/${key} with body:
      """
      {"apiProducts": ["forecast"], "attributes": [{"name": "tier", "value": "gold"}]}
      """
    Then the management API status is 200
    And the management API JSON at "apiProducts" has 2 items
    And the management API JSON at "apiProducts[1].apiproduct" is "forecast"
    And the management API JSON at "attributes[0].value" is "gold"

  # Apigee: reference/apis/apigee/rest/v1/organizations.developers.apps.keys/updateDeveloperAppKey#query-parameters
  Scenario: action revokes and approves the key, returning it
    When I call the management API POST /developers/jane@example.com/apps/weather-app/keys/${key}?action=revoke
    Then the management API status is 200
    And the management API JSON at "status" is "revoked"
    When I call the management API POST /developers/jane@example.com/apps/weather-app/keys/${key}?action=approve
    Then the management API JSON at "status" is "approved"

  # Apigee: reference/apis/apigee/rest/v1/organizations.developers.apps.keys/replaceDeveloperAppKey
  Scenario: replaceDeveloperAppKey replaces the key's scopes
    When I call the management API PUT /developers/jane@example.com/apps/weather-app/keys/${key} with body:
      """
      {"scopes": ["read", "write"]}
      """
    Then the management API status is 200
    And the management API JSON at "scopes" has 2 items
    When I call the management API PUT /developers/jane@example.com/apps/weather-app/keys/${key} with body:
      """
      {"scopes": ["read"]}
      """
    Then the management API JSON at "scopes" has 1 items
    When I call the management API GET /developers/jane@example.com/apps/weather-app/keys/${key}
    Then the management API JSON at "scopes[0]" is "read"

  # Apigee: reference/apis/apigee/rest/v1/organizations.developers.apps.keys.apiproducts/updateDeveloperAppKeyApiProduct
  Scenario: A key's API product is revoked and approved, answering an empty object
    When I call the management API POST /developers/jane@example.com/apps/weather-app/keys/${key}/apiproducts/weather?action=revoke
    Then the management API status is 200
    And the management API JSON at "" is "{}"
    When I call the management API GET /developers/jane@example.com/apps/weather-app/keys/${key}
    Then the management API JSON at "apiProducts[0].status" is "revoked"
    When I call the management API POST /developers/jane@example.com/apps/weather-app/keys/${key}/apiproducts/weather?action=approve
    And I call the management API GET /developers/jane@example.com/apps/weather-app/keys/${key}
    Then the management API JSON at "apiProducts[0].status" is "approved"

  # Apigee: reference/apis/apigee/rest/v1/organizations.developers.apps.keys.apiproducts/delete
  Scenario: Removing an API product from a key keeps the key and returns it
    When I call the management API DELETE /developers/jane@example.com/apps/weather-app/keys/${key}/apiproducts/weather
    Then the management API status is 200
    And the management API JSON at "consumerKey" is "${key}"
    And the management API JSON at "apiProducts" has 0 items

  # Apigee: reference/apis/apigee/rest/v1/organizations.developers.apps.keys/get
  # Apigee: reference/apis/apigee/rest/v1/organizations.developers.apps.keys/delete
  Scenario: A key can be read and deleted
    When I call the management API GET /developers/jane@example.com/apps/weather-app/keys/${key}
    Then the management API status is 200
    And the management API JSON at "consumerSecret" is "${secret}"
    And the management API JSON at "issuedAt" is a string of digits
    When I call the management API DELETE /developers/jane@example.com/apps/weather-app/keys/${key}
    Then the management API status is 200
    And the management API JSON at "consumerKey" is "${key}"
    When I call the management API GET /developers/jane@example.com/apps/weather-app/keys/${key}
    Then the management API status is 404
