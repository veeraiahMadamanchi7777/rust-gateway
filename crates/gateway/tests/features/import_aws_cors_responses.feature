# `rust-gateway import aws`: CORS (an HTTP API's `x-amazon-apigateway-cors`,
# a REST API's OPTIONS mock methods) and gateway responses
# (`x-amazon-apigateway-gateway-responses`). The AWS documentation could
# not be read from the build environment (docs.aws.amazon.com is not on
# its network allowlist), so every scenario is written from AWS's
# documented behaviour as known, and tagged.
@import-aws
Feature: import aws translates CORS and gateway responses

  # AWS: docs.aws.amazon.com/apigateway/latest/developerguide/http-api-cors.html
  @assumed @jump-aws-cors
  # Assumed: AWS docs not reachable from the build environment; with CORS configured an HTTP API answers preflight requests itself, without calling the integration, and adds the CORS headers to the other responses
  Scenario: An HTTP API's CORS configuration answers preflight requests
    Given this AWS export:
      """
      openapi: "3.0.1"
      info: {title: orders, version: "1"}
      servers:
      - url: "https://k1l2m3n4o5.execute-api.eu-west-1.amazonaws.com/{basePath}"
        variables: {basePath: {default: ""}}
      paths:
        /orders:
          get:
            x-amazon-apigateway-integration:
              type: http_proxy
              httpMethod: GET
              uri: "https://orders.internal.example.com/orders"
              payloadFormatVersion: "1.0"
      x-amazon-apigateway-cors:
        allowOrigins: ["https://shop.example.com"]
        allowMethods: [GET, POST]
        allowHeaders: [content-type, authorization]
        exposeHeaders: [x-request-id]
        maxAge: 600
        allowCredentials: true
      """
    When I import it
    Then the import exit code is 0
    And the import report lists "CORS cors (API orders)" as "translated"
    And every imported bundle passes migrate-check
    When I deploy the import to "test"
    And I send OPTIONS /orders with headers:
      | name                          | value                    |
      | Origin                        | https://shop.example.com |
      | Access-Control-Request-Method | POST                     |
    Then the response status is 200
    And the response header "Access-Control-Allow-Origin" is "https://shop.example.com"
    And the response header "Access-Control-Allow-Methods" is "GET,POST"
    And the response header "Access-Control-Max-Age" is "600"
    And the backend received 0 requests
    When I send GET /orders with headers:
      | name   | value                    |
      | Origin | https://shop.example.com |
    Then the response status is 200
    And the response header "Access-Control-Allow-Origin" is "https://shop.example.com"
    And the response header "Access-Control-Expose-Headers" is "x-request-id"

  # AWS: docs.aws.amazon.com/apigateway/latest/developerguide/how-to-cors.html (Enable CORS adds an OPTIONS method with a mock integration)
  @assumed @jump-aws-cors
  # Assumed: AWS docs not reachable from the build environment; the console's Enable CORS adds an OPTIONS mock method whose integration response sets the Access-Control-Allow-* headers
  Scenario: A REST API's OPTIONS mock method that sets CORS headers becomes the CORS policy
    Given this AWS export:
      """
      openapi: "3.0.1"
      info: {title: orders, version: "1"}
      servers:
      - url: "https://a1b2c3d4e5.execute-api.eu-west-1.amazonaws.com/{basePath}"
        variables: {basePath: {default: "/prod"}}
      paths:
        /orders:
          get:
            x-amazon-apigateway-integration:
              type: http_proxy
              httpMethod: GET
              uri: "https://orders.internal.example.com/orders"
          options:
            responses:
              "200":
                description: "200 response"
                headers:
                  Access-Control-Allow-Origin: {schema: {type: string}}
                  Access-Control-Allow-Methods: {schema: {type: string}}
                  Access-Control-Allow-Headers: {schema: {type: string}}
            x-amazon-apigateway-integration:
              type: mock
              requestTemplates:
                application/json: '{"statusCode": 200}'
              passthroughBehavior: when_no_match
              responses:
                default:
                  statusCode: "200"
                  responseParameters:
                    method.response.header.Access-Control-Allow-Methods: "'GET,OPTIONS'"
                    method.response.header.Access-Control-Allow-Headers: "'Content-Type,X-Api-Key'"
                    method.response.header.Access-Control-Allow-Origin: "'https://shop.example.com'"
                  responseTemplates:
                    application/json: "{}"
      """
    When I import it
    Then the import exit code is 0
    And the import report lists "integration cors (OPTIONS /orders)" as "approximated"
    And the import report mentions "Access-Control-Max-Age: 1800"
    And every imported bundle passes migrate-check
    When I deploy the import to "test"
    And I send OPTIONS /prod/orders with headers:
      | name                          | value                    |
      | Origin                        | https://shop.example.com |
      | Access-Control-Request-Method | GET                      |
    Then the response status is 200
    And the response header "Access-Control-Allow-Origin" is "https://shop.example.com"
    And the response header "Access-Control-Allow-Methods" is "GET,OPTIONS"
    And the response header "Access-Control-Allow-Headers" is "Content-Type,X-Api-Key"
    And the backend received 0 requests

  # AWS: docs.aws.amazon.com/apigateway/latest/developerguide/api-gateway-gatewayResponse-definition.html
  # AWS: docs.aws.amazon.com/apigateway/latest/developerguide/supported-gateway-response-types.html
  @assumed @jump-aws-gateway-response
  # Assumed: AWS docs not reachable from the build environment; a customised gateway response replaces the body, status and headers of the errors API Gateway itself raises (a specific type over DEFAULT_4XX), while an integration's own error response passes through
  Scenario: Gateway responses become the proxy's default fault rule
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
            x-amazon-apigateway-integration:
              type: http_proxy
              httpMethod: GET
              uri: "https://orders.internal.example.com/orders/{id}"
        /admin:
          get:
            security:
            - api_key: []
            x-amazon-apigateway-integration:
              type: http_proxy
              httpMethod: GET
              uri: "https://orders.internal.example.com/admin"
      components:
        securitySchemes:
          api_key: {type: apiKey, name: x-api-key, in: header}
      x-amazon-apigateway-gateway-responses:
        DEFAULT_4XX:
          responseParameters:
            gatewayresponse.header.Access-Control-Allow-Origin: "'*'"
          responseTemplates:
            application/json: '{"error": "client error", "detail": $context.error.messageString}'
        MISSING_AUTHENTICATION_TOKEN:
          statusCode: 404
          responseTemplates:
            application/json: '{"error": "no such resource"}'
      """
    When I import it
    Then the import exit code is 0
    And the import report lists "gateway response MISSING_AUTHENTICATION_TOKEN (API orders)" as "translated"
    And the import report lists "gateway response DEFAULT_4XX (API orders)" as "approximated"
    And every imported bundle passes migrate-check
    When I deploy the import to "test"
    And I send GET /prod/nothing/here
    Then the response status is 404
    And the response body is '{"error": "no such resource"}'
    And the response header "Access-Control-Allow-Origin" is absent
    When I send GET /prod/admin
    Then the response status is 401
    And the response body contains '"error": "client error"'
    And the response header "Access-Control-Allow-Origin" is "*"
    Given the backend responds with status 404 and the body:
      """
      {"order": "not found"}
      """
    When I send GET /prod/orders/9
    Then the response status is 404
    And the response body is '{"order": "not found"}'
