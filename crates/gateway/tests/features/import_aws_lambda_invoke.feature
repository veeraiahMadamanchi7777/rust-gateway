# `rust-gateway import aws`: a Lambda proxy integration without a function
# URL becomes a signed call to Lambda's Invoke API
# (`POST /2015-03-31/functions/<function>/invocations`), with the gateway's
# own `<Authentication><AwsSigV4>`. A JavaScript step builds the Lambda
# proxy event from the request, another turns the function's result into
# the response, and the keys come from the encrypted key value map
# `aws-credentials`, which the import writes with empty entries.
#
# The mock backend stands in for Lambda: what it receives is the event, and
# what it answers is the function's result. Nothing here has been run
# against AWS. The event and result shapes are written from knowledge of
# AWS (docs.aws.amazon.com is not on the build environment's network
# allowlist); the payload 1.0 event agrees in form with the sample event of
# AWS's serverless-patterns (`api-gateway-cors-whitelist/go/cdk/src/
# cors-function/test-events/api-origin.json`); no 2.0 sample was found.
@import-aws
Feature: import aws translates Lambda proxy integrations to signed Lambda invocations

  Background:
    Given the clock is set to "2015-08-30 12:36:00"

  Rule: Payload format 1.0 (REST APIs)

    # AWS: docs.aws.amazon.com/apigateway/latest/developerguide/set-up-lambda-proxy-integrations.html
    # AWS: docs.aws.amazon.com/lambda/latest/api/API_Invoke.html
    @assumed @jump-aws-aws_proxy
    # Assumed: AWS docs not reachable from the build environment; a REST Lambda proxy integration invokes the function with a payload 1.0 event (resource, path, httpMethod, headers and multiValueHeaders, query parameters in both forms, pathParameters, stageVariables, requestContext, body, isBase64Encoded) and turns its statusCode, headers, multiValueHeaders and body into the response
    Scenario: The function is invoked, signed, with a 1.0 event, and its result is the response
      Given this AWS export:
        """
        openapi: "3.0.1"
        info: {title: orders, version: "1"}
        servers:
        - url: "https://a1b2c3d4e5.execute-api.us-east-1.amazonaws.com/{basePath}"
          variables: {basePath: {default: "/prod"}}
        paths:
          /orders/{id}:
            get:
              x-amazon-apigateway-integration:
                type: aws_proxy
                httpMethod: POST
                uri: "arn:aws:apigateway:us-east-1:lambda:path/2015-03-31/functions/arn:aws:lambda:us-east-1:123456789012:function:get-order/invocations"
                passthroughBehavior: when_no_match
                contentHandling: CONVERT_TO_TEXT
        """
      When I import it
      Then the import exit code is 0
      And the import report lists "integration aws_proxy (GET /orders/{id})" as "approximated"
      And the import report lists "Lambda function get-order" as "translated"
      And the import report mentions "`lambda:InvokeFunction` on `arn:aws:lambda:us-east-1:123456789012:function:get-order`"
      And the import report mentions "key value map `aws-credentials`"
      And the imported file "config/env/test/kvms.json" contains '"name": "secret_access_key"'
      And the imported file "config/env/test/kvms.json" contains '"value": ""'
      And the imported file "orders/apiproxy/targets/to-get-orders-id.xml" contains "<AwsSigV4>"
      And every imported bundle passes migrate-check
      When I deploy the import to "test"
      And I call the management API PUT /environments/test/keyvaluemaps/aws-credentials/entries/access_key_id with body:
        """
        {"name": "access_key_id", "value": "AKIDEXAMPLE"}
        """
      And I call the management API PUT /environments/test/keyvaluemaps/aws-credentials/entries/secret_access_key with body:
        """
        {"name": "secret_access_key", "value": "wJalrXUtnFEMI/K7MDENG+bPxRfiCYEXAMPLEKEY"}
        """
      Given the backend responds with the body:
        """
        {"statusCode": 201, "headers": {"X-Order": "42"}, "multiValueHeaders": {"X-Tag": ["a", "b"]}, "body": "{\"id\":\"42\"}", "isBase64Encoded": false}
        """
      When I send GET /prod/orders/42?expand=items&expand=lines with headers:
        | X-Trace | t-1 |
      Then the response status is 201
      And the response header "X-Order" is "42"
      And the response header "X-Tag" is "a, b"
      And the response body is '{"id":"42"}'
      And the gateway called the URL "https://lambda.us-east-1.amazonaws.com/2015-03-31/functions/arn%3Aaws%3Alambda%3Aus-east-1%3A123456789012%3Afunction%3Aget-order/invocations"
      And the backend received a POST request
      And the backend received a request with header "Content-Type" equal to "application/json"
      And the backend received a request without the header "X-Trace"
      And the backend received a request with a header "Authorization" matching:
        """
        ^AWS4-HMAC-SHA256 Credential=AKIDEXAMPLE/20150830/us-east-1/lambda/aws4_request, SignedHeaders=content-type;host;x-amz-content-sha256;x-amz-date, Signature=[0-9a-f]{64}$
        """
      And the backend received a JSON body with "resource" equal to "/orders/{id}"
      And the backend received a JSON body with "path" equal to "/orders/42"
      And the backend received a JSON body with "httpMethod" equal to "GET"
      And the backend received a JSON body with "headers.x-trace" equal to "t-1"
      And the backend received a JSON body with "multiValueHeaders.x-trace" equal to '["t-1"]'
      And the backend received a JSON body with "queryStringParameters.expand" equal to "lines"
      And the backend received a JSON body with "multiValueQueryStringParameters.expand" equal to '["items","lines"]'
      And the backend received a JSON body with "pathParameters.id" equal to "42"
      And the backend received a JSON body with "stageVariables" equal to "null"
      And the backend received a JSON body with "requestContext.resourcePath" equal to "/orders/{id}"
      And the backend received a JSON body with "requestContext.path" equal to "/prod/orders/42"
      And the backend received a JSON body with "requestContext.httpMethod" equal to "GET"
      And the backend received a JSON body with "requestContext.stage" equal to "prod"
      And the backend received a JSON body with "requestContext.apiId" equal to "a1b2c3d4e5"
      And the backend received a JSON body with "requestContext.requestTimeEpoch" equal to "1440938160000"
      And the backend received a JSON body with "requestContext.requestTime" equal to "30/Aug/2015:12:36:00 +0000"
      And the backend received a JSON body with "requestContext.identity.sourceIp" equal to "127.0.0.1"
      And the backend received a JSON body with "body" equal to "null"
      And the backend received a JSON body with "isBase64Encoded" equal to "false"

    # AWS: docs.aws.amazon.com/apigateway/latest/developerguide/set-up-lambda-proxy-integrations.html
    @assumed @jump-aws-aws_proxy
    # Assumed: AWS docs not reachable from the build environment; for a REST API, a result without a numeric statusCode, or a function error (the Invoke API's X-Amz-Function-Error header), is answered 502 with {"message": "Internal server error"}, and the Invoke API's own errors likewise
    Scenario: A malformed result, a function error and an Invoke API error are answered 502
      Given this AWS export:
        """
        openapi: "3.0.1"
        info: {title: orders, version: "1"}
        paths:
          /orders:
            post:
              x-amazon-apigateway-integration:
                type: aws_proxy
                httpMethod: POST
                uri: "arn:aws:apigateway:us-east-1:lambda:path/2015-03-31/functions/arn:aws:lambda:us-east-1:123456789012:function:create-order/invocations"
        """
      When I import it
      And I deploy the import to "test"
      And I call the management API PUT /environments/test/keyvaluemaps/aws-credentials/entries/access_key_id with body:
        """
        {"name": "access_key_id", "value": "AKIDEXAMPLE"}
        """
      And I call the management API PUT /environments/test/keyvaluemaps/aws-credentials/entries/secret_access_key with body:
        """
        {"name": "secret_access_key", "value": "wJalrXUtnFEMI/K7MDENG+bPxRfiCYEXAMPLEKEY"}
        """
      Given the backend responds with the body:
        """
        {"id": "42"}
        """
      When I send POST /orders with body:
        """
        {"item": "book"}
        """
      Then the response status is 502
      And the response body is '{"message": "Internal server error"}'
      And the backend received a JSON body with "body" equal to '{"item": "book"}'
      Given the backend responds with the header "X-Amz-Function-Error" set to "Unhandled"
      And the backend responds with the body:
        """
        {"errorMessage": "boom", "errorType": "Error"}
        """
      When I send POST /orders
      Then the response status is 502
      And the response body is '{"message": "Internal server error"}'
      Given the backend responds with status 403 and the body:
        """
        {"Message": "The request signature we calculated does not match the signature you provided."}
        """
      When I send POST /orders
      Then the response status is 502
      And the response body is '{"message": "Internal server error"}'

    # AWS: docs.aws.amazon.com/apigateway/latest/developerguide/set-up-lambda-proxy-integrations.html
    @assumed @jump-aws-aws_proxy
    # Assumed: AWS docs not reachable from the build environment; the import cannot know the keys, so the call fails until they are put in the key value map
    Scenario: Until the keys are put in the key value map the call fails before Lambda is called
      Given this AWS export:
        """
        openapi: "3.0.1"
        info: {title: orders, version: "1"}
        paths:
          /orders:
            get:
              x-amazon-apigateway-integration:
                type: aws_proxy
                httpMethod: POST
                uri: "arn:aws:apigateway:us-east-1:lambda:path/2015-03-31/functions/arn:aws:lambda:us-east-1:123456789012:function:list-orders/invocations"
        """
      When I import it
      And I deploy the import to "test"
      And I send GET /orders
      Then the response status is 500
      And the fault code is "messaging.adaptors.http.flow.AwsSigV4CredentialsMissing"
      And the backend received 0 requests

  Rule: Payload format 2.0 (HTTP APIs)

    # AWS: docs.aws.amazon.com/apigateway/latest/developerguide/http-api-develop-integrations-lambda.html
    @assumed @jump-aws-aws_proxy
    # Assumed: AWS docs not reachable from the build environment; an HTTP API integration with payload format 2.0 sends version, routeKey, rawPath, rawQueryString, cookies, headers and query parameters joined with commas, pathParameters, requestContext (with http.method, http.path, stage, routeKey) and body, and a result with statusCode, headers, cookies and body becomes the response
    Scenario: The function is invoked with a 2.0 event, and its cookies become Set-Cookie headers
      Given this AWS export:
        """
        openapi: "3.0.1"
        info: {title: catalog, version: "1"}
        paths:
          /items/{id}:
            get:
              x-amazon-apigateway-integration:
                payloadFormatVersion: "2.0"
                type: aws_proxy
                httpMethod: POST
                uri: "arn:aws:lambda:eu-west-1:123456789012:function:get-item"
                connectionType: INTERNET
        """
      And the import's Lambda endpoint is "${backend}"
      When I import it
      Then the import exit code is 0
      And the import report lists "Lambda function get-item" as "translated"
      And every imported bundle passes migrate-check
      When I deploy the import to "test"
      And I call the management API PUT /environments/test/keyvaluemaps/aws-credentials/entries/access_key_id with body:
        """
        {"name": "access_key_id", "value": "AKIDEXAMPLE"}
        """
      And I call the management API PUT /environments/test/keyvaluemaps/aws-credentials/entries/secret_access_key with body:
        """
        {"name": "secret_access_key", "value": "wJalrXUtnFEMI/K7MDENG+bPxRfiCYEXAMPLEKEY"}
        """
      And I call the management API PUT /environments/test/keyvaluemaps/aws-credentials/entries/session_token with body:
        """
        {"name": "session_token", "value": "6e86291e8372ff2a2260956d9b8aae1d763fbf315fa00fa31553b73ebf194267"}
        """
      Given the backend responds with the body:
        """
        {"statusCode": 200, "headers": {"Content-Type": "text/plain"}, "cookies": ["a=1; Path=/"], "body": "item 7"}
        """
      When I send GET /items/7?tag=x&tag=y with headers:
        | X-Trace | t-2       |
        | Cookie  | s=1; t=2  |
      Then the response status is 200
      And the response body is "item 7"
      And the response header "Content-Type" is "text/plain"
      And the response header "Set-Cookie" is "a=1; Path=/"
      And the gateway called the URL "${backend}/2015-03-31/functions/arn%3Aaws%3Alambda%3Aeu-west-1%3A123456789012%3Afunction%3Aget-item/invocations"
      And the backend received a request with header "X-Amz-Security-Token" equal to "6e86291e8372ff2a2260956d9b8aae1d763fbf315fa00fa31553b73ebf194267"
      And the backend received a request with a header "Authorization" matching:
        """
        ^AWS4-HMAC-SHA256 Credential=AKIDEXAMPLE/20150830/eu-west-1/lambda/aws4_request, SignedHeaders=content-type;host;x-amz-content-sha256;x-amz-date;x-amz-security-token, Signature=[0-9a-f]{64}$
        """
      And the backend received a JSON body with "version" equal to "2.0"
      And the backend received a JSON body with "routeKey" equal to "GET /items/{id}"
      And the backend received a JSON body with "rawPath" equal to "/items/7"
      And the backend received a JSON body with "rawQueryString" equal to "tag=x&tag=y"
      And the backend received a JSON body with "cookies" equal to '["s=1","t=2"]'
      And the backend received a JSON body with "headers.x-trace" equal to "t-2"
      And the backend received a JSON body with "headers.cookie" equal to "null"
      And the backend received a JSON body with "queryStringParameters.tag" equal to "x,y"
      And the backend received a JSON body with "pathParameters.id" equal to "7"
      And the backend received a JSON body with "requestContext.http.method" equal to "GET"
      And the backend received a JSON body with "requestContext.http.path" equal to "/items/7"
      And the backend received a JSON body with "requestContext.routeKey" equal to "GET /items/{id}"
      And the backend received a JSON body with "requestContext.stage" equal to "$default"
      And the backend received a JSON body with "requestContext.timeEpoch" equal to "1440938160000"
      And the backend received a JSON body with "isBase64Encoded" equal to "false"

    # AWS: docs.aws.amazon.com/apigateway/latest/developerguide/http-api-develop-integrations-lambda.html
    @assumed @jump-aws-aws_proxy
    # Assumed: AWS docs not reachable from the build environment; with payload format 2.0, a result that is valid JSON without a statusCode is the body of a 200 application/json response
    Scenario: A 2.0 result without a statusCode is a 200 JSON body
      Given this AWS export:
        """
        openapi: "3.0.1"
        info: {title: catalog, version: "1"}
        paths:
          /items:
            get:
              x-amazon-apigateway-integration:
                payloadFormatVersion: "2.0"
                type: aws_proxy
                httpMethod: POST
                uri: "arn:aws:lambda:eu-west-1:123456789012:function:list-items"
        """
      When I import it
      And I deploy the import to "test"
      And I call the management API PUT /environments/test/keyvaluemaps/aws-credentials/entries/access_key_id with body:
        """
        {"name": "access_key_id", "value": "AKIDEXAMPLE"}
        """
      And I call the management API PUT /environments/test/keyvaluemaps/aws-credentials/entries/secret_access_key with body:
        """
        {"name": "secret_access_key", "value": "wJalrXUtnFEMI/K7MDENG+bPxRfiCYEXAMPLEKEY"}
        """
      Given the backend responds with the body:
        """
        {"items": [1, 2]}
        """
      When I send GET /items
      Then the response status is 200
      And the response header "Content-Type" is "application/json"
      And the response body is '{"items": [1, 2]}'
      Given the backend responds with the body:
        """
        "just text"
        """
      When I send GET /items
      Then the response status is 200
      And the response body is '"just text"'

  Rule: What is still not translated

    # AWS: docs.aws.amazon.com/apigateway/latest/developerguide/integration-request-basic-setup.html
    @assumed
    # Assumed: AWS docs not reachable from the build environment; an integration's credentials role is assumed by API Gateway with STS before it invokes the function
    Scenario: A Lambda proxy integration with an invocation role is reported, as AssumeRole is not built
      Given this AWS export:
        """
        openapi: "3.0.1"
        info: {title: orders, version: "1"}
        paths:
          /orders:
            get:
              x-amazon-apigateway-integration:
                type: aws_proxy
                httpMethod: POST
                credentials: "arn:aws:iam::123456789012:role/apigw-invoke"
                uri: "arn:aws:apigateway:us-east-1:lambda:path/2015-03-31/functions/arn:aws:lambda:us-east-1:123456789012:function:list-orders/invocations"
        """
      When I import it
      Then the import exit code is 1
      And the import report lists "Lambda function list-orders" as "not translated"
      And the import report mentions "assumes the role `arn:aws:iam::123456789012:role/apigw-invoke`"
      And the import report mentions "AssumeRole"

    # AWS: docs.aws.amazon.com/serverless-application-model/latest/developerguide/sam-resource-function.html
    @assumed
    # Assumed: AWS docs not reachable from the build environment; a template's function ARN and region exist only once the stack is deployed
    Scenario: A function named by a template's intrinsic functions is reported, with what to give instead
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
      When I import it
      Then the import exit code is 1
      And the import report lists "Lambda function ItemsFunction" as "not translated"
      And the import report mentions "known only once the stack is deployed"
