# `rust-gateway import aws` reads an OpenAPI 3.0 export with the
# `x-amazon-apigateway-*` extensions: a REST API from `aws apigateway
# get-export --export-type oas30 --parameters extensions=integrations,authorizers`,
# an HTTP API from `aws apigatewayv2 export-api`. The AWS documentation
# could not be read from the build environment (docs.aws.amazon.com is not
# on its network allowlist), so every scenario is written from AWS's
# documented behaviour as known, and tagged.
@import-aws
Feature: import aws translates resources and methods into conditional flows

  # AWS: docs.aws.amazon.com/apigateway/latest/developerguide/api-gateway-export-api.html
  # AWS: docs.aws.amazon.com/apigateway/latest/developerguide/setup-http-integrations.html (HTTP proxy integration)
  @assumed @jump-aws-http_proxy
  # Assumed: AWS docs not reachable from the build environment; a REST API stage is called under /<stage> and an HTTP proxy integration calls its URI with the path parameters filled in
  Scenario: A REST API method with an HTTP proxy integration calls its URI under the stage's base path
    Given this AWS export:
      """
      openapi: "3.0.1"
      info:
        title: orders
        version: "2024-05-01T10:00:00Z"
      servers:
      - url: "https://a1b2c3d4e5.execute-api.eu-west-1.amazonaws.com/{basePath}"
        variables:
          basePath:
            default: "/prod"
      paths:
        /orders/{id}:
          get:
            parameters:
            - name: id
              in: path
              required: true
              schema:
                type: string
            responses:
              "200":
                description: "200 response"
            x-amazon-apigateway-integration:
              type: http_proxy
              httpMethod: GET
              uri: "https://orders.internal.example.com/orders/{id}"
              requestParameters:
                integration.request.path.id: method.request.path.id
              passthroughBehavior: when_no_match
              connectionType: INTERNET
              timeoutInMillis: 29000
              responses:
                default:
                  statusCode: "200"
      """
    When I import it
    Then the import exit code is 0
    And the import report lists "API orders" as "approximated"
    And the import report lists "method GET /orders/{id}" as "translated"
    And the import report lists "integration http_proxy (GET /orders/{id})" as "translated"
    And every imported bundle passes migrate-check
    When I deploy the import to "test"
    And I send GET /prod/orders/42?expand=lines
    Then the response status is 200
    And the gateway called the URL "https://orders.internal.example.com/orders/42?expand=lines"
    When I send POST /prod/orders/42
    Then the response status is 404
    And the backend received 1 request

  # AWS: docs.aws.amazon.com/apigateway/latest/developerguide/api-gateway-set-up-simple-proxy.html ({proxy+}, ANY)
  @assumed @jump-aws-http_proxy
  # Assumed: AWS docs not reachable from the build environment; a greedy {proxy+} resource takes every deeper path, and a more specific resource wins over it
  Scenario: A greedy proxy resource takes every path a more specific resource does not
    Given this AWS export:
      """
      openapi: "3.0.1"
      info: {title: shop, version: "1"}
      servers:
      - url: "https://f6g7h8i9j0.execute-api.eu-west-1.amazonaws.com/{basePath}"
        variables: {basePath: {default: "/v1"}}
      paths:
        /{proxy+}:
          x-amazon-apigateway-any-method:
            parameters:
            - {name: proxy, in: path, required: true, schema: {type: string}}
            x-amazon-apigateway-integration:
              type: http_proxy
              httpMethod: ANY
              uri: "https://legacy.internal.example.com/shop/{proxy}"
              requestParameters:
                integration.request.path.proxy: method.request.path.proxy
        /orders:
          get:
            x-amazon-apigateway-integration:
              type: http_proxy
              httpMethod: GET
              uri: "https://orders.internal.example.com/orders"
      """
    When I import it
    Then the import exit code is 0
    And the import report lists "method ANY /{proxy+}" as "translated"
    And the import report lists "method GET /orders" as "translated"
    And every imported bundle passes migrate-check
    When I deploy the import to "test"
    And I send GET /v1/orders
    Then the response status is 200
    And the gateway called the URL "https://orders.internal.example.com/orders"
    When I send DELETE /v1/carts/7/items
    Then the response status is 200
    And the gateway called the URL "https://legacy.internal.example.com/shop/carts/7/items"

  # AWS: docs.aws.amazon.com/apigateway/latest/developerguide/http-api-export.html
  # AWS: docs.aws.amazon.com/apigateway/latest/developerguide/http-api-develop-routes.html ($default stage, path variables)
  @assumed @jump-aws-http_proxy
  # Assumed: AWS docs not reachable from the build environment; an HTTP API's $default stage is served at the root, and a path variable in the integration URI is filled from the route's
  Scenario: An HTTP API export in JSON on the $default stage is served at the root
    Given this AWS export:
      """
      {
        "openapi": "3.0.1",
        "info": {"title": "catalog", "version": "2024-05-01 10:00:00UTC"},
        "servers": [{"url": "https://k1l2m3n4o5.execute-api.eu-west-1.amazonaws.com/{basePath}",
                     "variables": {"basePath": {"default": ""}}}],
        "paths": {
          "/items/{itemId}": {
            "get": {
              "responses": {"default": {"description": "Default response for GET /items/{itemId}"}},
              "x-amazon-apigateway-integration": {
                "payloadFormatVersion": "1.0",
                "type": "http_proxy",
                "httpMethod": "GET",
                "uri": "https://catalog.internal.example.com/api/items/{itemId}",
                "connectionType": "INTERNET"
              }
            }
          }
        },
        "x-amazon-apigateway-importexport-version": "1.0"
      }
      """
    When I import it
    Then the import exit code is 0
    And the import report lists "method GET /items/{itemId}" as "translated"
    And every imported bundle passes migrate-check
    When I deploy the import to "test"
    And I send GET /items/sku-9
    Then the response status is 200
    And the gateway called the URL "https://catalog.internal.example.com/api/items/sku-9"
    When I send GET /items/sku-9/reviews
    Then the response status is 404

  # AWS: docs.aws.amazon.com/apigateway/latest/developerguide/api-gateway-export-api.html
  @assumed
  # Assumed: AWS docs not reachable from the build environment; an OpenAPI document without AWS integrations has nothing to call
  Scenario: A method without an integration is not translated
    Given this AWS export:
      """
      openapi: "3.0.1"
      info: {title: bare, version: "1"}
      paths:
        /ping:
          get:
            responses: {"200": {description: ok}}
      """
    When I import it
    Then the import exit code is 1
    And the import report lists "method GET /ping" as "not translated"
    And the import report mentions "no `x-amazon-apigateway-integration`"

  # AWS: docs.aws.amazon.com/apigateway/latest/developerguide/api-gateway-export-api.html
  @assumed
  # Assumed: AWS docs not reachable from the build environment; an export is an OpenAPI 3.0 or a Swagger 2.0 document (Swagger 2.0 is read since the kit was run over real definitions: import_aws_swagger.feature)
  Scenario: A Swagger document of a version other than 2.0 is refused
    Given this AWS export:
      """
      swagger: "1.2"
      info: {title: old, version: "1"}
      paths: {}
      """
    When I import it
    Then the import fails
