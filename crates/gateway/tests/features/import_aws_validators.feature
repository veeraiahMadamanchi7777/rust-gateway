# `rust-gateway import aws`: request validators
# (`x-amazon-apigateway-request-validators`, chosen per method or for the
# whole API by `x-amazon-apigateway-request-validator`) become an
# OASValidation step that checks the request against the API's own
# definition, written to the bundle's `resources/oas` without the AWS
# extensions. The AWS documentation could not be read from the build
# environment (docs.aws.amazon.com is not on its network allowlist), so
# the expectations are tagged; the extension's form is the one AWS's
# exports and SAM's translator outputs carry.
@import-aws
Feature: import aws translates request validators into OASValidation

  # AWS: docs.aws.amazon.com/apigateway/latest/developerguide/api-gateway-method-request-validation.html
  @assumed @jump-aws-request-validator
  # Assumed: AWS docs not reachable from the build environment; a validator with validateRequestBody checks a JSON body against the method's model and one with validateRequestParameters checks that required parameters are present, and AWS answers 400 without calling the backend
  Scenario: A request validator refuses what the definition does not allow, before the backend
    Given this AWS export:
      """
      openapi: "3.0.1"
      info: {title: pets, version: "1"}
      servers:
      - url: "https://a1b2c3d4e5.execute-api.eu-west-1.amazonaws.com/{basePath}"
        variables: {basePath: {default: "/prod"}}
      x-amazon-apigateway-request-validator: all
      x-amazon-apigateway-request-validators:
        all: {validateRequestBody: true, validateRequestParameters: true}
        params-only: {validateRequestBody: false, validateRequestParameters: true}
      paths:
        /pets:
          get:
            x-amazon-apigateway-request-validator: params-only
            parameters:
            - {name: limit, in: query, required: true, schema: {type: string}}
            x-amazon-apigateway-integration:
              type: http_proxy
              httpMethod: GET
              uri: "https://pets.internal.example.com/pets"
          post:
            requestBody:
              required: true
              content:
                application/json:
                  schema: {$ref: "#/components/schemas/NewPet"}
            x-amazon-apigateway-integration:
              type: http_proxy
              httpMethod: POST
              uri: "https://pets.internal.example.com/pets"
      components:
        schemas:
          NewPet:
            type: object
            required: [name]
            properties: {name: {type: string}}
      """
    When I import it
    Then the import exit code is 0
    And the import report lists "request validator all (POST /pets)" as "approximated"
    And the import report lists "request validator params-only (GET /pets)" as "approximated"
    And the import report mentions "BAD_REQUEST_BODY"
    And the imported file "pets/apiproxy/resources/oas/pets.json" contains "NewPet"
    And no imported bundle contains "x-amazon-apigateway"
    And every imported bundle passes migrate-check
    When I deploy the import to "test"
    Given the request header "Content-Type" is "application/json"
    When I send POST /prod/pets with body:
      """
      {"colour": "black"}
      """
    Then the response status is 400
    And the backend received 0 requests
    When I send POST /prod/pets with body:
      """
      {"name": "Rex"}
      """
    Then the response status is 200
    When I send GET /prod/pets
    Then the response status is 400
    When I send GET /prod/pets?limit=5
    Then the response status is 200
    And the backend received 2 requests

  # AWS: docs.aws.amazon.com/apigateway/latest/developerguide/supported-gateway-response-types.html
  # AWS: docs.aws.amazon.com/apigateway/latest/developerguide/api-gateway-method-request-validation.html
  @assumed @jump-aws-request-validator
  # Assumed: AWS docs not reachable from the build environment; a validator failure is answered with the BAD_REQUEST_BODY gateway response when one is set (form of a Swagger 2.0 body parameter and validators taken from AWS SAM's translator output)
  Scenario: A Swagger 2.0 validator checks the body, and BAD_REQUEST_BODY answers its failures
    Given this AWS export:
      """
      swagger: "2.0"
      info: {title: orders, version: "1"}
      basePath: /prod
      x-amazon-apigateway-request-validators:
        body-only: {validateRequestBody: true, validateRequestParameters: false}
      paths:
        /orders:
          post:
            consumes: [application/json]
            x-amazon-apigateway-request-validator: body-only
            parameters:
            - {name: order, in: body, required: true, schema: {$ref: "#/definitions/Order"}}
            x-amazon-apigateway-integration:
              type: http_proxy
              httpMethod: POST
              uri: "https://orders.internal.example.com/orders"
      definitions:
        Order:
          type: object
          required: [sku]
          properties: {sku: {type: string}, quantity: {type: integer}}
      x-amazon-apigateway-gateway-responses:
        BAD_REQUEST_BODY:
          statusCode: 422
          responseTemplates:
            application/json: '{"error": "invalid order"}'
      """
    When I import it
    Then the import exit code is 0
    And the import report lists "request validator body-only (POST /orders)" as "approximated"
    And the imported file "orders/apiproxy/resources/oas/orders.json" contains "#/components/schemas/Order"
    And every imported bundle passes migrate-check
    When I deploy the import to "test"
    Given the request header "Content-Type" is "application/json"
    When I send POST /prod/orders with body:
      """
      {"sku": "A-1", "quantity": "two"}
      """
    Then the response status is 422
    And the response body is '{"error": "invalid order"}'
    And the backend received 0 requests
    When I send POST /prod/orders with body:
      """
      {"sku": "A-1", "quantity": 2}
      """
    Then the response status is 200

  # AWS: docs.aws.amazon.com/apigateway/latest/developerguide/api-gateway-method-request-validation.html
  @assumed @jump-aws-request-validator
  # Assumed: AWS docs not reachable from the build environment; API Gateway takes `openapi: "3.0"` as OpenAPI 3.0 (form taken from AWS SAM's translator output, which writes it so), while the OASValidation policy reads only 3.0.x, so the copy says 3.0.1
  Scenario: A definition that says openapi 3.0 is given to the policy as 3.0.1
    Given this AWS export:
      """
      openapi: "3.0"
      info: {title: notes, version: "1"}
      x-amazon-apigateway-request-validators:
        params: {validateRequestBody: false, validateRequestParameters: true}
      paths:
        /notes:
          get:
            x-amazon-apigateway-request-validator: params
            parameters:
            - {name: q, in: query, required: true, schema: {type: string}}
            x-amazon-apigateway-integration: {type: http_proxy, httpMethod: GET, uri: "https://notes.internal.example.com/notes"}
      """
    When I import it
    Then the import exit code is 0
    And the imported file "notes/apiproxy/resources/oas/notes.json" contains '"openapi": "3.0.1"'
    And every imported bundle passes migrate-check
    When I deploy the import to "test"
    And I send GET /notes
    Then the response status is 400
    When I send GET /notes?q=milk
    Then the response status is 200
