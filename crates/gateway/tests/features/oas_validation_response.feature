Feature: OASValidation validates the response
  With <Source>response</Source> in the response flow, the target's
  response is checked against the operation's response for its status
  code: its declared headers, and with <ValidateMessageBody> true its JSON
  body. The path matched is the path of the target endpoint Apigee called.
  A response that does not conform is replaced by the fault, status 500.

  Background:
    Given the resource file "oas/pets.yaml":
      """
      openapi: 3.0.3
      info:
        title: Pets
        version: '1.0'
      paths:
        /pets/{petId}:
          get:
            parameters:
              - name: petId
                in: path
                required: true
                schema:
                  type: integer
            responses:
              '200':
                description: A pet
                headers:
                  X-Rate-Limit:
                    required: true
                    schema:
                      type: integer
                  X-Trace:
                    schema:
                      type: string
                      format: uuid
                content:
                  application/json:
                    schema:
                      $ref: '#/components/schemas/Pet'
              default:
                description: An error
                content:
                  application/json:
                    schema:
                      type: object
                      required: [message]
                      properties:
                        message:
                          type: string
      components:
        schemas:
          Pet:
            type: object
            required: [id, name]
            properties:
              id:
                type: integer
              name:
                type: string
      """

  # Apigee: reference/policies/oas-validation-policy#what-validated
  # Apigee: reference/policies/oas-validation-policy#validatemessagebody
  # Apigee: reference/policies/oas-validation-policy#runtime-errors
  Rule: A response must match the operation's response for its status

    Background:
      Given this policy XML:
        """
        <OASValidation name="OAS-Response">
           <OASResource>oas://pets.yaml</OASResource>
           <Options>
              <ValidateMessageBody>true</ValidateMessageBody>
           </Options>
           <Source>response</Source>
        </OASValidation>
        """
      And a proxy "pets" with base path "/v1" that runs "" on the request and "OAS-Response" on the response
      And the inline bundle is deployed to "test"

    Scenario: A response with its headers and a body that matches the schema is returned
      Given the backend responds with the headers:
        | Content-Type | application/json |
        | X-Rate-Limit | 100              |
      And the backend responds with the body:
        """
        {"id": 12, "name": "Rex"}
        """
      When I send GET /v1/pets/12
      Then the response status is 200
      And the response body is:
        """
        {"id": 12, "name": "Rex"}
        """

    Scenario: A response body that does not match the schema is rejected with Failed, 500
      Given the backend responds with the headers:
        | Content-Type | application/json |
        | X-Rate-Limit | 100              |
      And the backend responds with the body:
        """
        {"id": "twelve"}
        """
      When I send GET /v1/pets/12
      Then the response status is 500
      And the fault code is "steps.oasvalidation.Failed"
      And the fault name is "Failed"

    Scenario: A response without a declared header is rejected
      Given the backend responds with the headers:
        | Content-Type | application/json |
      And the backend responds with the body:
        """
        {"id": 12, "name": "Rex"}
        """
      When I send GET /v1/pets/12
      Then the response status is 500
      And the fault code is "steps.oasvalidation.Failed"

    Scenario: A response header whose value does not match its schema is rejected
      Given the backend responds with the headers:
        | Content-Type | application/json |
        | X-Rate-Limit | many             |
      And the backend responds with the body:
        """
        {"id": 12, "name": "Rex"}
        """
      When I send GET /v1/pets/12
      Then the response status is 500
      And the fault code is "steps.oasvalidation.Failed"

    @assumed
    # Assumed: the page says declared response headers are checked for presence; OpenAPI 3.0 makes a header optional unless required is true, and an optional one is checked only when present
    Scenario: An optional response header may be absent but must match its schema when present
      Given the backend responds with the headers:
        | Content-Type | application/json |
        | X-Rate-Limit | 100              |
        | X-Trace      | not-a-uuid       |
      And the backend responds with the body:
        """
        {"id": 12, "name": "Rex"}
        """
      When I send GET /v1/pets/12
      Then the response status is 500
      And the fault code is "steps.oasvalidation.Failed"

    Scenario: A status the operation does not list is checked against its default response
      Given the backend responds with status 201 and the body:
        """
        {"error": "not found"}
        """
      And the backend responds with the header "Content-Type" set to "application/json"
      When I send GET /v1/pets/12
      Then the response status is 500
      And the fault code is "steps.oasvalidation.Failed"

  # Apigee: reference/policies/oas-validation-policy#source
  Rule: <Source>message</Source> validates the response when the policy is attached to the response flow

    Background:
      Given this policy XML:
        """
        <OASValidation name="myoaspolicy">
           <OASResource>oas://pets.yaml</OASResource>
           <Options>
              <ValidateMessageBody>true</ValidateMessageBody>
           </Options>
           <Source>message</Source>
        </OASValidation>
        """
      And a proxy "pets" with base path "/v1" that runs "myoaspolicy" on the request and "myoaspolicy" on the response

    Scenario: The request passes and the non-conforming response is rejected
      Given the inline bundle is deployed to "test"
      And the backend responds with the headers:
        | Content-Type | application/json |
        | X-Rate-Limit | 100              |
      And the backend responds with the body:
        """
        {"id": 12}
        """
      When I send GET /v1/pets/12
      Then the response status is 500
      And the fault code is "steps.oasvalidation.Failed"
      And the backend received 1 request

  # Apigee: reference/policies/oas-validation-policy#what-validated
  # "For response validation, it validates the path of the target endpoint that Apigee calls"
  Rule: A response is matched by the path of the target endpoint, not the proxy path

    Background:
      Given the resource file "oas/target.yaml":
        """
        openapi: 3.0.3
        info: {title: Pets backend, version: '1.0'}
        paths:
          /apigee/pets/{petId}:
            get:
              responses:
                '200':
                  description: A pet
                  content:
                    application/json:
                      schema:
                        type: object
                        required: [id]
        """
      And this policy XML:
        """
        <OASValidation name="OAS-Response">
           <OASResource>oas://target.yaml</OASResource>
           <Options>
              <ValidateMessageBody>true</ValidateMessageBody>
           </Options>
           <Source>response</Source>
        </OASValidation>
        """
      And a proxy "pets" with base path "/v1" that runs "" on the request and "OAS-Response" on the response
      And this target endpoint XML:
        """
        <TargetEndpoint name="default">
          <HTTPTargetConnection><URL>https://pets.example.com/apigee</URL></HTTPTargetConnection>
        </TargetEndpoint>
        """
      And the inline bundle is deployed to "test"
      And the backend responds with the header "Content-Type" set to "application/json"

    Scenario: The target path /apigee/pets/12 is found in the specification
      Given the backend responds with the body:
        """
        {"id": 12}
        """
      When I send GET /v1/pets/12
      Then the response status is 200
      And the backend received a request with path "/apigee/pets/12"

    Scenario: The response body is validated against the target path's operation
      Given the backend responds with the body:
        """
        {"name": "Rex"}
        """
      When I send GET /v1/pets/12
      Then the response status is 500
      And the fault code is "steps.oasvalidation.Failed"
