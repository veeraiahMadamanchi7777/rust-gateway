Feature: OASValidation validates the request body
  A body the operation requires must exist. With <ValidateMessageBody>
  true, a body sent as application/json is validated against the schema of
  the operation's request body, references within the document included.
  A body of any other content type passes without its content being
  validated.

  Background:
    Given the resource file "oas/pets.yaml":
      """
      openapi: 3.0.3
      info:
        title: Pets
        version: '1.0'
      paths:
        /pets:
          post:
            requestBody:
              required: true
              content:
                application/json:
                  schema:
                    $ref: '#/components/schemas/NewPet'
            responses:
              '201':
                description: Created
        /animals:
          post:
            requestBody:
              content:
                application/json:
                  schema:
                    oneOf:
                      - $ref: '#/components/schemas/Cat'
                      - $ref: '#/components/schemas/Dog'
                    discriminator:
                      propertyName: kind
                      mapping:
                        cat: '#/components/schemas/Cat'
                        dog: '#/components/schemas/Dog'
            responses:
              '201':
                description: Created
        /labels:
          post:
            requestBody:
              content:
                application/json:
                  schema:
                    allOf:
                      - $ref: '#/components/schemas/Identified'
                      - type: object
                        required: [label]
                        properties:
                          label:
                            type: string
                    not:
                      required: [deleted]
            responses:
              '201':
                description: Created
      components:
        schemas:
          NewPet:
            type: object
            required: [name]
            additionalProperties: false
            properties:
              name:
                type: string
                minLength: 1
                maxLength: 20
              tag:
                type: string
                nullable: true
              birthday:
                type: string
                format: date
              weight:
                type: number
                minimum: 0
                exclusiveMinimum: true
              tags:
                type: array
                maxItems: 3
                uniqueItems: true
                items:
                  type: string
              owner:
                $ref: '#/components/schemas/Owner'
          Owner:
            type: object
            required: [email]
            properties:
              email:
                type: string
                format: email
          Identified:
            type: object
            required: [id]
            properties:
              id:
                type: integer
          Cat:
            type: object
            required: [kind, indoor]
            properties:
              kind:
                type: string
              indoor:
                type: boolean
          Dog:
            type: object
            required: [kind, barks]
            properties:
              kind:
                type: string
              barks:
                type: boolean
      """

  # Apigee: reference/policies/oas-validation-policy#validatemessagebody
  # Apigee: reference/policies/oas-validation-policy#validate-request-message
  # Apigee: reference/policies/oas-validation-policy#runtime-errors
  Rule: With ValidateMessageBody true, a JSON body must match the operation's schema

    Background:
      Given this policy XML:
        """
        <OASValidation name="myoaspolicy">
           <OASResource>oas://pets.yaml</OASResource>
           <Options>
              <ValidateMessageBody>true</ValidateMessageBody>
           </Options>
           <Source>request</Source>
        </OASValidation>
        """
      And a proxy "pets" with base path "/v1" that runs "myoaspolicy" on the request
      And the inline bundle is deployed to "test"
      And the request header "Content-Type" is "application/json"

    Scenario: A body that matches the schema reaches the backend
      When I send POST /v1/pets with body:
        """
        {"name": "Rex", "tag": null, "birthday": "2020-02-29", "weight": 12.5, "tags": ["good", "dog"], "owner": {"email": "ada@example.com"}}
        """
      Then the response status is 200
      And the backend received 1 request

    Scenario: A body missing a required property is rejected with Failed, 400
      When I send POST /v1/pets with body:
        """
        {"tag": "dog"}
        """
      Then the response status is 400
      And the fault code is "steps.oasvalidation.Failed"
      And the fault name is "Failed"
      And the backend received 0 requests

    Scenario: A property of the wrong type is rejected
      When I send POST /v1/pets with body:
        """
        {"name": 5}
        """
      Then the response status is 400

    Scenario: A property the schema does not allow is rejected when additionalProperties is false
      When I send POST /v1/pets with body:
        """
        {"name": "Rex", "colour": "brown"}
        """
      Then the response status is 400

    Scenario: A nested schema reached through $ref is applied
      When I send POST /v1/pets with body:
        """
        {"name": "Rex", "owner": {"email": "not an email"}}
        """
      Then the response status is 400

    Scenario: A string longer than maxLength is rejected
      When I send POST /v1/pets with body:
        """
        {"name": "A name far longer than twenty characters"}
        """
      Then the response status is 400

    Scenario: exclusiveMinimum rejects the minimum itself
      When I send POST /v1/pets with body:
        """
        {"name": "Rex", "weight": 0}
        """
      Then the response status is 400

    Scenario: uniqueItems rejects a repeated item
      When I send POST /v1/pets with body:
        """
        {"name": "Rex", "tags": ["good", "good"]}
        """
      Then the response status is 400

    Scenario: A body that is not JSON cannot be validated and is rejected
      When I send POST /v1/pets with body:
        """
        {"name": "Rex"
        """
      Then the response status is 400
      And the fault code is "steps.oasvalidation.Failed"

    Scenario: A required body that is missing is rejected
      When I send POST /v1/pets
      Then the response status is 400
      And the fault code is "steps.oasvalidation.Failed"

    Scenario: The discriminator chooses the schema of oneOf that applies
      When I send POST /v1/animals with body:
        """
        {"kind": "cat", "indoor": true}
        """
      Then the response status is 200

    Scenario: A body that does not match the schema the discriminator chooses is rejected
      When I send POST /v1/animals with body:
        """
        {"kind": "dog", "indoor": true}
        """
      Then the response status is 400

    Scenario: Every schema of allOf applies
      When I send POST /v1/labels with body:
        """
        {"id": 1}
        """
      Then the response status is 400

    Scenario: A body matching every schema of allOf and not the not schema is accepted
      When I send POST /v1/labels with body:
        """
        {"id": 1, "label": "first"}
        """
      Then the response status is 200

    Scenario: A body matching the not schema is rejected
      When I send POST /v1/labels with body:
        """
        {"id": 1, "label": "first", "deleted": true}
        """
      Then the response status is 400

  # Apigee: reference/policies/oas-validation-policy#validatemessagebody
  Rule: A body of a content type other than application/json passes without validation

    Background:
      Given this policy XML:
        """
        <OASValidation name="myoaspolicy">
           <OASResource>oas://pets.yaml</OASResource>
           <Options>
              <ValidateMessageBody>true</ValidateMessageBody>
           </Options>
        </OASValidation>
        """
      And a proxy "pets" with base path "/v1" that runs "myoaspolicy" on the request
      And the inline bundle is deployed to "test"

    Scenario: A text/plain body that would not match the schema reaches the backend
      Given the request header "Content-Type" is "text/plain"
      When I send POST /v1/pets with body:
        """
        {"tag": "dog"}
        """
      Then the response status is 200
      And the backend received 1 request

  # Apigee: reference/policies/oas-validation-policy#validatemessagebody
  # Apigee: reference/policies/oas-validation-policy#what-validated
  Rule: With ValidateMessageBody false (the default), only the existence of a required body is validated

    Background:
      Given this policy XML:
        """
        <OASValidation name="myoaspolicy">
           <OASResource>oas://pets.yaml</OASResource>
        </OASValidation>
        """
      And a proxy "pets" with base path "/v1" that runs "myoaspolicy" on the request
      And the inline bundle is deployed to "test"
      And the request header "Content-Type" is "application/json"

    Scenario: A body that does not match the schema reaches the backend
      When I send POST /v1/pets with body:
        """
        {"tag": "dog"}
        """
      Then the response status is 200
      And the backend received 1 request

    Scenario: A required body that is missing is rejected
      When I send POST /v1/pets
      Then the response status is 400
      And the fault code is "steps.oasvalidation.Failed"
      And the backend received 0 requests
