Feature: OASValidation matches the path below the base path and the verb
  A request is matched by its path minus the proxy's base path against the
  path patterns of the specification, then by its verb against the
  operations of that path. The base path the specification gives in its
  servers is ignored.

  Background:
    Given the resource file "oas/pets.yaml":
      """
      openapi: 3.0.3
      info:
        title: Pets
        version: '1.0'
      servers:
        - url: https://pets.example.com/api
      paths:
        /pets:
          get:
            responses:
              '200':
                description: The pets
        /pets/mine:
          get:
            responses:
              '200':
                description: My pets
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
        /owners/{ownerId}/pets:
          get:
            parameters:
              - name: ownerId
                in: path
                required: true
                schema:
                  type: string
            responses:
              '200':
                description: The owner's pets
      """
    And this policy XML:
      """
      <OASValidation continueOnError="false" enabled="true" name="OpenAPI-Spec-Validation-1">
          <DisplayName>OpenAPI Spec Validation-1</DisplayName>
          <Properties/>
          <Source>request</Source>
          <OASResource>oas://pets.yaml</OASResource>
      </OASValidation>
      """
    And a proxy "pets" with base path "/v1" that runs "OpenAPI-Spec-Validation-1" on the request
    And the inline bundle is deployed to "test"

  # Apigee: reference/policies/oas-validation-policy#what-validated
  Rule: The path minus the proxy base path must match a path of the specification

    Scenario: The base path of the proxy is removed and the servers URL of the specification is ignored
      When I send GET /v1/pets
      Then the response status is 200
      And the backend received 1 request

    Scenario: A path template matches a path with a value in its place
      When I send GET /v1/owners/ada/pets
      Then the response status is 200
      And the backend received 1 request

    # Apigee: reference/policies/oas-validation-policy#runtime-errors
    Scenario: A path the specification does not define is rejected with Failed, 400
      When I send GET /v1/cats
      Then the response status is 400
      And the fault code is "steps.oasvalidation.Failed"
      And the fault name is "Failed"
      And the backend received 0 requests

    Scenario: The base path the specification gives in its servers is not expected in the request
      When I send GET /v1/api/pets
      Then the response status is 400
      And the fault code is "steps.oasvalidation.Failed"
      And the backend received 0 requests

    @assumed
    # Assumed: the page does not say how path templates are ranked; OpenAPI 3.0 says a concrete path matches before a templated one
    Scenario: A concrete path wins over a templated one
      When I send GET /v1/pets/mine
      Then the response status is 200
      And the backend received 1 request

  # Apigee: reference/policies/oas-validation-policy#what-validated
  # Apigee: reference/policies/oas-validation-policy#fault-variables
  Rule: The verb must be defined for the path

    Scenario: A verb the path defines is accepted
      When I send GET /v1/pets/12
      Then the response status is 200

    Scenario: A verb the path does not define is rejected with the documented reason
      When I send POST /v1/owners/ada/pets
      Then the response status is 400
      And the fault code is "steps.oasvalidation.Failed"
      And the fault string is:
        """
        OASValidation OpenAPI-Spec-Validation-1 with resource "oas://pets.yaml": failed with reason: "[ERROR - POST operation not allowed on path '/owners/ada/pets'.: []]"
        """
      And the backend received 0 requests
