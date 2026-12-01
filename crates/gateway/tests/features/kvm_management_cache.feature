# KeyValueMapOperations caches what it reads for ExpiryTimeInSecs. Apigee
# says a policy may go on serving a cached value for a few minutes after
# the entry is changed through the API
# (reference/apis/apigee/rest/v1/organizations.environments.keyvaluemaps.entries/delete,
# relative to docs.cloud.google.com/apigee/docs/). This gateway drops the
# cached values of a map when the management API writes to it.
@assumed
# Assumed: Apigee allows a stale read for a few minutes; serving the new value at once is this gateway's choice
Feature: Key value map entries written through the management API reach the policy at once

  Background:
    Given this policy XML:
      """
      <?xml version="1.0" encoding="UTF-8" standalone="yes"?>
      <KeyValueMapOperations name="KVM-Greeting" mapIdentifier="settings">
        <Scope>environment</Scope>
        <ExpiryTimeInSecs>300</ExpiryTimeInSecs>
        <Get assignTo="greeting">
          <Key><Parameter>greeting</Parameter></Key>
        </Get>
      </KeyValueMapOperations>
      """
    And this policy XML:
      """
      <?xml version="1.0" encoding="UTF-8" standalone="yes"?>
      <AssignMessage name="AM-Greeting">
        <Set><Headers><Header name="x-greeting">{greeting}</Header></Headers></Set>
        <IgnoreUnresolvedVariables>true</IgnoreUnresolvedVariables>
        <AssignTo createNew="false" transport="http" type="request"/>
      </AssignMessage>
      """
    And a proxy "greeter" with base path "/greet" that runs "KVM-Greeting, AM-Greeting" on the request
    And the inline bundle is deployed to "test"
    When I call the management API POST /environments/test/keyvaluemaps with body:
      """
      {"name": "settings", "encrypted": true}
      """
    And I call the management API POST /environments/test/keyvaluemaps/settings/entries with body:
      """
      {"name": "greeting", "value": "hello"}
      """
    And I send GET /greet
    Then the backend received a request with header "x-greeting" equal to "hello"

  Scenario: An updated entry is read on the next request
    When I call the management API PUT /environments/test/keyvaluemaps/settings/entries/greeting with body:
      """
      {"name": "greeting", "value": "good day"}
      """
    And I send GET /greet
    Then the backend received a request with header "x-greeting" equal to "good day"

  Scenario: A deleted entry is no longer read
    When I call the management API DELETE /environments/test/keyvaluemaps/settings/entries/greeting
    And I send GET /greet
    Then the backend received a request with header "x-greeting" equal to ""

  Scenario: The entries of a deleted map are no longer read
    When I call the management API DELETE /environments/test/keyvaluemaps/settings
    And I send GET /greet
    Then the backend received a request with header "x-greeting" equal to ""
