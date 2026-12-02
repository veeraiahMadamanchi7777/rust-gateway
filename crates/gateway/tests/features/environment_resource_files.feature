Feature: Policies read resource files stored in the environment
  A resource named by a policy is resolved from the most specific scope
  to the most general: the API proxy revision first, then the
  environment it is deployed to.

  Background:
    Given this policy XML:
      """
      <Javascript name="JS-Env" timeLimit="200">
        <ResourceURL>jsc://set-header.js</ResourceURL>
      </Javascript>
      """
    And a proxy "envres" with base path "/envres" that runs "JS-Env" on the request

  # Apigee: api-platform/develop/resource-files#resourcenameresolution
  Scenario: A script stored only in the environment is used by a deployed proxy
    When I call the management API POST /environments/test/resourcefiles?type=jsc&name=set-header.js with the text:
      """
      context.setVariable("request.header.x-from", "environment");
      """
    Given the inline bundle is deployed to "test"
    When I send GET /envres/x
    Then the backend received a request with header "x-from" equal to "environment"

  # Apigee: api-platform/develop/resource-files#resourcenameresolution
  Scenario: The proxy's own resource wins over the environment's
    Given the resource file "jsc/set-header.js":
      """
      context.setVariable("request.header.x-from", "proxy");
      """
    When I call the management API POST /environments/test/resourcefiles?type=jsc&name=set-header.js with the text:
      """
      context.setVariable("request.header.x-from", "environment");
      """
    Given the inline bundle is deployed to "test"
    When I send GET /envres/x
    Then the backend received a request with header "x-from" equal to "proxy"

  # Apigee: api-platform/develop/resource-files#resourcenameresolution
  Scenario: An environment resource updated after the deployment is used from then on
    When I call the management API POST /environments/test/resourcefiles?type=jsc&name=set-header.js with the text:
      """
      context.setVariable("request.header.x-from", "first");
      """
    Given the inline bundle is deployed to "test"
    When I call the management API PUT /environments/test/resourcefiles/jsc/set-header.js with the text:
      """
      context.setVariable("request.header.x-from", "second");
      """
    When I send GET /envres/x
    Then the backend received a request with header "x-from" equal to "second"
