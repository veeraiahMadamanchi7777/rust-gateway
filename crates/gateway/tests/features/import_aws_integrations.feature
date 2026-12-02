# `rust-gateway import aws`: what a method's integration becomes. The AWS
# documentation could not be read from the build environment
# (docs.aws.amazon.com is not on its network allowlist), so every scenario
# is written from AWS's documented behaviour as known, and tagged.
@import-aws
Feature: import aws translates HTTP and mock integrations

  # AWS: docs.aws.amazon.com/apigateway/latest/developerguide/how-to-mock-integration.html
  @assumed @jump-aws-mock
  # Assumed: AWS docs not reachable from the build environment; a mock integration answers with the integration response its request template's statusCode selects, without calling a backend
  Scenario: A mock integration answers from its response template without a backend
    Given this AWS export:
      """
      openapi: "3.0.1"
      info: {title: status, version: "1"}
      servers:
      - url: "https://p1q2r3s4t5.execute-api.eu-west-1.amazonaws.com/{basePath}"
        variables: {basePath: {default: "/prod"}}
      paths:
        /health:
          get:
            responses:
              "200": {description: "200 response"}
            x-amazon-apigateway-integration:
              type: mock
              requestTemplates:
                application/json: '{"statusCode": 200}'
              passthroughBehavior: when_no_match
              responses:
                default:
                  statusCode: "200"
                  responseParameters:
                    method.response.header.Cache-Control: "'no-store'"
                  responseTemplates:
                    application/json: '{"status": "ok"}'
      """
    When I import it
    Then the import exit code is 0
    And the import report lists "integration mock (GET /health)" as "translated"
    And every imported bundle passes migrate-check
    When I deploy the import to "test"
    And I send GET /prod/health
    Then the response status is 200
    And the response body is '{"status": "ok"}'
    And the response header "Cache-Control" is "no-store"
    And the backend received 0 requests

  # AWS: docs.aws.amazon.com/apigateway/latest/developerguide/how-to-mock-integration.html
  @assumed @jump-aws-mock
  # Assumed: AWS docs not reachable from the build environment; a statusCode other than 200 selects the integration response of that status
  Scenario: A mock integration's request template selects the integration response
    Given this AWS export:
      """
      openapi: "3.0.1"
      info: {title: retired, version: "1"}
      servers:
      - url: "https://p1q2r3s4t5.execute-api.eu-west-1.amazonaws.com/{basePath}"
        variables: {basePath: {default: "/prod"}}
      paths:
        /v1/orders:
          x-amazon-apigateway-any-method:
            x-amazon-apigateway-integration:
              type: mock
              requestTemplates:
                application/json: '{"statusCode": 410}'
              responses:
                default:
                  statusCode: "200"
                "410":
                  statusCode: "410"
                  responseTemplates:
                    application/json: '{"message": "v1 is retired; use /v2/orders"}'
      """
    When I import it
    Then the import exit code is 0
    And every imported bundle passes migrate-check
    When I deploy the import to "test"
    And I send POST /prod/v1/orders
    Then the response status is 410
    And the response body contains "v1 is retired"

  # AWS: docs.aws.amazon.com/apigateway/latest/developerguide/request-response-data-mappings.html
  # AWS: docs.aws.amazon.com/apigateway/latest/developerguide/integration-passthrough-behaviors.html
  @assumed @jump-aws-http
  # Assumed: AWS docs not reachable from the build environment; an HTTP integration sends the mapped headers and query parameters, a static value in single quotes, and passes the body through when there is no mapping template
  Scenario: An HTTP integration maps headers and query parameters and passes the body through
    Given this AWS export:
      """
      openapi: "3.0.1"
      info: {title: payments, version: "1"}
      servers:
      - url: "https://u1v2w3x4y5.execute-api.eu-west-1.amazonaws.com/{basePath}"
        variables: {basePath: {default: "/prod"}}
      paths:
        /payments:
          post:
            x-amazon-apigateway-integration:
              type: http
              httpMethod: POST
              uri: "https://payments.internal.example.com/payments"
              requestParameters:
                integration.request.header.X-Customer: method.request.header.X-Customer-Id
                integration.request.header.X-Source: "'aws-gateway'"
                integration.request.querystring.currency: method.request.querystring.cur
              passthroughBehavior: when_no_templates
              responses:
                default:
                  statusCode: "200"
      """
    When I import it
    Then the import exit code is 0
    And the import report lists "integration http (POST /payments)" as "approximated"
    And the import report mentions "the backend's status"
    And every imported bundle passes migrate-check
    When I deploy the import to "test"
    And I send POST /prod/payments?cur=EUR with headers:
      | name          | value |
      | X-Customer-Id | c-17  |
    Then the response status is 200
    And the backend received a request with header "X-Customer" equal to "c-17"
    And the backend received a request with header "X-Source" equal to "aws-gateway"
    And the backend received a request with query parameter "currency" equal to "EUR"

  # AWS: docs.aws.amazon.com/apigateway/latest/developerguide/models-mappings.html
  @assumed @jump-aws-http
  # Assumed: AWS docs not reachable from the build environment; a VTL mapping template is code that this kit copies into the report instead of translating
  Scenario: An HTTP integration with a mapping template is not translated and the template is in the report
    Given this AWS export:
      """
      openapi: "3.0.1"
      info: {title: legacy, version: "1"}
      paths:
        /quotes:
          post:
            x-amazon-apigateway-integration:
              type: http
              httpMethod: POST
              uri: "https://quotes.internal.example.com/quotes"
              requestTemplates:
                application/json: '{"symbol": "$input.path(''$.ticker'')"}'
              responses:
                default: {statusCode: "200"}
      """
    When I import it
    Then the import exit code is 1
    And the import report lists "integration http (POST /quotes)" as "not translated"
    And the import report mentions "$input.path('$.ticker')"

  # AWS: docs.aws.amazon.com/apigateway/latest/developerguide/set-up-lambda-proxy-integrations.html
  # AWS: docs.aws.amazon.com/apigateway/latest/developerguide/integrating-api-with-aws-services-lambda.html
  @assumed
  # Assumed: AWS docs not reachable from the build environment; Lambda and AWS service integrations are signed with Signature Version 4, and an AWS service integration of type aws maps its request with VTL templates
  Scenario: A Lambda proxy integration is invoked signed and an AWS service integration is reported
    Given this AWS export:
      """
      openapi: "3.0.1"
      info: {title: serverless, version: "1"}
      paths:
        /orders:
          post:
            x-amazon-apigateway-integration:
              type: aws_proxy
              httpMethod: POST
              uri: "arn:aws:apigateway:eu-west-1:lambda:path/2015-03-31/functions/arn:aws:lambda:eu-west-1:123456789012:function:create-order/invocations"
        /jobs:
          post:
            x-amazon-apigateway-integration:
              type: aws
              httpMethod: POST
              uri: "arn:aws:apigateway:eu-west-1:sqs:path/123456789012/jobs"
        /ping:
          get:
            x-amazon-apigateway-integration:
              type: http_proxy
              httpMethod: GET
              uri: "https://status.internal.example.com/ping"
      """
    When I import it
    Then the import exit code is 1
    And the import report lists "Lambda function create-order" as "translated"
    And the import report mentions "invoked by `POST /orders` through Lambda's Invoke API in `eu-west-1`, signed with AWS Signature Version 4"
    And the import report lists "AWS service sqs (path)" as "not translated"
    And the import report mentions "called by `POST /jobs`: an AWS service integration of type `aws` is not translated"
    And the import report lists "method GET /ping" as "translated"
    And every imported bundle passes migrate-check

  # AWS: docs.aws.amazon.com/apigateway/latest/developerguide/api-gateway-swagger-extensions-integration-requestParameters.html
  @assumed @jump-aws-http_proxy
  # Assumed: AWS docs not reachable from the build environment; a path parameter mapped to another name fills the integration URI's own placeholder
  Scenario: An integration URI with its own path is called with the method's path parameters
    Given this AWS export:
      """
      openapi: "3.0.1"
      info: {title: items, version: "1"}
      servers:
      - url: "https://z1y2x3w4v5.execute-api.eu-west-1.amazonaws.com/{basePath}"
        variables: {basePath: {default: "/prod"}}
      paths:
        /orders/{id}/items:
          get:
            parameters:
            - {name: id, in: path, required: true, schema: {type: string}}
            x-amazon-apigateway-integration:
              type: http_proxy
              httpMethod: GET
              uri: "https://items.internal.example.com/v2/order-items?order={orderId}"
              requestParameters:
                integration.request.path.orderId: method.request.path.id
                integration.request.header.X-Tenant: "'acme'"
      """
    When I import it
    Then the import exit code is 0
    And the import report lists "method GET /orders/{id}/items" as "approximated"
    And the import report mentions "query string"
    And the import report lists "integration http_proxy (GET /orders/{id}/items)" as "translated"
    And every imported bundle passes migrate-check
    When I deploy the import to "test"
    And I send GET /prod/orders/42/items
    Then the response status is 200
    And the gateway called the URL "https://items.internal.example.com/v2/order-items?order=42"
    And the backend received a request with header "X-Tenant" equal to "acme"
