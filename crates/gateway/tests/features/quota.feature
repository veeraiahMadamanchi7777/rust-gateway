Feature: Quota from the API product
  The weatherapi example counts calls against the quota of the key's API
  product. Converted from tests/e2e/keys.rs as a worked example.

  Background:
    Given the target server "weather-backend-1" in "test" points at the backend
    And the target server "weather-backend-2" in "test" points at the backend
    And the target server "weather-backend-dr" in "test" points at the backend
    And the Apigee bundle "examples/weatherapi" is deployed to "test"
    And an API product "weather-basic" for the proxy "weatherapi" with a quota of 2 per 1 minute
    And a developer "ada@example.com"
    And an app "weather-app" of developer "ada@example.com" with the API product "weather-basic"

  # Quota raises QuotaViolation with status 429 and error code
  # policies.ratelimit.QuotaViolation:
  # https://docs.cloud.google.com/apigee/docs/api-platform/reference/policies/quota-policy#errorreference
  # Apigee: reference/policies/quota-policy#errorreference
  Scenario: The call after the last allowed one gets the quota violation fault
    When I send GET /v1/weather/current?apikey=${key} 3 times
    Then the response statuses were "200, 200, 429"
    And the response header "X-Fault-Name" is "QuotaViolation"
    And the fault name is "QuotaViolation"
    And the fault code is "policies.ratelimit.QuotaViolation"
    And the backend received 2 requests

  # Apigee: reference/policies/quota-policy#interval
  Scenario: The count starts again in the next interval
    When I send GET /v1/weather/current?apikey=${key} 3 times
    Then the response status is 429
    Given the clock advances 1 minute
    When I send GET /v1/weather/current?apikey=${key}
    Then the response status is 200
