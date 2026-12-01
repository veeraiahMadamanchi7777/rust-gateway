Feature: Paging key value map entries and environment groups with page tokens
  `pageSize` and `pageToken` in, `nextPageToken` out; no `nextPageToken`
  on the last page.

  Rule: Key value map entries

    Background:
      When I call the management API POST /environments/test/keyvaluemaps with body:
        """
        {"name": "settings", "encrypted": true}
        """
      And I call the management API POST /environments/test/keyvaluemaps/settings/entries with body:
        """
        {"name": "alpha", "value": "1"}
        """
      And I call the management API POST /environments/test/keyvaluemaps/settings/entries with body:
        """
        {"name": "bravo", "value": "2"}
        """
      And I call the management API POST /environments/test/keyvaluemaps/settings/entries with body:
        """
        {"name": "charlie", "value": "3"}
        """

    # Apigee: reference/apis/apigee/rest/v1/organizations.environments.keyvaluemaps.entries/list#query-parameters
    # Apigee: reference/apis/apigee/rest/v1/ListKeyValueEntriesResponse
    Scenario: pageSize limits the entries and nextPageToken fetches the next page
      When I call the management API GET /environments/test/keyvaluemaps/settings/entries?pageSize=2
      Then the management API status is 200
      And the management API JSON at "keyValueEntries" has 2 items
      And the management API JSON at "keyValueEntries[0].name" is "alpha"
      And the management API JSON at "keyValueEntries[1].name" is "bravo"
      And the management API JSON at "nextPageToken" is kept as "next"
      When I call the management API GET /environments/test/keyvaluemaps/settings/entries?pageSize=2&pageToken=${next}
      Then the management API JSON at "keyValueEntries" has 1 items
      And the management API JSON at "keyValueEntries[0].name" is "charlie"
      And the management API JSON at "nextPageToken" is "null"

    # Apigee: reference/apis/apigee/rest/v1/organizations.environments.keyvaluemaps.entries/list#query-parameters
    # Apigee: reference/apis/apigee/rest/v1/ListKeyValueEntriesResponse
    Scenario: Without pageSize every entry fits one page, which has no nextPageToken
      When I call the management API GET /environments/test/keyvaluemaps/settings/entries
      Then the management API JSON at "keyValueEntries" has 3 items
      And the management API JSON at "nextPageToken" is "null"

    @assumed
    # Assumed: a pageToken "must be a valid key value entry returned from a previous call" (documented); the status of one that is not is not given, 400
    # Apigee: reference/apis/apigee/rest/v1/organizations.environments.keyvaluemaps.entries/list#query-parameters
    Scenario: A page token that names no entry is refused
      When I call the management API GET /environments/test/keyvaluemaps/settings/entries?pageToken=zulu
      Then the management API status is 400

  Rule: Environment groups

    Background:
      When I call the management API POST /envgroups with body:
        """
        {"name": "group-b", "hostnames": ["b.example.com"]}
        """
      And I call the management API POST /envgroups with body:
        """
        {"name": "group-c", "hostnames": ["c.example.com"]}
        """

    # Apigee: reference/apis/apigee/rest/v1/organizations.envgroups/list#query-parameters
    # Apigee: reference/apis/apigee/rest/v1/organizations.envgroups/list#response-body
    Scenario: pageSize limits the groups and nextPageToken fetches the next page
      When I call the management API GET /envgroups?pageSize=2
      Then the management API status is 200
      And the management API JSON at "environmentGroups" has 2 items
      And the management API JSON at "environmentGroups[0].name" is "default"
      And the management API JSON at "environmentGroups[1].name" is "group-b"
      And the management API JSON at "nextPageToken" is kept as "next"
      When I call the management API GET /envgroups?pageSize=2&pageToken=${next}
      Then the management API JSON at "environmentGroups" has 1 items
      And the management API JSON at "environmentGroups[0].name" is "group-c"
      And the management API JSON at "nextPageToken" is "null"

    # Apigee: reference/apis/apigee/rest/v1/organizations.envgroups/list#query-parameters
    Scenario: The page size defaults to 25
      When I call the management API GET /envgroups
      Then the management API JSON at "environmentGroups" has 3 items
      And the management API JSON at "nextPageToken" is "null"

    @assumed
    # Assumed: a page token comes from a previous call (documented); the status of one that does not is not given, 400
    Scenario: A page token that was not given out is refused
      When I call the management API GET /envgroups?pageToken=zulu
      Then the management API status is 400
