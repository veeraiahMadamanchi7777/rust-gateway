# Kong `request-transformer` becomes AssignMessage policies on the
# request. Fields and defaults: kong/plugins/request-transformer/schema.lua;
# what each operation does: kong/plugins/request-transformer/access.lua
# (Kong/kong); the order and the templates:
# app/_includes/plugins/request-response-transformer/transformation-order.md
# and templates.md (Kong/developer.konghq.com).
Feature: import kong translates request-transformer

  # Kong: app/_includes/plugins/request-response-transformer/transformation-order.md (remove, rename, replace, add, append)
  # Kong: kong/plugins/request-transformer/access.lua (replace changes a header the call has; add sets one it does not have; append adds a value)
  # Apigee: reference/policies/assign-message-policy
  @jump-kong-request-transformer
  Scenario: Headers are removed, renamed, replaced, added and appended as Kong does
    Given this Kong export:
      """
      _format_version: "3.0"
      services:
      - name: orders
        url: https://orders.internal.example.com
        routes:
        - {name: orders-route, paths: [/orders]}
        plugins:
        - name: request-transformer
          config:
            remove: {headers: [X-Internal]}
            rename: {headers: ["X-Old:X-New"]}
            replace: {headers: ["X-Mode:strict", "X-Absent:never"]}
            add: {headers: ["X-Added:yes", "X-Kept:overwritten"]}
            append: {headers: ["X-Tag:kong"]}
      """
    When I import it
    Then the import exit code is 0
    And the import report lists "plugin request-transformer (service orders)" as "translated"
    And every imported bundle passes migrate-check
    When I deploy the import to "test"
    And I send GET /orders/1 with headers:
      | name       | value  |
      | X-Internal | secret |
      | X-Old      | moved  |
      | X-Mode     | loose  |
      | X-Kept     | mine   |
      | X-Tag      | client |
    Then the response status is 200
    And the backend received a request without the header "X-Internal"
    And the backend received a request without the header "X-Old"
    And the backend received a request with header "X-New" equal to "moved"
    And the backend received a request with header "X-Mode" equal to "strict"
    And the backend received a request without the header "X-Absent"
    And the backend received a request with header "X-Added" equal to "yes"
    And the backend received a request with header "X-Kept" equal to "mine"
    And the backend received a request with header "X-Tag" having the values "client, kong"

  # Kong: kong/plugins/request-transformer/access.lua (transform_querystrings: the same operations on the query string)
  @jump-kong-request-transformer
  Scenario: Query parameters are removed, replaced and added
    Given this Kong export:
      """
      _format_version: "3.0"
      services:
      - name: orders
        url: https://orders.internal.example.com
        routes:
        - {name: orders-route, paths: [/orders]}
        plugins:
        - name: request-transformer
          config:
            remove: {querystring: [debug]}
            replace: {querystring: ["page:1"]}
            add: {querystring: ["source:kong"]}
      """
    When I import it
    Then the import report lists "plugin request-transformer (service orders)" as "translated"
    And every imported bundle passes migrate-check
    When I deploy the import to "test"
    And I send GET /orders/1?debug=true&page=7
    Then the backend received a request without the query parameter "debug"
    And the backend received a request with query parameter "page" equal to "1"
    And the backend received a request with query parameter "source" equal to "kong"

  # Kong: app/_includes/plugins/request-response-transformer/templates.md ($(headers["NAME"]) and $(query_params.NAME) read the call's headers and query parameters)
  @jump-kong-request-transformer
  Scenario: A template reading a header or a query parameter becomes a message template
    Given this Kong export:
      """
      _format_version: "3.0"
      services:
      - name: orders
        url: https://orders.internal.example.com
        routes:
        - {name: orders-route, paths: [/orders]}
        plugins:
        - name: request-transformer
          config:
            add:
              headers: ['X-Tenant-Copy:tenant-$(headers["X-Tenant"])', "X-User:$(query_params.user)"]
      """
    When I import it
    Then the import report lists "plugin request-transformer (service orders)" as "translated"
    And every imported bundle passes migrate-check
    When I deploy the import to "test"
    And I send GET /orders/1?user=ada with headers:
      | name     | value |
      | X-Tenant | acme  |
    Then the backend received a request with header "X-Tenant-Copy" equal to "tenant-acme"
    And the backend received a request with header "X-User" equal to "ada"

  # Kong: kong/plugins/request-transformer/schema.lua (http_method: the method sent upstream)
  @jump-kong-request-transformer
  Scenario: The method sent upstream is changed
    Given this Kong export:
      """
      _format_version: "3.0"
      services:
      - name: orders
        url: https://orders.internal.example.com
        routes:
        - {name: orders-route, paths: [/orders]}
        plugins:
        - {name: request-transformer, config: {http_method: POST}}
      """
    When I import it
    Then the import report lists "plugin request-transformer (service orders)" as "translated"
    When I deploy the import to "test"
    And I send GET /orders/1
    Then the backend received a POST request

  # Kong: app/_includes/plugins/request-response-transformer/templates.md ("The content of the placeholder `$(...)` is evaluated as a Lua expression")
  @jump-kong-request-transformer
  Scenario: Supabase's placeholders, Lua templates, body changes and a new path are not translated
    Given this Kong export:
      """
      _format_version: "2.1"
      services:
      - name: auth
        url: http://auth.internal.example.com:9999/
        routes:
        - {name: auth-route, paths: [/auth/v1/]}
        plugins:
        - name: request-transformer
          config:
            add: {headers: ["Authorization: $LUA_AUTH_EXPR"]}
      - name: lua
        url: http://lua.internal.example.com/
        routes:
        - {name: lua-route, paths: [/lua]}
        plugins:
        - name: request-transformer
          config:
            add: {headers: ['X-Who:$(uri_captures["user"] or "unknown")']}
      - name: body
        url: http://body.internal.example.com/
        routes:
        - {name: body-route, paths: [/body]}
        plugins:
        - name: request-transformer
          config:
            add: {body: ["source:kong"]}
      - name: path
        url: http://path.internal.example.com/
        routes:
        - {name: path-route, paths: [/path]}
        plugins:
        - name: request-transformer
          config:
            replace: {uri: /v2/items}
      """
    When I import it
    Then the import exit code is 1
    And the import report lists "plugin request-transformer (service auth)" as "not translated"
    And the import report mentions "`$LUA_AUTH_EXPR` is a placeholder"
    And the import report lists "plugin request-transformer (service lua)" as "not translated"
    And the import report mentions "is Lua"
    And the import report lists "plugin request-transformer (service body)" as "not translated"
    And the import report mentions "`add.body`"
    And the import report lists "plugin request-transformer (service path)" as "not translated"
    And the import report mentions "`replace.uri`"
    And every imported bundle passes migrate-check
