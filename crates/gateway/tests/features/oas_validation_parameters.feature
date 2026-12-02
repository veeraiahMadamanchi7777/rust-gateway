Feature: OASValidation validates the parameters of a request
  Required path, query, header and cookie parameters must be present and
  their values must match their schemas. Parameters the specification does
  not define are let through unless <AllowUnspecifiedParameters> says
  otherwise.

  Background:
    Given the resource file "oas/pets.yaml":
      """
      openapi: 3.0.3
      info:
        title: Pets
        version: '1.0'
      security:
        - api_key: []
      paths:
        /pets:
          get:
            parameters:
              - name: limit
                in: query
                schema:
                  type: integer
                  format: int32
                  minimum: 1
                  maximum: 100
              - name: status
                in: query
                schema:
                  type: array
                  items:
                    type: string
                    enum: [available, pending, sold]
              - name: since
                in: query
                schema:
                  type: string
                  format: date
            responses:
              '200':
                description: The pets
        /pets/{petId}:
          parameters:
            - name: petId
              in: path
              required: true
              schema:
                type: integer
                format: int64
          get:
            parameters:
              - name: X-Request-ID
                in: header
                required: true
                schema:
                  type: string
                  format: uuid
            responses:
              '200':
                description: A pet
          delete:
            parameters:
              - name: session
                in: cookie
                required: true
                schema:
                  type: string
                  minLength: 8
            responses:
              '204':
                description: Deleted
        /products/{product-id}:
          get:
            operationId: getProduct
            summary: Get product by id
            description: returns information regarding a product, by id
            parameters:
              - name: product-id
                in: path
                description: id of the product
                required: true
                schema:
                  type: string
                  pattern: '^\w{3}-\d{4}$'
            responses:
              '200':
                description: The product
        /orders:
          get:
            security:
              - api_key: []
            responses:
              '200':
                description: The orders
          post:
            security:
              - bearer: []
            responses:
              '201':
                description: Created
      components:
        securitySchemes:
          api_key:
            type: apiKey
            in: header
            name: X-API-Key
          bearer:
            type: http
            scheme: bearer
      """

  # Apigee: reference/policies/oas-validation-policy#what-validated
  # Apigee: reference/policies/oas-validation-policy#runtime-errors
  Rule: Required parameters must be present and values must match their schemas

    Background:
      Given this policy XML:
        """
        <OASValidation name="myoaspolicy">
           <OASResource>oas://pets.yaml</OASResource>
           <Source>request</Source>
        </OASValidation>
        """
      And a proxy "pets" with base path "/v1" that runs "myoaspolicy" on the request
      And the inline bundle is deployed to "test"

    Scenario: A required header present with a value of its format is accepted
      When I send GET /v1/pets/12 with headers:
        | X-Request-ID | 3fa85f64-5717-4562-b3fc-2c963f66afa6 |
      Then the response status is 200
      And the backend received 1 request

    Scenario: A missing required header is rejected with Failed, 400
      When I send GET /v1/pets/12
      Then the response status is 400
      And the fault code is "steps.oasvalidation.Failed"
      And the backend received 0 requests

    Scenario: A header value not of its format is rejected
      When I send GET /v1/pets/12 with headers:
        | X-Request-ID | not-a-uuid |
      Then the response status is 400
      And the fault code is "steps.oasvalidation.Failed"

    Scenario: A path parameter that is not of its type is rejected
      When I send GET /v1/pets/twelve with headers:
        | X-Request-ID | 3fa85f64-5717-4562-b3fc-2c963f66afa6 |
      Then the response status is 400
      And the fault code is "steps.oasvalidation.Failed"

    Scenario: A required cookie present with a valid value is accepted
      When I send DELETE /v1/pets/12 with headers:
        | Cookie | session=abcdefgh12 |
      Then the response status is 200
      And the backend received 1 request

    Scenario: A missing required cookie is rejected
      When I send DELETE /v1/pets/12
      Then the response status is 400
      And the fault code is "steps.oasvalidation.Failed"

    Scenario: A cookie shorter than its minLength is rejected
      When I send DELETE /v1/pets/12 with headers:
        | Cookie | session=short |
      Then the response status is 400
      And the fault code is "steps.oasvalidation.Failed"

    Scenario: Query parameters within their schemas are accepted
      When I send GET /v1/pets?limit=10&status=available&status=sold&since=2024-02-29
      Then the response status is 200
      And the backend received 1 request

    Scenario: A query parameter below its minimum is rejected
      When I send GET /v1/pets?limit=0
      Then the response status is 400
      And the fault code is "steps.oasvalidation.Failed"
      And the backend received 0 requests

    Scenario: A query parameter above its maximum is rejected
      When I send GET /v1/pets?limit=101
      Then the response status is 400

    Scenario: A query parameter that is not an integer is rejected
      When I send GET /v1/pets?limit=ten
      Then the response status is 400

    Scenario: An array item outside its enum is rejected
      When I send GET /v1/pets?status=available&status=lost
      Then the response status is 400

    Scenario: A date that does not exist is rejected
      When I send GET /v1/pets?since=2023-02-29
      Then the response status is 400

    Scenario: An optional parameter may be left out
      When I send GET /v1/pets
      Then the response status is 200

  # Apigee: reference/policies/oas-validation-policy#openapi-patterns-in-schema
  Rule: A pattern is applied to the value of a string parameter

    Background:
      Given this policy XML:
        """
        <OASValidation name="myoaspolicy">
           <OASResource>oas://pets.yaml</OASResource>
        </OASValidation>
        """
      And a proxy "pets" with base path "/v1" that runs "myoaspolicy" on the request
      And the inline bundle is deployed to "test"

    Scenario: A product id of three word characters, a dash and four digits is accepted
      When I send GET /v1/products/ABC-1234
      Then the response status is 200

    Scenario: A product id that does not match the pattern is rejected
      When I send GET /v1/products/AB-12
      Then the response status is 400
      And the fault code is "steps.oasvalidation.Failed"

  # Apigee: reference/policies/oas-validation-policy#openapi-patterns-in-schema
  Rule: A pattern outside the recommended regex subset is applied when the policy runs

    Background:
      Given the resource file "oas/lookahead.yaml":
        """
        openapi: 3.0.3
        info: {title: Products, version: '1.0'}
        paths:
          /products/{product-id}:
            get:
              parameters:
                - name: product-id
                  in: path
                  required: true
                  schema:
                    type: string
                    pattern: '^(?![a-z])\w{3}-\d{4}$'
              responses:
                '200': {description: The product}
        """
      And this policy XML:
        """
        <OASValidation name="myoaspolicy">
           <OASResource>oas://lookahead.yaml</OASResource>
        </OASValidation>
        """
      And a proxy "products" with base path "/v1" that runs "myoaspolicy" on the request
      And the inline bundle is deployed to "test"

    Scenario: A negative lookahead lets a value it allows through
      When I send GET /v1/products/ABC-1234
      Then the response status is 200

    Scenario: A negative lookahead rejects a value it excludes
      When I send GET /v1/products/abc-1234
      Then the response status is 400
      And the fault code is "steps.oasvalidation.Failed"

  # Apigee: reference/policies/oas-validation-policy#openapi-patterns-in-schema
  Rule: An invalid pattern outside the recommended subset is detected only when the policy runs

    Background:
      Given the resource file "oas/broken.yaml":
        """
        openapi: 3.0.3
        info: {title: Products, version: '1.0'}
        paths:
          /products/{product-id}:
            get:
              parameters:
                - name: product-id
                  in: path
                  required: true
                  schema:
                    type: string
                    pattern: '^(?![a-z]\w{3}-\d{4}$'
              responses:
                '200': {description: The product}
        """
      And this policy XML:
        """
        <OASValidation name="myoaspolicy">
           <OASResource>oas://broken.yaml</OASResource>
        </OASValidation>
        """
      And a proxy "products" with base path "/v1" that runs "myoaspolicy" on the request

    Scenario: The proxy deploys although the pattern is invalid
      When I deploy the inline bundle to "test"
      Then the deployment succeeds

    @assumed
    # Assumed: the page says the error is detected at runtime but not which fault it raises; this gateway raises Failed
    Scenario: The request is rejected when the pattern is applied
      Given the inline bundle is deployed to "test"
      When I send GET /v1/products/ABC-1234
      Then the response status is 400
      And the fault code is "steps.oasvalidation.Failed"

  # Apigee: reference/policies/oas-validation-policy#allowunspecified
  Rule: Unspecified parameters are allowed by default

    Background:
      Given this policy XML:
        """
        <OASValidation name="myoaspolicy">
           <OASResource>oas://pets.yaml</OASResource>
        </OASValidation>
        """
      And a proxy "pets" with base path "/v1" that runs "myoaspolicy" on the request
      And the inline bundle is deployed to "test"

    Scenario: A query parameter, a header and a cookie the specification does not define are let through
      When I send GET /v1/pets?color=brown with headers:
        | X-Debug | 1          |
        | Cookie  | tracking=1 |
      Then the response status is 200
      And the backend received 1 request

  # Apigee: reference/policies/oas-validation-policy#allowunspecified
  # Apigee: reference/policies/oas-validation-policy#validate-parameters
  Rule: With Header, Query and Cookie false, a parameter the specification does not define fails the policy

    Background:
      Given this policy XML:
        """
        <OASValidation name="myoaspolicy">
           <OASResource>oas://pets.yaml</OASResource>
           <Options>
              <AllowUnspecifiedParameters>
                 <Header>false</Header>
                 <Query>false</Query>
                 <Cookie>false</Cookie>
              </AllowUnspecifiedParameters>
           </Options>
        </OASValidation>
        """
      And a proxy "pets" with base path "/v1" that runs "myoaspolicy" on the request
      And the inline bundle is deployed to "test"

    Scenario: A query parameter the specification defines is accepted
      When I send GET /v1/pets?limit=5
      Then the response status is 200

    Scenario: A query parameter the specification does not define is rejected
      When I send GET /v1/pets?color=brown
      Then the response status is 400
      And the fault code is "steps.oasvalidation.Failed"
      And the backend received 0 requests

    Scenario: A header the specification does not define is rejected
      When I send GET /v1/pets with headers:
        | X-Debug | 1 |
      Then the response status is 400
      And the fault code is "steps.oasvalidation.Failed"

    Scenario: A cookie the specification does not define is rejected
      When I send GET /v1/pets with headers:
        | Cookie | tracking=1 |
      Then the response status is 400
      And the fault code is "steps.oasvalidation.Failed"

    @assumed
    # Assumed: the page does not list headers that never count as parameters; this gateway exempts transport headers and those OpenAPI 3.0 forbids as parameters (Accept, Content-Type, Authorization)
    Scenario: The headers every HTTP request carries are not unspecified parameters
      When I send GET /v1/pets with headers:
        | Accept        | application/json |
        | Authorization | Bearer abc       |
      Then the response status is 200

    @assumed
    # Assumed: the page does not say whether a security scheme's key counts as a defined parameter; this gateway counts it
    Scenario: The header an apiKey security scheme names is not unspecified
      When I send GET /v1/orders with headers:
        | X-API-Key | abc |
      Then the response status is 200

  # Apigee: reference/policies/oas-validation-policy#openapi-specification-support
  # Apigee: reference/policies/oas-validation-policy#oasresource
  Rule: Security requirements of the operation are enforced, those of the document are not

    Background:
      Given this policy XML:
        """
        <OASValidation name="myoaspolicy">
           <OASResource>oas://pets.yaml</OASResource>
        </OASValidation>
        """
      And a proxy "pets" with base path "/v1" that runs "myoaspolicy" on the request
      And the inline bundle is deployed to "test"

    Scenario: An apiKey requirement is met by its header
      When I send GET /v1/orders with headers:
        | X-API-Key | abc |
      Then the response status is 200

    Scenario: An apiKey requirement without its header is rejected
      When I send GET /v1/orders
      Then the response status is 400
      And the fault code is "steps.oasvalidation.Failed"
      And the backend received 0 requests

    Scenario: An http requirement is met by an Authorization header
      When I send POST /v1/orders with headers:
        | Authorization | Bearer abc |
      Then the response status is 200

    Scenario: An http requirement without an Authorization header is rejected
      When I send POST /v1/orders
      Then the response status is 400

    Scenario: The security requirement set at the document level is not enforced
      When I send GET /v1/pets
      Then the response status is 200
