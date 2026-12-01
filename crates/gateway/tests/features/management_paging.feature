Feature: Paging the API product list
  Apigee pages the API product list with `startKey` and `count`. Products
  come back sorted by name here, so a page is predictable.

  Background:
    When I call the management API POST /apiproducts with body:
      """
      {"name": "alpha"}
      """
    And I call the management API POST /apiproducts with body:
      """
      {"name": "bravo"}
      """
    And I call the management API POST /apiproducts with body:
      """
      {"name": "charlie"}
      """
    And I call the management API POST /apiproducts with body:
      """
      {"name": "delta"}
      """

  # Apigee: reference/apis/apigee/rest/v1/organizations.apiproducts/list#query-parameters
  Scenario: Without paging parameters every product is listed
    When I call the management API GET /apiproducts
    Then the management API status is 200
    And the management API JSON at "apiProduct" has 4 items

  # Apigee: reference/apis/apigee/rest/v1/organizations.apiproducts/list#query-parameters
  Scenario: count limits how many products are returned
    When I call the management API GET /apiproducts?count=2
    Then the management API status is 200
    And the management API JSON at "apiProduct" has 2 items
    And the management API JSON at "apiProduct[0].name" is "alpha"
    And the management API JSON at "apiProduct[1].name" is "bravo"

  # Apigee: reference/apis/apigee/rest/v1/organizations.apiproducts/list#query-parameters
  Scenario: startKey starts the list at the named product, which is included
    When I call the management API GET /apiproducts?startKey=charlie&count=2
    Then the management API status is 200
    And the management API JSON at "apiProduct" has 2 items
    And the management API JSON at "apiProduct[0].name" is "charlie"
    And the management API JSON at "apiProduct[1].name" is "delta"

  @assumed
  # Assumed: the reference does not say what an unknown startKey returns; an empty list here.
  Scenario: An unknown startKey returns no products
    When I call the management API GET /apiproducts?startKey=zulu
    Then the management API status is 200
    And the management API JSON at "apiProduct" has 0 items
