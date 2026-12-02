# `rust-gateway import aws` with API keys (`get-api-keys --include-values`),
# usage plans (`get-usage-plans`) and their keys (`get-usage-plan-keys`).
# The AWS documentation could not be read from the build environment
# (docs.aws.amazon.com is not on its network allowlist), so every scenario
# is written from AWS's documented behaviour as known, and tagged.
@import-aws
Feature: import aws translates API keys and usage plans

  # AWS: docs.aws.amazon.com/apigateway/latest/developerguide/api-gateway-api-usage-plans.html
  # AWS: docs.aws.amazon.com/apigateway/latest/developerguide/api-gateway-api-key-source.html
  @assumed @jump-aws-api-key
  # Assumed: AWS docs not reachable from the build environment; a method with apiKeyRequired takes the key in x-api-key, the key must be in a usage plan of the API's stage, and the plan's quota counts the key's calls per period
  Scenario: The keys that worked on AWS work here, within their usage plan's quota
    Given this AWS export:
      """
      openapi: "3.0.1"
      info: {title: orders, version: "1"}
      servers:
      - url: "https://a1b2c3d4e5.execute-api.eu-west-1.amazonaws.com/{basePath}"
        variables: {basePath: {default: "/prod"}}
      paths:
        /orders/{id}:
          get:
            security:
            - api_key: []
            x-amazon-apigateway-integration:
              type: http_proxy
              httpMethod: GET
              uri: "https://orders.internal.example.com/orders/{id}"
              requestParameters:
                integration.request.path.id: method.request.path.id
        /status:
          get:
            x-amazon-apigateway-integration:
              type: http_proxy
              httpMethod: GET
              uri: "https://orders.internal.example.com/status"
      components:
        securitySchemes:
          api_key:
            type: apiKey
            name: x-api-key
            in: header
      """
    And the AWS file "api-keys.json":
      """
      {"items": [
        {"id": "k1alpha", "value": "aws-key-alpha-0123456789", "name": "alpha-mobile", "enabled": true,
         "stageKeys": [], "createdDate": "2024-05-01T10:00:00+00:00", "lastUpdatedDate": "2024-05-01T10:00:00+00:00"},
        {"id": "k2bravo", "value": "aws-key-bravo-0123456789", "name": "bravo-partner", "enabled": true, "stageKeys": []},
        {"id": "k3old", "value": "aws-key-old-0123456789", "name": "old-client", "enabled": false, "stageKeys": []}
      ]}
      """
    And the AWS file "usage-plans.json":
      """
      {"items": [
        {"id": "p1gold", "name": "Gold", "description": "partners",
         "apiStages": [{"apiId": "a1b2c3d4e5", "stage": "prod"}],
         "quota": {"limit": 2, "offset": 0, "period": "DAY"}}
      ]}
      """
    And the AWS file "usage-plan-keys-p1gold.json":
      """
      {"items": [{"id": "k1alpha", "type": "API_KEY", "value": "aws-key-alpha-0123456789", "name": "alpha-mobile"}]}
      """
    When I import it
    Then the import exit code is 0
    And the import report lists "usage plan Gold" as "translated"
    And the import report lists "API key alpha-mobile" as "translated"
    And the import report lists "API key old-client" as "translated"
    And the import report lists "authorization api-key (GET /orders/{id})" as "approximated"
    And the import report does not mention "aws-key-alpha-0123456789"
    And no imported bundle contains "aws-key-alpha-0123456789"
    And the imported file "config/org/importKeys.json" contains "aws-key-alpha-0123456789"
    And every imported bundle passes migrate-check
    When I deploy the import to "test"
    And I send GET /prod/orders/1
    Then the response status is 401
    When I send GET /prod/status
    Then the response status is 200
    When I send GET /prod/orders/1 with headers:
      | name      | value                    |
      | x-api-key | aws-key-bravo-0123456789 |
    Then the response status is 401
    When I send GET /prod/orders/1 with headers:
      | name      | value                  |
      | x-api-key | aws-key-old-0123456789 |
    Then the response status is 401
    When I send GET /prod/orders/1 with headers:
      | name      | value                    |
      | x-api-key | aws-key-alpha-0123456789 |
    And I send GET /prod/orders/2 with headers:
      | name      | value                    |
      | x-api-key | aws-key-alpha-0123456789 |
    And I send GET /prod/orders/3 with headers:
      | name      | value                    |
      | x-api-key | aws-key-alpha-0123456789 |
    Then the response statuses were "401, 200, 401, 401, 200, 200, 429"

  # AWS: docs.aws.amazon.com/apigateway/latest/developerguide/api-gateway-request-throttling.html
  @assumed @jump-aws-api-key
  # Assumed: AWS docs not reachable from the build environment; a usage plan's rateLimit is steady-state requests per second per key, and burstLimit the bucket size, which SpikeArrest does not have
  Scenario: A usage plan's throttle rate becomes a spike arrest per key
    Given this AWS export:
      """
      openapi: "3.0.1"
      info: {title: orders, version: "1"}
      servers:
      - url: "https://a1b2c3d4e5.execute-api.eu-west-1.amazonaws.com/{basePath}"
        variables: {basePath: {default: "/prod"}}
      security:
      - api_key: []
      paths:
        /orders:
          get:
            x-amazon-apigateway-integration:
              type: http_proxy
              httpMethod: GET
              uri: "https://orders.internal.example.com/orders"
      components:
        securitySchemes:
          api_key: {type: apiKey, name: x-api-key, in: header}
      """
    And the AWS file "api-keys.json":
      """
      {"items": [{"id": "k1", "value": "aws-key-silver-0123456789", "name": "silver-app", "enabled": true}]}
      """
    And the AWS file "usage-plans.json":
      """
      {"items": [{"id": "p2", "name": "Silver", "apiStages": [{"apiId": "a1b2c3d4e5", "stage": "prod"}],
                  "throttle": {"burstLimit": 5, "rateLimit": 1.0}}]}
      """
    And the AWS file "usage-plan-keys.json":
      """
      {"items": [{"id": "k1", "type": "API_KEY", "value": "aws-key-silver-0123456789", "name": "silver-app"}]}
      """
    When I import it
    Then the import exit code is 0
    And the import report lists "usage plan Silver" as "approximated"
    And the import report mentions "burstLimit"
    And every imported bundle passes migrate-check
    When I deploy the import to "test"
    And I send GET /prod/orders with headers:
      | name      | value                     |
      | x-api-key | aws-key-silver-0123456789 |
    And I send GET /prod/orders with headers:
      | name      | value                     |
      | x-api-key | aws-key-silver-0123456789 |
    Then the response statuses were "200, 429"

  # AWS: docs.aws.amazon.com/cli/latest/reference/apigateway/get-api-keys.html (--include-values)
  @assumed
  # Assumed: AWS docs not reachable from the build environment; get-api-keys prints the key values only with --include-values
  Scenario: A key exported without its value is not translated
    Given this AWS export:
      """
      openapi: "3.0.1"
      info: {title: orders, version: "1"}
      paths:
        /orders:
          get:
            x-amazon-apigateway-integration: {type: http_proxy, httpMethod: GET, uri: "https://orders.internal.example.com/orders"}
      """
    And the AWS file "api-keys.json":
      """
      {"items": [{"id": "k9", "name": "no-value", "enabled": true, "stageKeys": []}]}
      """
    When I import it
    Then the import exit code is 1
    And the import report lists "API key no-value" as "not translated"
    And the import report mentions "--include-values"
