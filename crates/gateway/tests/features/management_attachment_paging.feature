Feature: Paging the attachments of an environment group with page tokens
  `pageSize` and `pageToken` in, `nextPageToken` out; no `nextPageToken`
  on the last page, as the other lists that take page tokens.

  Background:
    When I call the management API POST /environments with body:
      """
      {"name": "prod"}
      """
    And I call the management API POST /environments with body:
      """
      {"name": "qa"}
      """
    And I call the management API POST /envgroups with body:
      """
      {"name": "shared", "hostnames": ["shared.example.com"]}
      """
    And I call the management API POST /envgroups/shared/attachments with body:
      """
      {"environment": "test"}
      """
    And I call the management API POST /envgroups/shared/attachments with body:
      """
      {"environment": "prod"}
      """
    And I call the management API POST /envgroups/shared/attachments with body:
      """
      {"environment": "qa"}
      """

  # Apigee: reference/apis/apigee/rest/v1/organizations.envgroups.attachments/list#query-parameters
  # Apigee: reference/apis/apigee/rest/v1/organizations.envgroups.attachments/list#response-body
  Scenario: pageSize limits the attachments and nextPageToken fetches the next page
    When I call the management API GET /envgroups/shared/attachments?pageSize=2
    Then the management API status is 200
    And the management API JSON at "environmentGroupAttachments" has 2 items
    And the management API JSON at "nextPageToken" is kept as "next"
    When I call the management API GET /envgroups/shared/attachments?pageSize=2&pageToken=${next}
    Then the management API JSON at "environmentGroupAttachments" has 1 items
    And the management API JSON at "nextPageToken" is "null"

  # Apigee: reference/apis/apigee/rest/v1/organizations.envgroups.attachments/list#query-parameters
  Scenario: Without pageSize the page size is 25, so every attachment fits one page
    When I call the management API GET /envgroups/shared/attachments
    Then the management API JSON at "environmentGroupAttachments" has 3 items
    And the management API JSON at "nextPageToken" is "null"

  @assumed
  # Assumed: a page token comes from a previous call (documented); the status of one that does not is not given, 400 as for environment groups
  Scenario: A page token that was not given out is refused
    When I call the management API GET /envgroups/shared/attachments?pageToken=zulu
    Then the management API status is 400
