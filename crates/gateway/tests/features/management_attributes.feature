Feature: Attributes of developers, apps and API products
  Each has `.../attributes` (list; POST replaces them all) and
  `.../attributes/{name}` (get, update, delete).

  Background:
    Given a developer "jane@example.com"
    And an API product "weather" for the proxy "weather"
    And an app "weather-app" of developer "jane@example.com" with the API product "weather"

  # Apigee: reference/apis/apigee/rest/v1/organizations.developers/attributes
  # Apigee: reference/apis/apigee/rest/v1/organizations.developers.attributes/list
  Scenario: Posting a developer's attributes replaces them all
    When I call the management API POST /developers/jane@example.com/attributes with body:
      """
      {"attribute": [{"name": "region", "value": "eu"}, {"name": "tier", "value": "gold"}]}
      """
    Then the management API status is 200
    And the management API JSON at "attribute" has 2 items
    When I call the management API POST /developers/jane@example.com/attributes with body:
      """
      {"attribute": [{"name": "tier", "value": "silver"}]}
      """
    And I call the management API GET /developers/jane@example.com/attributes
    Then the management API JSON at "attribute" has 1 items
    And the management API JSON at "attribute[0].value" is "silver"

  # Apigee: reference/apis/apigee/rest/v1/organizations.developers.attributes/get
  # Apigee: reference/apis/apigee/rest/v1/organizations.developers.attributes/updateDeveloperAttribute
  # Apigee: reference/apis/apigee/rest/v1/organizations.developers.attributes/delete
  Scenario: One developer attribute is read, updated and deleted
    When I call the management API POST /developers/jane@example.com/attributes/region with body:
      """
      {"name": "region", "value": "eu"}
      """
    Then the management API status is 200
    And the management API JSON at "value" is "eu"
    When I call the management API POST /developers/jane@example.com/attributes/region with body:
      """
      {"value": "us"}
      """
    And I call the management API GET /developers/jane@example.com/attributes/region
    Then the management API JSON at "name" is "region"
    And the management API JSON at "value" is "us"
    When I call the management API DELETE /developers/jane@example.com/attributes/region
    Then the management API status is 200
    And the management API JSON at "value" is "us"
    When I call the management API GET /developers/jane@example.com/attributes/region
    Then the management API status is 404

  @assumed
  # Assumed: "The custom attribute limit is 18" (documented); the status of a 19th is not given, 400
  # Apigee: reference/apis/apigee/rest/v1/organizations.developers/attributes
  Scenario: A developer holds at most 18 custom attributes
    When I call the management API POST /developers/jane@example.com/attributes with body:
      """
      {"attribute": [{"name": "a1", "value": "1"}, {"name": "a2", "value": "1"}, {"name": "a3", "value": "1"},
                     {"name": "a4", "value": "1"}, {"name": "a5", "value": "1"}, {"name": "a6", "value": "1"},
                     {"name": "a7", "value": "1"}, {"name": "a8", "value": "1"}, {"name": "a9", "value": "1"},
                     {"name": "a10", "value": "1"}, {"name": "a11", "value": "1"}, {"name": "a12", "value": "1"},
                     {"name": "a13", "value": "1"}, {"name": "a14", "value": "1"}, {"name": "a15", "value": "1"},
                     {"name": "a16", "value": "1"}, {"name": "a17", "value": "1"}, {"name": "a18", "value": "1"},
                     {"name": "a19", "value": "1"}]}
      """
    Then the management API status is 400

  # Apigee: reference/apis/apigee/rest/v1/organizations.developers.apps/attributes
  # Apigee: reference/apis/apigee/rest/v1/organizations.developers.apps.attributes/list
  # Apigee: reference/apis/apigee/rest/v1/organizations.developers.apps.attributes/updateDeveloperAppAttribute
  # Apigee: reference/apis/apigee/rest/v1/organizations.developers.apps.attributes/delete
  Scenario: An app's attributes are replaced, and one is updated and deleted
    When I call the management API POST /developers/jane@example.com/apps/weather-app/attributes with body:
      """
      {"attribute": [{"name": "DisplayName", "value": "Weather"}]}
      """
    Then the management API status is 200
    And the management API JSON at "attribute[0].name" is "DisplayName"
    When I call the management API POST /developers/jane@example.com/apps/weather-app/attributes/DisplayName with body:
      """
      {"name": "DisplayName", "value": "Weather App"}
      """
    And I call the management API GET /developers/jane@example.com/apps/weather-app/attributes
    Then the management API JSON at "attribute[0].value" is "Weather App"
    When I call the management API GET /developers/jane@example.com/apps/weather-app/attributes/DisplayName
    Then the management API JSON at "value" is "Weather App"
    When I call the management API DELETE /developers/jane@example.com/apps/weather-app/attributes/DisplayName
    And I call the management API GET /developers/jane@example.com/apps/weather-app
    Then the management API JSON at "attributes" has 0 items

  # Apigee: reference/apis/apigee/rest/v1/organizations.apiproducts/attributes
  # Apigee: reference/apis/apigee/rest/v1/organizations.apiproducts.attributes/list
  # Apigee: reference/apis/apigee/rest/v1/organizations.apiproducts.attributes/updateApiProductAttribute
  # Apigee: reference/apis/apigee/rest/v1/organizations.apiproducts.attributes/get
  # Apigee: reference/apis/apigee/rest/v1/organizations.apiproducts.attributes/delete
  Scenario: An API product's attributes are replaced, and one is updated, read and deleted
    When I call the management API POST /apiproducts/weather/attributes with body:
      """
      {"attribute": [{"name": "access", "value": "public"}]}
      """
    Then the management API status is 200
    When I call the management API POST /apiproducts/weather/attributes/access with body:
      """
      {"name": "access", "value": "private"}
      """
    And I call the management API GET /apiproducts/weather/attributes/access
    Then the management API JSON at "value" is "private"
    When I call the management API GET /apiproducts/weather
    Then the management API JSON at "attributes[0].value" is "private"
    When I call the management API DELETE /apiproducts/weather/attributes/access
    And I call the management API GET /apiproducts/weather/attributes
    Then the management API JSON at "attribute" has 0 items
