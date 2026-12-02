# `rust-gateway import aws`: Lambda and AWS service integrations. Invoking
# Lambda or calling an AWS service directly needs AWS Signature Version 4
# on outbound calls, which the gateway does not have (plan item G3, a
# decision for the owner). Until then a Lambda proxy integration is
# translated when the import is given the function's URL, in a file of
# the form `{"lambdaFunctionUrls": {"<function name, ARN or logical id>":
# "<URL>"}}`; the others are reported one line per function or service.
# The AWS documentation could not be read from the build environment
# (docs.aws.amazon.com is not on its network allowlist), so the
# expectations are tagged; the integration forms are those of AWS's
# exports, SAM's translator outputs and AWS's serverless-patterns.
@import-aws
Feature: import aws translates Lambda proxy integrations to function URLs

  # AWS: docs.aws.amazon.com/lambda/latest/dg/urls-invocation.html
  # AWS: docs.aws.amazon.com/apigateway/latest/developerguide/set-up-lambda-proxy-integrations.html
  @assumed @jump-aws-aws_proxy
  # Assumed: AWS docs not reachable from the build environment; a Lambda function URL takes the HTTP request as it is, with any path, and gives the function a payload format 2.0 event, while a REST API's Lambda proxy integration gives it a 1.0 event
  Scenario: A REST Lambda proxy integration goes to the function URL, with the event difference stated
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
              type: aws_proxy
              httpMethod: POST
              uri: "arn:aws:apigateway:eu-west-1:lambda:path/2015-03-31/functions/arn:aws:lambda:eu-west-1:123456789012:function:get-order/invocations"
              passthroughBehavior: when_no_match
              contentHandling: CONVERT_TO_TEXT
      """
    And the AWS file "function-urls.json":
      """
      {"lambdaFunctionUrls": {"get-order": "https://k3l4m5n6o7.lambda-url.eu-west-1.on.aws/"}}
      """
    When I import it
    Then the import exit code is 0
    And the import report lists "integration aws_proxy (GET /orders/{id})" as "approximated"
    And the import report mentions "payload format 2.0 event"
    And the import report mentions "`httpMethod`, `path`, `resource`"
    And every imported bundle passes migrate-check
    When I deploy the import to "test"
    And I send GET /prod/orders/42?expand=items
    Then the response status is 200
    And the gateway called the URL "https://k3l4m5n6o7.lambda-url.eu-west-1.on.aws/orders/42?expand=items"

  # AWS: docs.aws.amazon.com/apigateway/latest/developerguide/http-api-develop-integrations-lambda.html
  # AWS: docs.aws.amazon.com/lambda/latest/dg/urls-invocation.html
  @assumed @jump-aws-aws_proxy
  # Assumed: AWS docs not reachable from the build environment; an HTTP API integration with payload format 2.0 gives the function the same event shape a function URL does, but routeKey, pathParameters, stageVariables and the authorizer's claims are API Gateway's own (form taken from AWS SAM's translator output, where the URI is a Fn::Sub of the function's Arn)
  Scenario: An HTTP API Lambda integration in a template is matched to its URL by logical id
    Given this AWS export:
      """
      Resources:
        Catalog:
          Type: AWS::Serverless::HttpApi
          Properties:
            DefinitionBody:
              openapi: 3.0.1
              info: {title: catalog, version: '1'}
              paths:
                /items:
                  get:
                    x-amazon-apigateway-integration:
                      type: aws_proxy
                      httpMethod: POST
                      payloadFormatVersion: '2.0'
                      uri: !Sub arn:${AWS::Partition}:apigateway:${AWS::Region}:lambda:path/2015-03-31/functions/${ItemsFunction.Arn}/invocations
      """
    And the AWS file "function-urls.yaml":
      """
      lambdaFunctionUrls:
        ItemsFunction: https://p8q9r0s1t2.lambda-url.eu-west-1.on.aws
      """
    When I import it
    Then the import exit code is 0
    And the import report lists "integration aws_proxy (GET /items)" as "approximated"
    And the import report mentions "`routeKey` is `$default`"
    And every imported bundle passes migrate-check
    When I deploy the import to "test"
    And I send GET /items
    Then the response status is 200
    And the gateway called the URL "https://p8q9r0s1t2.lambda-url.eu-west-1.on.aws/items"

  # AWS: docs.aws.amazon.com/apigateway/latest/developerguide/set-up-lambda-proxy-integrations.html
  # AWS: docs.aws.amazon.com/apigateway/latest/developerguide/integrating-api-with-aws-services-lambda.html
  @assumed
  # Assumed: AWS docs not reachable from the build environment; Lambda and AWS service integrations are signed with Signature Version 4, and a Lambda custom (non-proxy) integration maps the request with VTL templates
  Scenario: Without a function URL, Lambda functions and AWS services are reported once each with their methods
    Given this AWS export:
      """
      openapi: "3.0.1"
      info: {title: shop, version: "1"}
      paths:
        /orders:
          post:
            x-amazon-apigateway-integration:
              type: aws_proxy
              httpMethod: POST
              uri: "arn:aws:apigateway:eu-west-1:lambda:path/2015-03-31/functions/arn:aws:lambda:eu-west-1:123456789012:function:orders/invocations"
          get:
            x-amazon-apigateway-integration:
              type: aws_proxy
              httpMethod: POST
              uri: "arn:aws:apigateway:eu-west-1:lambda:path/2015-03-31/functions/arn:aws:lambda:eu-west-1:123456789012:function:orders/invocations"
        /reports:
          post:
            x-amazon-apigateway-integration:
              type: aws
              httpMethod: POST
              uri: "arn:aws:apigateway:eu-west-1:lambda:path/2015-03-31/functions/arn:aws:lambda:eu-west-1:123456789012:function:reports/invocations"
              requestTemplates: {application/json: '{"body": $input.json(''$'')}'}
        /jobs:
          post:
            x-amazon-apigateway-integration:
              type: aws
              httpMethod: POST
              uri: "arn:aws:apigateway:eu-west-1:sqs:path/123456789012/jobs"
        /ping:
          get:
            x-amazon-apigateway-integration: {type: http_proxy, httpMethod: GET, uri: "https://status.internal.example.com/ping"}
      """
    And the AWS file "function-urls.json":
      """
      {"lambdaFunctionUrls": {"reports": "https://u3v4w5x6y7.lambda-url.eu-west-1.on.aws/"}}
      """
    When I import it
    Then the import exit code is 1
    And the import report lists "Lambda function orders" as "not translated"
    And the import report mentions "invoked by `POST /orders`, `GET /orders`"
    And the import report lists "Lambda function reports" as "not translated"
    And the import report mentions "a Lambda custom integration"
    And the import report lists "AWS service sqs (path)" as "not translated"
    And the import report mentions "4 of 5 methods need AWS Signature Version 4 or a Lambda function URL"
    And the import report lists "method GET /ping" as "translated"
    And every imported bundle passes migrate-check
