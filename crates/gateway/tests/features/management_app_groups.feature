Feature: AppGroups through the management API
  `appgroups`: create, get, list, update (and `action=active|inactive`),
  delete. Bodies are Apigee's `AppGroup`.

  # Apigee: reference/apis/apigee/rest/v1/organizations.appgroups/create
  # Apigee: reference/apis/apigee/rest/v1/organizations.appgroups#AppGroup
  Scenario: Creating an AppGroup returns it, active, with its id and times
    When I call the management API POST /appgroups with body:
      """
      {"name": "partners", "displayName": "Partners", "channelId": "store-1", "email": "team@example.com",
       "attributes": [{"name": "tier", "value": "gold"}]}
      """
    Then the management API status is 200
    And the management API JSON at "name" is "partners"
    And the management API JSON at "status" is "active"
    And the management API JSON at "organization" is "acme"
    And the management API JSON at "appGroupId" is kept as "id"
    And the management API JSON at "createdAt" is a string of digits
    When I call the management API GET /appgroups/partners
    Then the management API JSON at "displayName" is "Partners"
    And the management API JSON at "attributes[0].value" is "gold"

  @assumed
  # Assumed: the name characters A-Z0-9._-$ % are documented, the status of others is not; 400
  # Apigee: reference/apis/apigee/rest/v1/organizations.appgroups#AppGroup
  Scenario: An AppGroup name outside the documented characters is refused
    When I call the management API POST /appgroups with body:
      """
      {"name": "bad/name"}
      """
    Then the management API status is 400

  # Apigee: reference/apis/apigee/rest/v1/organizations.appgroups/list
  Scenario: AppGroups are listed with their total, paged and filtered by status
    When I call the management API POST /appgroups with body:
      """
      {"name": "alpha"}
      """
    And I call the management API POST /appgroups with body:
      """
      {"name": "bravo"}
      """
    And I call the management API PUT /appgroups/bravo?action=inactive
    And I call the management API GET /appgroups
    Then the management API JSON at "appGroups" has 2 items
    And the management API JSON at "totalSize" is "2"
    When I call the management API GET /appgroups?pageSize=1
    Then the management API JSON at "appGroups[0].name" is "alpha"
    And the management API JSON at "nextPageToken" is kept as "next"
    When I call the management API GET /appgroups?pageSize=1&pageToken=${next}
    Then the management API JSON at "appGroups[0].name" is "bravo"
    When I call the management API GET /appgroups?filter=status=inactive
    Then the management API JSON at "appGroups" has 1 items
    And the management API JSON at "appGroups[0].name" is "bravo"

  # Apigee: reference/apis/apigee/rest/v1/organizations.appgroups/update
  Scenario: update replaces the AppGroup, and action changes its status
    When I call the management API POST /appgroups with body:
      """
      {"name": "partners", "displayName": "Partners", "attributes": [{"name": "tier", "value": "gold"}]}
      """
    And I call the management API PUT /appgroups/partners with body:
      """
      {"name": "partners", "displayName": "Our partners"}
      """
    Then the management API status is 200
    And the management API JSON at "displayName" is "Our partners"
    And the management API JSON at "attributes" has 0 items
    And the management API JSON at "status" is "active"
    When I call the management API PUT /appgroups/partners?action=inactive
    Then the management API JSON at "status" is "inactive"

  # Apigee: reference/apis/apigee/rest/v1/organizations.appgroups/delete
  Scenario: Deleting an AppGroup returns it, and it is gone
    When I call the management API POST /appgroups with body:
      """
      {"name": "partners"}
      """
    And I call the management API DELETE /appgroups/partners
    Then the management API status is 200
    And the management API JSON at "name" is "partners"
    When I call the management API GET /appgroups/partners
    Then the management API status is 404
