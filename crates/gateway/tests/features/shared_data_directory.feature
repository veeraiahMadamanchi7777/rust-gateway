# Two gateway processes on one data directory (file stores) is this
# gateway's own deployment choice; Apigee has no counterpart.
@gateway-only
Feature: Two gateway processes share one data directory
  A change made through one process is picked up by the other: the file
  store notices records another process wrote and announces them on its
  change feed. Version checks hold across processes.

  Scenario: A proxy deployed through a second process is served by the first
    Given a second gateway process on the same data directory
    When the second process deploys the Apigee bundle "compat/js-headers" to "test"
    And I send GET /js/status
    Then the response status is 200

  Scenario: A target server changed through a second process is used by the first
    Given the target server "weather-backend-1" in "test" points at the backend
    And the target server "weather-backend-2" in "test" points at the backend
    And the target server "weather-backend-dr" in "test" points at the backend
    And the Apigee bundle "examples/weatherapi" is deployed to "test"
    And a second gateway process on the same data directory
    When the second process calls the management API DELETE /environments/test/apis/weatherapi/revisions/1/deployments
    And I send GET /v1/weather/current
    Then the response status is 404

  Scenario: A record created by one process cannot be created again by the other
    Given a second gateway process on the same data directory
    When I call the management API POST /environments/test/targetservers with body:
      """
      {"name": "orders", "host": "orders.internal.example.com", "port": 443}
      """
    And the second process calls the management API POST /environments/test/targetservers with body:
      """
      {"name": "orders", "host": "other.internal.example.com", "port": 443}
      """
    Then the management API status is 409
