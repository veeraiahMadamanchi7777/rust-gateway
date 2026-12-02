Feature: AssignVariable reads a property set with PropertySetRef
  A property set is a resource file of type properties, scoped to the
  API proxy revision or the environment. PropertySetRef names a property
  set and a key as name.key, with flow variables and literal text mixed.

  Background:
    Given this policy XML:
      """
      <AssignMessage async="false" continueOnError="false" enabled="true" name="assignMessage">
        <DisplayName>Assign Message - 1</DisplayName>
        <Properties/>
        <AssignVariable>
          <Name>request.header.x-rule</Name>
          <PropertySetRef>{request.header.propset_name}.{request.header.propset_key}</PropertySetRef>
        </AssignVariable>
      </AssignMessage>
      """
    And a proxy "propset" with base path "/propset" that runs "assignMessage" on the request

  # Apigee: reference/policies/assign-message-policy#propertysetref (Example 1)
  # Apigee: api-platform/cache/property-sets (Java properties syntax, # and ! comments)
  Scenario: The property set name and key come from request headers
    Given the resource file "properties/routingrules.properties":
      """
      # routing rules
      ! another comment
      rule1=north
      rule2 = south
      """
    And the inline bundle is deployed to "test"
    When I send GET /propset/x with headers:
      | propset_name | routingrules |
      | propset_key  | rule2        |
    Then the backend received a request with header "x-rule" equal to "south"

  # Apigee: api-platform/cache/property-sets (environment scope)
  Scenario: A property set stored in the environment is read
    When I call the management API POST /environments/test/resourcefiles?type=properties&name=envset.properties with the text:
      """
      log-level=debug
      """
    Given the inline bundle is deployed to "test"
    When I send GET /propset/x with headers:
      | propset_name | envset    |
      | propset_key  | log-level |
    Then the backend received a request with header "x-rule" equal to "debug"

  # Apigee: reference/policies/assign-message-policy#assignvariable
  # (precedence: ResourceURL, Template, Ref, Value, PropertySetRef)
  Scenario: Value takes precedence over PropertySetRef
    Given this policy XML:
      """
      <AssignMessage name="AM-Both">
        <AssignVariable>
          <Name>request.header.x-rule</Name>
          <Value>literal</Value>
          <PropertySetRef>routingrules.rule1</PropertySetRef>
        </AssignVariable>
      </AssignMessage>
      """
    And the resource file "properties/routingrules.properties":
      """
      rule1=north
      """
    And a proxy "both" with base path "/both" that runs "AM-Both" on the request
    And the inline bundle is deployed to "test"
    When I send GET /both/x
    Then the backend received a request with header "x-rule" equal to "literal"

  # Apigee: reference/policies/assign-message-policy#propertysetref
  @assumed
  # Assumed: the page does not say what happens when the key is not in the set; treated like an unresolved <Ref>, so nothing is assigned when unresolved variables are ignored
  Scenario: A missing key assigns nothing when unresolved variables are ignored
    Given this policy XML:
      """
      <AssignMessage name="AM-Missing">
        <IgnoreUnresolvedVariables>true</IgnoreUnresolvedVariables>
        <AssignVariable>
          <Name>request.header.x-rule</Name>
          <PropertySetRef>routingrules.nokey</PropertySetRef>
        </AssignVariable>
      </AssignMessage>
      """
    And the resource file "properties/routingrules.properties":
      """
      rule1=north
      """
    And a proxy "miss" with base path "/miss" that runs "AM-Missing" on the request
    And the inline bundle is deployed to "test"
    When I send GET /miss/x
    Then the response status is 200
    And the backend received a request without the header "x-rule"
