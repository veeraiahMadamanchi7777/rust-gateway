Feature: AppGroup apps and their keys through the management API
  `appgroups/{group}/apps`: create (a key for its API products), get,
  list, update, delete; `.../keys`: create, get, update, delete; and a
  key's API products approved, revoked or removed.

  Background:
    Given an API product "weather" for the proxy "weather"
    And an API product "forecast" for the proxy "forecast"
    When I call the management API POST /appgroups with body:
      """
      {"name": "partners"}
      """
    And I call the management API POST /appgroups/partners/apps with body:
      """
      {"name": "dashboard", "apiProducts": ["weather"], "callbackUrl": "https://example.com/cb"}
      """
    And the management API JSON at "credentials[0].consumerKey" is kept as "key"

  # Apigee: reference/apis/apigee/rest/v1/organizations.appgroups.apps/create
  Scenario: Creating an app generates a key for its API products
    When I call the management API GET /appgroups/partners/apps/dashboard
    Then the management API status is 200
    And the management API JSON at "appGroup" is "partners"
    And the management API JSON at "status" is "approved"
    And the management API JSON at "callbackUrl" is "https://example.com/cb"
    And the management API JSON at "credentials[0].apiProducts[0].apiproduct" is "weather"
    And the management API JSON at "createdAt" is a string of digits

  # Apigee: reference/apis/apigee/rest/v1/organizations.appgroups.apps/list
  Scenario: The apps of an AppGroup are listed
    When I call the management API GET /appgroups/partners/apps
    Then the management API JSON at "appGroupApps" has 1 items
    And the management API JSON at "appGroupApps[0].name" is "dashboard"

  # Apigee: reference/apis/apigee/rest/v1/organizations.appgroups.apps/update
  Scenario: update replaces the attributes, generates a key for a new API product, and action revokes the app
    When I call the management API PUT /appgroups/partners/apps/dashboard with body:
      """
      {"name": "dashboard", "apiProducts": ["weather", "forecast"], "attributes": [{"name": "a", "value": "1"}]}
      """
    Then the management API status is 200
    And the management API JSON at "credentials" has 2 items
    And the management API JSON at "attributes[0].name" is "a"
    When I call the management API PUT /appgroups/partners/apps/dashboard?action=revoke
    Then the management API JSON at "status" is "revoked"

  @assumed
  # Assumed: the app name "cannot be changed" (documented); asking for it is refused, 400
  # Apigee: reference/apis/apigee/rest/v1/organizations.appgroups.apps/update
  Scenario: update refuses to rename the app
    When I call the management API PUT /appgroups/partners/apps/dashboard with body:
      """
      {"name": "renamed"}
      """
    Then the management API status is 400

  # Apigee: reference/apis/apigee/rest/v1/organizations.appgroups.apps.keys/create
  # Apigee: reference/apis/apigee/rest/v1/organizations.appgroups.apps.keys/get
  Scenario: A custom key is created approved without API products, and read
    When I call the management API POST /appgroups/partners/apps/dashboard/keys with body:
      """
      {"consumerKey": "partner-key", "consumerSecret": "partner-secret", "apiProducts": ["weather"]}
      """
    Then the management API status is 200
    And the management API JSON at "status" is "approved"
    And the management API JSON at "apiProducts" has 0 items
    When I call the management API GET /appgroups/partners/apps/dashboard/keys/partner-key
    Then the management API JSON at "consumerSecret" is "partner-secret"

  # Apigee: reference/apis/apigee/rest/v1/organizations.appgroups.apps.keys/updateAppGroupAppKey
  Scenario: updateAppGroupAppKey appends API products and replaces scopes and attributes
    When I call the management API POST /appgroups/partners/apps/dashboard/keys/${key} with body:
      """
      {"apiProducts": ["forecast", "weather"], "appGroupAppKey": {"scopes": ["read"], "attributes": [{"name": "x", "value": "y"}]}}
      """
    Then the management API status is 200
    And the management API JSON at "apiProducts" has 2 items
    And the management API JSON at "scopes[0]" is "read"
    And the management API JSON at "attributes[0].name" is "x"
    When I call the management API POST /appgroups/partners/apps/dashboard/keys/${key} with body:
      """
      {"action": "revoke"}
      """
    Then the management API JSON at "status" is "revoked"

  # Apigee: reference/apis/apigee/rest/v1/organizations.appgroups.apps.keys.apiproducts/updateAppGroupAppKeyApiProduct
  # Apigee: reference/apis/apigee/rest/v1/organizations.appgroups.apps.keys.apiproducts/delete
  Scenario: A key's API product is revoked, then removed
    When I call the management API POST /appgroups/partners/apps/dashboard/keys/${key}/apiproducts/weather?action=revoke
    Then the management API status is 200
    When I call the management API GET /appgroups/partners/apps/dashboard/keys/${key}
    Then the management API JSON at "apiProducts[0].status" is "revoked"
    When I call the management API DELETE /appgroups/partners/apps/dashboard/keys/${key}/apiproducts/weather
    Then the management API status is 200
    And the management API JSON at "apiProducts" has 0 items

  # Apigee: reference/apis/apigee/rest/v1/organizations.appgroups.apps.keys/delete
  # Apigee: reference/apis/apigee/rest/v1/organizations.appgroups.apps/delete
  Scenario: A key and then the app are deleted
    When I call the management API DELETE /appgroups/partners/apps/dashboard/keys/${key}
    Then the management API status is 200
    And the management API JSON at "consumerKey" is "${key}"
    When I call the management API DELETE /appgroups/partners/apps/dashboard
    Then the management API status is 200
    When I call the management API GET /appgroups/partners/apps/dashboard
    Then the management API status is 404
