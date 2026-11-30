Feature: API key verification
  The weatherapi example checks an API key with VerifyAPIKey and answers
  a missing or unknown key from its own fault rule. Converted from
  tests/e2e/weather.rs and tests/e2e/keys.rs as a worked example.

  Background:
    Given the target server "weather-backend-1" in "test" points at the backend
    And the target server "weather-backend-2" in "test" points at the backend
    And the target server "weather-backend-dr" in "test" points at the backend
    And the Apigee bundle "examples/weatherapi" is deployed to "test"
    And an API product "weather-basic" for the proxy "weatherapi"
    And a developer "ada@example.com"
    And an app "weather-app" of developer "ada@example.com" with the API product "weather-basic"

  # Apigee: reference/policies/verify-api-key-policy
  # Apigee: reference/policies/assign-message-policy#remove
  Scenario: A call with a valid key reaches the backend without the key
    When I send GET /v1/weather/forecast/paris?apikey=${key}&units=metric
    Then the response status is 200
    And the backend received a request with path "/data/2.5/forecast/paris"
    And the backend received a request with query parameter "units" equal to "metric"
    And the backend received a request without the query parameter "apikey"

  # VerifyAPIKey raises FailedToResolveAPIKey (no key) and InvalidApiKey
  # (unknown key), both with status 401:
  # https://docs.cloud.google.com/apigee/docs/api-platform/reference/policies/verify-api-key-policy#errorreference
  # The example's FaultRule replaces the body (AM-InvalidKey).
  # Apigee: reference/policies/verify-api-key-policy#errorreference
  Scenario Outline: A call without a valid key is refused and never reaches the backend
    When I send GET <path>
    Then the response status is 401
    And the response JSON at "error" is "invalid_api_key"
    And the backend received 0 requests

    Examples:
      | path                                 |
      | /v1/weather/current                  |
      | /v1/weather/current?apikey=not-a-key |

  # A revoked key raises ApiKeyNotApproved with status 401 (same page). The
  # example copies the fault name into X-Fault-Name (AM-DefaultFault).
  # Apigee: reference/policies/verify-api-key-policy#errorreference
  Scenario: A revoked key is refused at once and works again when approved
    Given the key of app "weather-app" of developer "ada@example.com" is revoked
    When I send GET /v1/weather/current?apikey=${key}
    Then the response status is 401
    And the response header "X-Fault-Name" is "ApiKeyNotApproved"
    Given the key of app "weather-app" of developer "ada@example.com" is approved
    When I send GET /v1/weather/current?apikey=${key}
    Then the response status is 200
