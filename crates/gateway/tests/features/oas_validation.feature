Feature: OASValidation validates a message against an OpenAPI 3.0 specification
  The policy names an OpenAPI 3.0 document stored in the bundle under
  resources/oas, in JSON or YAML, and checks the request (or the response)
  against it: the path below the proxy base path, the verb, the parameters
  and, when asked, the JSON body. A message that does not conform never
  reaches the backend.

  # Apigee: reference/policies/oas-validation-policy#oasresource
  # Apigee: reference/policies/oas-validation-policy#deployment-errors
  Rule: The specification is read from resources/oas when the proxy is deployed

    Scenario: A YAML specification named with oas:// deploys and lets a conforming request through
      Given the resource file "oas/my-spec.yaml":
        """
        openapi: 3.0.0
        info:
          title: Pets
          version: '1.0'
        paths:
          /pets:
            get:
              responses:
                '200':
                  description: The pets
        """
      And this policy XML:
        """
        <OASValidation continueOnError="false" enabled="true" name="OpenAPI-Spec-Validation-1">
            <DisplayName>OpenAPI Spec Validation-1</DisplayName>
            <Properties/>
            <Source>request</Source>
            <OASResource>oas://my-spec.yaml</OASResource>
        </OASValidation>
        """
      And a proxy "pets" with base path "/v1" that runs "OpenAPI-Spec-Validation-1" on the request
      And the inline bundle is deployed to "test"
      When I send GET /v1/pets
      Then the response status is 200
      And the backend received 1 request

    Scenario: A JSON specification deploys
      Given the resource file "oas/my-spec.json":
        """
        {"openapi": "3.0.3", "info": {"title": "Pets", "version": "1.0"},
         "paths": {"/pets": {"get": {"responses": {"200": {"description": "The pets"}}}}}}
        """
      And this policy XML:
        """
        <OASValidation name="myoaspolicy">
           <OASResource>oas://my-spec.json</OASResource>
           <Options>
              <ValidateMessageBody>true</ValidateMessageBody>
           </Options>
           <Source>request</Source>
        </OASValidation>
        """
      And a proxy "pets" with base path "/v1" that runs "myoaspolicy" on the request
      When I deploy the inline bundle to "test"
      Then the deployment succeeds

    Scenario: The .yml extension is accepted
      Given the resource file "oas/my-spec.yml":
        """
        openapi: 3.0.0
        info: {title: Pets, version: '1.0'}
        paths: {}
        """
      And this policy XML:
        """
        <OASValidation name="myoaspolicy">
           <OASResource>oas://my-spec.yml</OASResource>
        </OASValidation>
        """
      And a proxy "pets" with base path "/v1" that runs "myoaspolicy" on the request
      When I deploy the inline bundle to "test"
      Then the deployment succeeds

    Scenario: ResourceDoesNotExist: a specification missing from resources/oas is refused
      Given this policy XML:
        """
        <OASValidation name="myoaspolicy">
           <OASResource>oas://my-spec.yaml</OASResource>
        </OASValidation>
        """
      And a proxy "pets" with base path "/v1" that runs "myoaspolicy" on the request
      When I deploy the inline bundle to "test"
      Then the deployment is refused
      And the deployment error mentions "ResourceDoesNotExist"

    Scenario: BadResourceURL: a resource URL that is not oas:// is refused
      Given the resource file "oas/my-spec.yaml":
        """
        openapi: 3.0.0
        info: {title: Pets, version: '1.0'}
        paths: {}
        """
      And this policy XML:
        """
        <OASValidation name="myoaspolicy">
           <OASResource>jsc://my-spec.yaml</OASResource>
        </OASValidation>
        """
      And a proxy "pets" with base path "/v1" that runs "myoaspolicy" on the request
      When I deploy the inline bundle to "test"
      Then the deployment is refused
      And the deployment error mentions "BadResourceURL"

    Scenario: BadResourceURL: a file that is not JSON or YAML is refused
      Given the resource file "oas/my-spec.txt":
        """
        openapi: 3.0.0
        """
      And this policy XML:
        """
        <OASValidation name="myoaspolicy">
           <OASResource>oas://my-spec.txt</OASResource>
        </OASValidation>
        """
      And a proxy "pets" with base path "/v1" that runs "myoaspolicy" on the request
      When I deploy the inline bundle to "test"
      Then the deployment is refused
      And the deployment error mentions "BadResourceURL"

    Scenario: ResourceCompileFailed: a document that does not parse is refused
      Given the resource file "oas/my-spec.yaml":
        """
        openapi: 3.0.0
        paths: [unclosed
        """
      And this policy XML:
        """
        <OASValidation name="myoaspolicy">
           <OASResource>oas://my-spec.yaml</OASResource>
        </OASValidation>
        """
      And a proxy "pets" with base path "/v1" that runs "myoaspolicy" on the request
      When I deploy the inline bundle to "test"
      Then the deployment is refused
      And the deployment error mentions "ResourceCompileFailed"

    Scenario: ResourceCompileFailed: a Swagger 2.0 document is not an OpenAPI 3.0 specification
      Given the resource file "oas/my-spec.yaml":
        """
        swagger: '2.0'
        info: {title: Pets, version: '1.0'}
        paths: {}
        """
      And this policy XML:
        """
        <OASValidation name="myoaspolicy">
           <OASResource>oas://my-spec.yaml</OASResource>
        </OASValidation>
        """
      And a proxy "pets" with base path "/v1" that runs "myoaspolicy" on the request
      When I deploy the inline bundle to "test"
      Then the deployment is refused
      And the deployment error mentions "ResourceCompileFailed"

    # Apigee: reference/policies/oas-validation-policy#openapi-patterns-in-schema
    # "^([a-z]\w{3}-\d{4}$ ... Apigee will report this error at the time you import or save your API proxy."
    Scenario: ResourceCompileFailed: a pattern missing a closing parenthesis is refused
      Given the resource file "oas/my-spec.yaml":
        """
        openapi: 3.0.0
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
                    pattern: '^([a-z]\w{3}-\d{4}$'
              responses:
                '200': {description: The product}
        """
      And this policy XML:
        """
        <OASValidation name="myoaspolicy">
           <OASResource>oas://my-spec.yaml</OASResource>
        </OASValidation>
        """
      And a proxy "products" with base path "/v1" that runs "myoaspolicy" on the request
      When I deploy the inline bundle to "test"
      Then the deployment is refused
      And the deployment error mentions "ResourceCompileFailed"

    @assumed
    # Assumed: the page does not say how a $ref to another file is handled; this gateway never fetches remote documents and refuses the specification
    Scenario: ResourceCompileFailed: a $ref outside the document is refused
      Given the resource file "oas/my-spec.yaml":
        """
        openapi: 3.0.0
        info: {title: Pets, version: '1.0'}
        paths:
          /pets:
            post:
              requestBody:
                content:
                  application/json:
                    schema:
                      $ref: 'https://example.com/schemas/pet.json'
              responses:
                '200': {description: Created}
        """
      And this policy XML:
        """
        <OASValidation name="myoaspolicy">
           <OASResource>oas://my-spec.yaml</OASResource>
        </OASValidation>
        """
      And a proxy "pets" with base path "/v1" that runs "myoaspolicy" on the request
      When I deploy the inline bundle to "test"
      Then the deployment is refused
      And the deployment error mentions "ResourceCompileFailed"

    @gateway-only
    Scenario: migrate-check lists the policy with every documented option as supported
      Given the resource file "oas/my-spec.yaml":
        """
        openapi: 3.0.0
        info: {title: Pets, version: '1.0'}
        paths: {}
        """
      And this policy XML:
        """
        <OASValidation continueOnError="false" enabled="true" name="OpenAPI-Spec-Validation-1">
            <DisplayName>OpenAPI Spec Validation-1</DisplayName>
            <Properties/>
            <OASResource>oas://my-spec.yaml</OASResource>
            <Options>
                <ValidateMessageBody>true</ValidateMessageBody>
                <AllowUnspecifiedParameters>
                    <Header>false</Header>
                    <Query>false</Query>
                    <Cookie>false</Cookie>
                </AllowUnspecifiedParameters>
            </Options>
            <Source>request</Source>
        </OASValidation>
        """
      And a proxy "pets" with base path "/v1" that runs "OpenAPI-Spec-Validation-1" on the request
      When I run migrate-check on the inline bundle
      Then the migration report lists "OpenAPI-Spec-Validation-1" as "supported"
      And the migrate-check exit code is 0
