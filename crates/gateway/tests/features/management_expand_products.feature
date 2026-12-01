Feature: Expanding the API product list
  `GET apiproducts` gives the product names unless `expand=true`.

  Background:
    Given an API product "weather" for the proxy "weather"

  @assumed
  # Assumed: "Lists all API product names" (documented); each as {"name"}, as Apigee answers
  # Apigee: reference/apis/apigee/rest/v1/organizations.apiproducts/list#response-body
  Scenario: Without expand each product is listed by name only
    When I call the management API GET /apiproducts
    Then the management API JSON at "apiProduct[0].name" is "weather"
    And the management API JSON at "apiProduct[0].proxies" is "null"

  # Apigee: reference/apis/apigee/rest/v1/organizations.apiproducts/list#query-parameters
  Scenario: expand gives the whole product
    When I call the management API GET /apiproducts?expand=true
    Then the management API JSON at "apiProduct[0].name" is "weather"
    And the management API JSON at "apiProduct[0].proxies[0]" is "weather"
