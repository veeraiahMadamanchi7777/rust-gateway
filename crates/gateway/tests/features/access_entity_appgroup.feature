Feature: AccessEntity finds AppGroups and AppGroup apps
  The appgroupname entity type and the appgroupname secondary identifier of
  the page's "Supported entity types and identifiers" table.

  Background:
    Given an API product "basic" for the proxy "groups"
    When I call the management API POST /appgroups with body:
      """
      {"name": "partners", "displayName": "Partner team"}
      """
    And I call the management API POST /appgroups/partners/apps with body:
      """
      {"name": "dashboard", "apiProducts": ["basic"]}
      """
    And the management API JSON at "credentials[0].consumerKey" is kept as "key"
    And the management API JSON at "appId" is kept as "appid"
    Given this policy XML:
      """
      <AssignMessage name="AM-Profile">
        <IgnoreUnresolvedVariables>true</IgnoreUnresolvedVariables>
        <Set>
          <Payload contentType="text/plain">{AccessEntity.GetGroup}{AccessEntity.GetApp}</Payload>
        </Set>
      </AssignMessage>
      """

  # Apigee: reference/policies/access-entity-policy#supported-entity-types-and-identifiers
  # Apigee: reference/policies/access-entity-policy#access-appgroups-entities-from-accessentity
  @assumed
  # Assumed: the page shows no AppGroup profile; it is rooted at <AppGroup> with the
  # REST resource's fields, as the other profiles are.
  Scenario: The AppGroup is found by its name
    Given this policy XML:
      """
      <AccessEntity name="GetGroup">
        <EntityType value="appgroupname"/>
        <EntityIdentifier ref="request.queryparam.group" type="appgroupname"/>
      </AccessEntity>
      """
    And a proxy "groups" with base path "/groups" that runs "GetGroup" on the request and "AM-Profile" on the response
    And the inline bundle is deployed to "test"
    When I send GET /groups?group=partners
    Then the response status is 200
    And the response body contains '<AppGroup name="partners">'
    And the response body contains "<DisplayName>Partner team</DisplayName>"

  # Apigee: reference/policies/access-entity-policy#supported-entity-types-and-identifiers
  @assumed
  # Assumed: the profile shape, as above.
  Scenario: The AppGroup is found from the key of one of its apps
    Given this policy XML:
      """
      <AccessEntity name="GetGroup">
        <EntityType value="appgroupname"/>
        <EntityIdentifier ref="request.queryparam.apikey" type="consumerkey"/>
      </AccessEntity>
      """
    And a proxy "groups" with base path "/groups" that runs "GetGroup" on the request and "AM-Profile" on the response
    And the inline bundle is deployed to "test"
    When I send GET /groups?apikey=${key}
    Then the response body contains '<AppGroup name="partners">'

  # Apigee: reference/policies/access-entity-policy#supported-entity-types-and-identifiers
  @assumed
  # Assumed: the profile shape, as above.
  Scenario: The AppGroup is found from the id of one of its apps
    Given this policy XML:
      """
      <AccessEntity name="GetGroup">
        <EntityType value="appgroupname"/>
        <EntityIdentifier ref="request.queryparam.id" type="appid"/>
      </AccessEntity>
      """
    And a proxy "groups" with base path "/groups" that runs "GetGroup" on the request and "AM-Profile" on the response
    And the inline bundle is deployed to "test"
    When I send GET /groups?id=${appid}
    Then the response body contains '<AppGroup name="partners">'

  # Apigee: reference/policies/access-entity-policy#supported-entity-types-and-identifiers
  Scenario: An AppGroup app is found by its name and its AppGroup
    Given this policy XML:
      """
      <AccessEntity name="GetApp">
        <EntityType value="app"/>
        <EntityIdentifier ref="request.queryparam.app" type="appname"/>
        <SecondaryIdentifier ref="request.queryparam.group" type="appgroupname"/>
      </AccessEntity>
      """
    And a proxy "groups" with base path "/groups" that runs "GetApp" on the request and "AM-Profile" on the response
    And the inline bundle is deployed to "test"
    When I send GET /groups?app=dashboard&group=partners
    Then the response body contains '<App name="dashboard">'
    When I send GET /groups?app=dashboard&group=others
    Then the response body is ""
