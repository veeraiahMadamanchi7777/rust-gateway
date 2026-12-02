# `rust-gateway import aws` reads Swagger 2.0 definitions as well as
# OpenAPI 3.0: AWS REST APIs are often kept and exported in that form
# (`get-export --export-type swagger`), and most SAM `DefinitionBody`s
# use it. The kit maps Swagger 2.0 onto the same OpenAPI 3.0 reading
# (`servers` from `schemes`, `host` and `basePath`; `securityDefinitions`
# as security schemes; body parameters as a request body); the
# `x-amazon-apigateway-*` extensions are the same in both. The forms are
# taken from AWS's api-gateway-secure-pet-store sample and from AWS SAM's
# integration templates. The AWS documentation could not be read from the
# build environment (docs.aws.amazon.com is not on its network
# allowlist), so the expectations are tagged.
@import-aws
Feature: import aws reads Swagger 2.0 definitions

  # AWS: docs.aws.amazon.com/apigateway/latest/developerguide/api-gateway-export-api.html
  # AWS: docs.aws.amazon.com/apigateway/latest/developerguide/apigateway-integrate-with-cognito.html
  @assumed
  # Assumed: AWS docs not reachable from the build environment; a Swagger 2.0 export names the stage in basePath, and its securityDefinitions carry the same authorizer extensions as an OpenAPI 3.0 export's securitySchemes
  Scenario: A Swagger 2.0 export is translated like an OpenAPI 3.0 export
    Given this AWS export:
      """
      swagger: "2.0"
      info: {title: pets, version: "1"}
      host: "a1b2c3d4e5.execute-api.eu-west-1.amazonaws.com"
      basePath: "/prod"
      schemes: [https]
      produces: [application/json]
      paths:
        /pets/{petId}:
          get:
            parameters:
            - {name: petId, in: path, required: true, type: string}
            responses:
              200: {description: a pet, schema: {$ref: "#/definitions/Pet"}}
            x-amazon-apigateway-integration:
              type: http_proxy
              httpMethod: GET
              uri: "https://pets.internal.example.com/pets/{petId}"
              requestParameters:
                integration.request.path.petId: method.request.path.petId
        /me:
          get:
            security:
            - shop-users: []
            x-amazon-apigateway-integration:
              type: http_proxy
              httpMethod: GET
              uri: "https://profile.internal.example.com/me"
      securityDefinitions:
        shop-users:
          type: apiKey
          name: Authorization
          in: header
          x-amazon-apigateway-authtype: cognito_user_pools
          x-amazon-apigateway-authorizer:
            type: cognito_user_pools
            providerARNs:
            - "arn:aws:cognito-idp:eu-west-1:123456789012:userpool/eu-west-1_AbCdEf123"
      definitions:
        Pet:
          type: object
          properties: {id: {type: string}}
      x-amazon-apigateway-api-key-source: HEADER
      """
    When I import it
    Then the import exit code is 0
    And the import report lists "method GET /pets/{petId}" as "translated"
    And the import report lists "authorization cognito_user_pools (GET /me)" as "translated"
    And every imported bundle passes migrate-check
    When I deploy the import to "test"
    And I send GET /prod/pets/7
    Then the response status is 200
    And the gateway called the URL "https://pets.internal.example.com/pets/7"
    When I send GET /prod/me
    Then the response status is 401

  # AWS: docs.aws.amazon.com/serverless-application-model/latest/developerguide/sam-resource-api.html
  @assumed
  # Assumed: AWS docs not reachable from the build environment; x-amazon-apigateway-any-method takes every verb, {proxy+} every path below it, and the API is served under the template's StageName, not the definition's basePath (form taken from AWS SAM's integration template basic_api_inline_swagger)
  Scenario: A SAM template's Swagger 2.0 definition with a greedy path is imported and called
    Given this AWS export:
      """
      Resources:
        Proxy:
          Type: AWS::Serverless::Api
          Properties:
            StageName: demo
            DefinitionBody:
              swagger: '2.0'
              info: {title: proxy, version: '1'}
              basePath: /ignored
              schemes: [https]
              paths:
                /http/{proxy+}:
                  x-amazon-apigateway-any-method:
                    parameters:
                    - {name: proxy, in: path}
                    x-amazon-apigateway-integration:
                      type: http_proxy
                      uri: https://httpbin.internal.example.com/http/{proxy}
                      httpMethod: ANY
                      passthroughBehavior: when_no_match
                      requestParameters:
                        integration.request.path.proxy: method.request.path.proxy
      """
    When I import it
    Then the import exit code is 0
    And the import report lists "method ANY /http/{proxy+}" as "translated"
    And every imported bundle passes migrate-check
    When I deploy the import to "test"
    And I send POST /demo/http/anything/at/all
    Then the response status is 200
    And the gateway called the URL "https://httpbin.internal.example.com/http/anything/at/all"

  # AWS: docs.aws.amazon.com/apigateway/latest/developerguide/permissions.html
  @assumed
  # Assumed: AWS docs not reachable from the build environment; the older x-amazon-apigateway-auth extension with type aws_iam makes callers sign with SigV4 (form taken from AWS's api-gateway-secure-pet-store sample)
  Scenario: A method with the older AWS_IAM auth extension is left out, with every reason
    Given this AWS export:
      """
      swagger: "2.0"
      info: {title: secure, version: "1"}
      paths:
        /pets:
          post:
            parameters:
            - {name: NewPet, in: body, schema: {type: object}}
            x-amazon-apigateway-auth: {type: aws_iam}
            x-amazon-apigateway-integration:
              type: aws
              httpMethod: POST
              uri: "arn:aws:apigateway:us-east-1:lambda:path/2015-03-31/functions/arn:aws:lambda:us-east-1:123456789012:function:pets/invocations"
              requestTemplates:
                application/json: '{"body": $input.json(''$'')}'
        /status:
          get:
            x-amazon-apigateway-auth: {type: none}
            x-amazon-apigateway-integration:
              type: http_proxy
              httpMethod: GET
              uri: "https://status.internal.example.com/status"
      """
    When I import it
    Then the import exit code is 1
    And the import report mentions "AWS_IAM (callers sign with SigV4)"
    And the import report mentions "Lambda function `pets`"
    And the import report lists "method GET /status" as "translated"
