# `rust-gateway import aws` reads the API definitions teams keep inside
# CloudFormation and SAM templates: `AWS::Serverless::Api` and
# `AWS::Serverless::HttpApi` with `DefinitionBody`, `AWS::ApiGateway::RestApi`
# and `AWS::ApiGatewayV2::Api` with `Body`. Each becomes an API named after
# its resource. The forms (short-form tags such as `!Sub`, long forms such as
# `Fn::Sub`, `Fn::If` around a path, `Fn::Transform` with `AWS::Include`) are
# taken from AWS SAM's translator inputs and outputs and from AWS's
# serverless-patterns collection; that is evidence of the form, not of AWS's
# runtime behaviour. The AWS documentation could not be read from the build
# environment (docs.aws.amazon.com is not on its network allowlist), so the
# expectations are tagged.
@import-aws
Feature: import aws reads CloudFormation and SAM templates

  # AWS: docs.aws.amazon.com/serverless-application-model/latest/developerguide/sam-resource-api.html
  @assumed
  # Assumed: AWS docs not reachable from the build environment; a SAM Api's DefinitionBody is the API's OpenAPI definition and its StageName the stage it is served under (form taken from AWS SAM's translator input)
  Scenario: A SAM template's API definition is imported under its resource name and stage
    Given this AWS export:
      """
      AWSTemplateFormatVersion: '2010-09-09'
      Transform: AWS::Serverless-2016-10-31
      Parameters:
        Env: {Type: String, Default: prod}
      Resources:
        OrdersApi:
          Type: AWS::Serverless::Api
          Properties:
            StageName: prod
            Tags:
              Owner: !Ref Env
            DefinitionBody:
              openapi: 3.0.1
              info:
                title: !Sub "${AWS::StackName}-orders"
                version: '1'
              paths:
                /orders/{id}:
                  get:
                    x-amazon-apigateway-integration:
                      type: http_proxy
                      httpMethod: GET
                      uri: https://orders.internal.example.com/orders/{id}
                      requestParameters:
                        integration.request.path.id: method.request.path.id
        OrdersFunction:
          Type: AWS::Serverless::Function
          Properties:
            Handler: index.handler
            Role: !GetAtt OrdersRole.Arn
      """
    When I import it
    Then the import exit code is 0
    And the import report lists "API OrdersApi" as "approximated"
    And the import report lists "method GET /orders/{id}" as "translated"
    And the imported file "OrdersApi/apiproxy/OrdersApi.xml" contains "OrdersApi"
    And every imported bundle passes migrate-check
    When I deploy the import to "test"
    And I send GET /prod/orders/7
    Then the response status is 200
    And the gateway called the URL "https://orders.internal.example.com/orders/7"

  # AWS: docs.aws.amazon.com/AWSCloudFormation/latest/UserGuide/aws-resource-apigateway-restapi.html
  # AWS: docs.aws.amazon.com/AWSCloudFormation/latest/UserGuide/intrinsic-function-reference-sub.html
  @assumed
  # Assumed: AWS docs not reachable from the build environment; a RestApi's Body is its definition, and Fn::Sub fills template parameters and pseudo parameters only when the stack is deployed (form taken from AWS SAM's translator output)
  Scenario: Values built by intrinsic functions are reported where the translation needs them
    Given this AWS export:
      """
      {
        "Parameters": {"BackendHost": {"Type": "String"}},
        "Resources": {
          "Shop": {
            "Type": "AWS::ApiGateway::RestApi",
            "Properties": {
              "Body": {
                "openapi": "3.0.1",
                "info": {"title": {"Ref": "AWS::StackName"}, "version": "1"},
                "paths": {
                  "/carts": {
                    "get": {
                      "x-amazon-apigateway-integration": {
                        "type": "http_proxy",
                        "httpMethod": "GET",
                        "uri": {"Fn::Sub": "https://${BackendHost}/carts"}
                      }
                    }
                  },
                  "/orders": {
                    "post": {
                      "x-amazon-apigateway-integration": {
                        "type": "aws_proxy",
                        "httpMethod": "POST",
                        "uri": {"Fn::Sub": "arn:${AWS::Partition}:apigateway:${AWS::Region}:lambda:path/2015-03-31/functions/${OrdersFunction.Arn}/invocations"}
                      }
                    }
                  },
                  "/beta": {
                    "Fn::If": ["IsBeta", {"get": {}}, {"Ref": "AWS::NoValue"}]
                  },
                  "/bare": {"get": {"responses": {}}}
                }
              }
            }
          },
          "ShopStage": {
            "Type": "AWS::ApiGateway::Stage",
            "Properties": {"RestApiId": {"Ref": "Shop"}, "StageName": "live"}
          }
        }
      }
      """
    When I import it
    Then the import exit code is 1
    And the import report lists "method GET /carts" as "not translated"
    And the import report mentions "its URI is built by `Fn::Sub` from the template parameter `BackendHost`; give the resolved value"
    And the import report mentions "Lambda function `OrdersFunction`"
    And the import report lists "path /beta" as "not translated"
    And the import report mentions "chosen by `Fn::If` when the stack is deployed"
    And the import report lists "method GET /bare" as "not translated"
    And the import report mentions "SAM adds one from a function's events when the stack is deployed"

  # AWS: docs.aws.amazon.com/serverless-application-model/latest/developerguide/sam-resource-httpapi.html
  # AWS: docs.aws.amazon.com/AWSCloudFormation/latest/UserGuide/create-reusable-transform-function-snippets-and-add-to-your-template-with-aws-include-transform.html
  @assumed
  # Assumed: AWS docs not reachable from the build environment; SAM builds an API from its functions' events when there is no DefinitionBody, and AWS::Include reads the definition from another file (forms taken from AWS SAM's translator inputs and AWS's serverless-patterns)
  Scenario: A template API whose definition is elsewhere is reported, and the others are imported
    Given this AWS export:
      """
      Transform: AWS::Serverless-2016-10-31
      Resources:
        Implicit:
          Type: AWS::Serverless::HttpApi
          Properties:
            CorsConfiguration: {AllowOrigins: ['*']}
        Included:
          Type: AWS::Serverless::Api
          Properties:
            StageName: dev
            DefinitionBody:
              'Fn::Transform':
                Name: AWS::Include
                Parameters: {Location: api.yaml}
        Stored:
          Type: AWS::Serverless::Api
          Properties:
            StageName: dev
            DefinitionUri: s3://specs/catalog.yaml
        Status:
          Type: AWS::Serverless::HttpApi
          Properties:
            DefinitionBody:
              openapi: 3.0.1
              info: {title: status, version: '1'}
              paths:
                /health:
                  get:
                    x-amazon-apigateway-integration:
                      type: http_proxy
                      httpMethod: GET
                      uri: https://status.internal.example.com/health
                      payloadFormatVersion: '1.0'
      """
    When I import it
    Then the import exit code is 1
    And the import report lists "API Implicit" as "not translated"
    And the import report mentions "no API definition in this template"
    And the import report lists "API Included" as "not translated"
    And the import report mentions "included from `api.yaml` with `AWS::Include`; import that file"
    And the import report lists "API Stored" as "not translated"
    And the import report mentions "`s3://specs/catalog.yaml`"
    And the import report lists "method GET /health" as "translated"
    And every imported bundle passes migrate-check
    When I deploy the import to "test"
    And I send GET /health
    Then the response status is 200
    And the gateway called the URL "https://status.internal.example.com/health"

  # AWS: docs.aws.amazon.com/apigateway/latest/developerguide/api-gateway-swagger-extensions-authorizer.html
  # AWS: docs.aws.amazon.com/serverless-application-model/latest/developerguide/sam-property-api-apiauth.html
  @assumed
  # Assumed: AWS docs not reachable from the build environment; API Gateway gives a method one authorizer and an API key flag, so an authorizer and api_key written as two security requirements (as SAM writes them) are both applied, and SAM's NONE scheme means no authorizer (forms taken from AWS SAM's translator output)
  Scenario: SAM's security requirements are read as API Gateway applies them
    Given this AWS export:
      """
      {"Resources": {"MyApi": {"Type": "AWS::ApiGateway::RestApi", "Properties": {"Body": {
        "swagger": "2.0",
        "info": {"title": {"Ref": "AWS::StackName"}, "version": "1.0"},
        "paths": {
          "/users": {"get": {
            "security": [{"MyCognitoAuth": []}, {"api_key": []}],
            "x-amazon-apigateway-integration": {"type": "http_proxy", "httpMethod": "GET",
              "uri": "https://users.internal.example.com/users"}}},
          "/public": {"get": {
            "security": [{"NONE": []}],
            "x-amazon-apigateway-integration": {"type": "http_proxy", "httpMethod": "GET",
              "uri": "https://users.internal.example.com/public"}}},
          "/pool": {"get": {
            "security": [{"PoolAuth": []}],
            "x-amazon-apigateway-integration": {"type": "http_proxy", "httpMethod": "GET",
              "uri": "https://users.internal.example.com/pool"}}}
        },
        "securityDefinitions": {
          "api_key": {"type": "apiKey", "name": "x-api-key", "in": "header"},
          "MyCognitoAuth": {"type": "apiKey", "name": "Authorization", "in": "header",
            "x-amazon-apigateway-authtype": "cognito_user_pools",
            "x-amazon-apigateway-authorizer": {"type": "cognito_user_pools",
              "providerARNs": ["arn:aws:cognito-idp:eu-west-1:123456789012:userpool/eu-west-1_AbCdEf123"]}},
          "PoolAuth": {"type": "apiKey", "name": "Authorization", "in": "header",
            "x-amazon-apigateway-authtype": "cognito_user_pools",
            "x-amazon-apigateway-authorizer": {"type": "cognito_user_pools",
              "providerARNs": [{"Fn::GetAtt": ["UserPool", "Arn"]}]}}
        }
      }}},
      "MyApiStage": {"Type": "AWS::ApiGateway::Stage", "Properties": {"RestApiId": {"Ref": "MyApi"}, "StageName": "Prod"}}}}
      """
    When I import it
    Then the import exit code is 1
    And the import report lists "authorization cognito_user_pools (GET /users)" as "translated"
    And the import report lists "authorization api-key (GET /users)" as "approximated"
    And the import report lists "method GET /public" as "translated"
    And the import report lists "method GET /pool" as "not translated"
    And the import report mentions "its user pool ARN is built by `Fn::GetAtt` of `UserPool.Arn`; give the resolved value"
    And every imported bundle passes migrate-check
    When I deploy the import to "test"
    And I send GET /Prod/public
    Then the response status is 200
    When I send GET /Prod/users
    Then the response status is 401

  # AWS: docs.aws.amazon.com/apigateway/latest/developerguide/http-api-develop-routes.html
  @assumed
  # Assumed: AWS docs not reachable from the build environment; an HTTP API's $default route takes every call no other route matches (form, a `$default` path key without a slash, taken from AWS SAM's translator input)
  Scenario: A $default route written without a leading slash takes every path
    Given this AWS export:
      """
      Resources:
        Edge:
          Type: AWS::Serverless::HttpApi
          Properties:
            DefinitionBody:
              openapi: 3.0.1
              info: {title: edge, version: '1'}
              paths:
                $default:
                  x-amazon-apigateway-any-method:
                    isDefaultRoute: true
                    x-amazon-apigateway-integration:
                      type: http_proxy
                      httpMethod: ANY
                      uri: https://edge.internal.example.com
                      payloadFormatVersion: '1.0'
      """
    When I import it
    Then the import exit code is 0
    And the import report lists "method ANY $default" as "translated"
    And every imported bundle passes migrate-check
    When I deploy the import to "test"
    And I send DELETE /anything/here
    Then the response status is 200
    And the gateway called the URL "https://edge.internal.example.com/anything/here"
