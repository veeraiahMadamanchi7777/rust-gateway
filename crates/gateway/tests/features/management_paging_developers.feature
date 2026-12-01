Feature: Paging and expanding developers and their apps
  `GET developers` and `GET developers/{d}/apps` take `startKey` and
  `count`, and `expand`. Developers are listed by email and apps by name,
  so a page is predictable.

  Background:
    Given a developer "alice@example.com"
    And a developer "bob@example.com"
    And a developer "carol@example.com"
    And an API product "weather" for the proxy "weather"
    And an app "app-a" of developer "alice@example.com" with the API product "weather"
    And an app "app-b" of developer "alice@example.com" with the API product "weather"
    And an app "app-c" of developer "alice@example.com" with the API product "weather"

  # Apigee: reference/apis/apigee/rest/v1/organizations.developers/list#query-parameters
  Scenario: startKey and count page the developers, starting at the developer named
    When I call the management API GET /developers?startKey=bob@example.com&count=1
    Then the management API status is 200
    And the management API JSON at "developer" has 1 items
    And the management API JSON at "developer[0].email" is "bob@example.com"

  # Apigee: reference/apis/apigee/rest/v1/organizations.developers/list#query-parameters
  Scenario: count alone limits the developers
    When I call the management API GET /developers?count=2
    Then the management API JSON at "developer" has 2 items
    And the management API JSON at "developer[1].email" is "bob@example.com"

  @assumed
  # Assumed: startKey "must be used in conjunction with count" (documented); the status without it is not given, 400
  # Apigee: reference/apis/apigee/rest/v1/organizations.developers/list#query-parameters
  Scenario: startKey without count is refused for developers
    When I call the management API GET /developers?startKey=bob@example.com
    Then the management API status is 400

  @assumed
  # Assumed: expand "is not valid if you use count or startKey" (documented); the status is not given, 400
  # Apigee: reference/apis/apigee/rest/v1/organizations.developers/list#query-parameters
  Scenario: expand with count is refused for developers
    When I call the management API GET /developers?expand=true&count=2
    Then the management API status is 400

  @assumed
  # Assumed: the page does not say what an unexpanded developer holds; its email only, as Apigee answers
  # Apigee: reference/apis/apigee/rest/v1/organizations.developers/list#query-parameters
  Scenario: Without expand a developer is listed by email; expand gives the whole developer
    When I call the management API GET /developers
    Then the management API JSON at "developer" has 3 items
    And the management API JSON at "developer[0].email" is "alice@example.com"
    And the management API JSON at "developer[0].developerId" is "null"
    When I call the management API GET /developers?expand=true
    Then the management API JSON at "developer[0].email" is "alice@example.com"
    And the management API JSON at "developer[0].status" is "active"
    And the management API JSON at "developer[0].createdAt" is a string of digits

  # Apigee: reference/apis/apigee/rest/v1/organizations.developers/list#query-parameters
  Scenario: ids lists only the developers named by id
    When I call the management API GET /developers/carol@example.com
    And the management API JSON at "developerId" is kept as "carol"
    And I call the management API GET /developers?ids=${carol}&expand=true
    Then the management API JSON at "developer" has 1 items
    And the management API JSON at "developer[0].email" is "carol@example.com"

  # Apigee: reference/apis/apigee/rest/v1/organizations.developers/list#query-parameters
  Scenario: app lists only the developer of that app
    When I call the management API GET /developers?app=app-b
    Then the management API JSON at "developer" has 1 items
    And the management API JSON at "developer[0].email" is "alice@example.com"

  # Apigee: reference/apis/apigee/rest/v1/organizations.developers.apps/list#query-parameters
  Scenario: startKey and count page a developer's apps by name
    When I call the management API GET /developers/alice@example.com/apps/app-b
    And the management API JSON at "appId" is kept as "app-b.appId"
    And I call the management API GET /developers/alice@example.com/apps/app-c
    And the management API JSON at "appId" is kept as "app-c.appId"
    And I call the management API GET /developers/alice@example.com/apps?startKey=app-b&count=2&expand=false
    Then the management API status is 200
    And the management API JSON at "app" has 2 items
    And the management API JSON at "app[0].appId" is "${app-b.appId}"
    And the management API JSON at "app[1].appId" is "${app-c.appId}"

  @assumed
  # Assumed: the page does not say what an unexpanded app holds; its appId only, as Apigee answers
  # Apigee: reference/apis/apigee/rest/v1/organizations.developers.apps/list#query-parameters
  Scenario: Without expand an app is listed by appId; expand gives the app with its credentials
    When I call the management API GET /developers/alice@example.com/apps
    Then the management API JSON at "app" has 3 items
    And the management API JSON at "app[0].name" is "null"
    When I call the management API GET /developers/alice@example.com/apps?expand=true
    Then the management API JSON at "app[0].name" is "app-a"
    And the management API JSON at "app[0].credentials[0].consumerKey" is "${app-a.key}"

  @assumed
  # Assumed: the page does not say what shallowExpand leaves out; the credentials here
  # Apigee: reference/apis/apigee/rest/v1/organizations.developers.apps/list#query-parameters
  Scenario: shallowExpand gives the apps without their credentials
    When I call the management API GET /developers/alice@example.com/apps?shallowExpand=true
    Then the management API JSON at "app[0].name" is "app-a"
    And the management API JSON at "app[0].credentials" is "null"

  @assumed
  # Assumed: the documented rules for startKey without count and expand with count, as for developers; 400
  # Apigee: reference/apis/apigee/rest/v1/organizations.developers.apps/list#query-parameters
  Scenario: startKey without count, or expand with count, is refused for apps
    When I call the management API GET /developers/alice@example.com/apps?startKey=app-b
    Then the management API status is 400
    When I call the management API GET /developers/alice@example.com/apps?expand=true&count=1
    Then the management API status is 400
