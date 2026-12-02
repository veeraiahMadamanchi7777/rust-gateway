Feature: OASValidation sets the documented fault variables
  When the policy rejects a message it raises steps.oasvalidation.Failed
  and sets fault.category, fault.subcategory, fault.reason and
  OASValidation.{policy_name}.failed, which fault rules can read.

  Background:
    Given the resource file "oas/my-spec1.yaml":
      """
      openapi: 3.0.0
      info: {title: Persons, version: '1.0'}
      paths:
        /persons/{id}:
          get:
            responses:
              '200': {description: A person}
      """
    And this policy XML:
      """
      <OASValidation name="OAS-1">
         <OASResource>oas://my-spec1.yaml</OASResource>
         <Source>request</Source>
      </OASValidation>
      """

  # Apigee: reference/policies/oas-validation-policy#fault-variables
  Rule: A fault rule sees the fault variables of a rejected request

    Background:
      Given this policy XML:
        """
        <AssignMessage name="AM-Fault-Variables">
          <Set>
            <Headers>
              <Header name="X-Fault-Category">{fault.category}</Header>
              <Header name="X-Fault-Subcategory">{fault.subcategory}</Header>
              <Header name="X-Policy-Failed">{OASValidation.OAS-1.failed}</Header>
              <Header name="X-Fault-Name">{fault.name}</Header>
            </Headers>
          </Set>
          <AssignTo createNew="false" transport="http" type="response"/>
        </AssignMessage>
        """
      And a proxy "persons" with base path "/v1" that runs "OAS-1" on the request
      And this proxy endpoint XML:
        """
        <ProxyEndpoint name="default">
          <FaultRules>
            <FaultRule name="oas-failed">
              <Step><Name>AM-Fault-Variables</Name></Step>
              <Condition>fault.name = "Failed"</Condition>
            </FaultRule>
          </FaultRules>
          <PreFlow name="PreFlow">
            <Request>
              <Step><Name>OAS-1</Name></Step>
            </Request>
          </PreFlow>
          <HTTPProxyConnection><BasePath>/v1</BasePath></HTTPProxyConnection>
          <RouteRule name="default"><TargetEndpoint>default</TargetEndpoint></RouteRule>
        </ProxyEndpoint>
        """
      And the inline bundle is deployed to "test"

    Scenario: fault.category, fault.subcategory, fault.name and OASValidation.OAS-1.failed are set
      When I send POST /v1/persons/13
      Then the response status is 400
      And the response header "X-Fault-Category" is "Step"
      And the response header "X-Fault-Subcategory" is "OASValidationFailure"
      And the response header "X-Fault-Name" is "Failed"
      And the response header "X-Policy-Failed" is "true"

    Scenario: fault.reason holds the documented reason
      When I send POST /v1/persons/13
      Then the fault string is:
        """
        OASValidation OAS-1 with resource "oas://my-spec1.yaml": failed with reason: "[ERROR - POST operation not allowed on path '/persons/13'.: []]"
        """

  # Apigee: reference/policies/oas-validation-policy#validatemessagebody
  # "You can control whether flow execution continues following a validation error by setting the continueOnError attribute"
  Rule: With continueOnError true the flow continues after a validation error

    Scenario: The request reaches the backend with OASValidation.OAS-1.failed set
      Given this policy XML:
        """
        <OASValidation name="OAS-1" continueOnError="true">
           <OASResource>oas://my-spec1.yaml</OASResource>
           <Source>request</Source>
        </OASValidation>
        """
      And this policy XML:
        """
        <AssignMessage name="AM-Mark">
          <Set>
            <Headers>
              <Header name="X-OAS-Failed">{OASValidation.OAS-1.failed}</Header>
            </Headers>
          </Set>
        </AssignMessage>
        """
      And a proxy "persons" with base path "/v1" that runs "OAS-1, AM-Mark" on the request
      And the inline bundle is deployed to "test"
      When I send POST /v1/persons/13
      Then the response status is 200
      And the backend received a request with header "X-OAS-Failed" equal to "true"

  # Apigee: reference/policies/oas-validation-policy#runtime-errors
  Rule: Source errors

    Scenario: SourceMessageNotAvailable: a Source that names no message
      Given this policy XML:
        """
        <OASValidation name="OAS-1">
           <OASResource>oas://my-spec1.yaml</OASResource>
           <Source>myMessage</Source>
        </OASValidation>
        """
      And a proxy "persons" with base path "/v1" that runs "OAS-1" on the request
      And the inline bundle is deployed to "test"
      When I send GET /v1/persons/13
      Then the response status is 500
      And the fault code is "steps.oasvalidation.SourceMessageNotAvailable"

    Scenario: NonMessageVariable: a Source that names a variable that is not a message
      Given this policy XML:
        """
        <OASValidation name="OAS-1">
           <OASResource>oas://my-spec1.yaml</OASResource>
           <Source>request.verb</Source>
        </OASValidation>
        """
      And a proxy "persons" with base path "/v1" that runs "OAS-1" on the request
      And the inline bundle is deployed to "test"
      When I send GET /v1/persons/13
      Then the response status is 500
      And the fault code is "steps.oasvalidation.NonMessageVariable"

    Scenario: SourceMessageNotAvailable: the response named in the request flow
      Given this policy XML:
        """
        <OASValidation name="OAS-1">
           <OASResource>oas://my-spec1.yaml</OASResource>
           <Source>response</Source>
        </OASValidation>
        """
      And a proxy "persons" with base path "/v1" that runs "OAS-1" on the request
      And the inline bundle is deployed to "test"
      When I send GET /v1/persons/13
      Then the response status is 500
      And the fault code is "steps.oasvalidation.SourceMessageNotAvailable"

  # Apigee: reference/policies/oas-validation-policy#oasresource
  Rule: <OASResource> may be a message template resolved when the policy runs

    Scenario: The specification is chosen by a flow variable
      Given this policy XML:
        """
        <AssignMessage name="AM-Spec">
          <AssignVariable>
            <Name>oas.resource.url</Name>
            <Value>oas://my-spec1.yaml</Value>
          </AssignVariable>
        </AssignMessage>
        """
      And this policy XML:
        """
        <OASValidation name="OAS-1">
           <OASResource>{oas.resource.url}</OASResource>
        </OASValidation>
        """
      And a proxy "persons" with base path "/v1" that runs "AM-Spec, OAS-1" on the request
      And the inline bundle is deployed to "test"
      When I send GET /v1/persons/13
      Then the response status is 200
      When I send POST /v1/persons/13
      Then the response status is 400
      And the fault code is "steps.oasvalidation.Failed"
