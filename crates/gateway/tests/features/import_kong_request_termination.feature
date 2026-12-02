# Kong `request-termination` becomes a RaiseFault: every call in the
# plugin's scope is answered with the configured status and message, or
# raw body, and the upstream is not called. Fields and defaults:
# kong/plugins/request-termination/schema.lua and handler.lua (Kong/kong);
# behaviour: app/_kong_plugins/request-termination/index.md
# (Kong/developer.konghq.com).
Feature: import kong translates request-termination

  # Kong: app/_kong_plugins/request-termination/index.md ("every request within the configured scope will be immediately terminated with the configured status code and message")
  # Kong: kong/plugins/request-termination/handler.lua (the message is sent as the JSON object {"message": ...})
  # Kong: kong/pdk/response.lua (a table body is sent as JSON with "application/json; charset=utf-8")
  # Apigee: reference/policies/raise-fault-policy
  @jump-kong-request-termination
  Scenario: A blocked service answers with the status and message, as Supabase blocks its admin endpoints
    Given this Kong export:
      """
      _format_version: "2.1"
      services:
      - name: mcp-blocker
        url: http://studio.internal.example.com:3000/api/mcp
        routes:
        - {name: mcp-blocker-route, strip_path: true, paths: [/api/mcp]}
        plugins:
        - name: request-termination
          config:
            status_code: 403
            message: "Access is forbidden."
      """
    When I import it
    Then the import exit code is 0
    And the import report lists "plugin request-termination (service mcp-blocker)" as "translated"
    And every imported bundle passes migrate-check
    When I deploy the import to "test"
    And I send GET /api/mcp/tools
    Then the response status is 403
    And the response header "Content-Type" is "application/json; charset=utf-8"
    And the response body is:
      """
      {"message":"Access is forbidden."}
      """
    And the backend received 0 requests

  # Kong: kong/plugins/request-termination/schema.lua (status_code defaults to 503)
  # Kong: kong/plugins/request-termination/handler.lua (DEFAULT_RESPONSE: 503 "Service unavailable")
  @jump-kong-request-termination
  Scenario: With no configuration a route answers 503 with Kong's default message
    Given this Kong export:
      """
      _format_version: "3.0"
      services:
      - name: orders
        url: https://orders.internal.example.com
        routes:
        - name: orders-maintenance
          paths: [/orders/admin]
          plugins:
          - {name: request-termination}
        - {name: orders-route, paths: [/orders]}
      """
    When I import it
    Then the import report lists "plugin request-termination (route orders-maintenance)" as "translated"
    And every imported bundle passes migrate-check
    When I deploy the import to "test"
    And I send GET /orders/admin/stats
    Then the response status is 503
    And the response body is:
      """
      {"message":"Service unavailable"}
      """
    When I send GET /orders/1
    Then the response status is 200

  # Kong: kong/plugins/request-termination/schema.lua (body: "The raw response body to send"; content_type: "Content type of the raw response configured with `config.body`")
  @jump-kong-request-termination
  Scenario: A raw body is sent as written, with its content type
    Given this Kong export:
      """
      _format_version: "3.0"
      services:
      - name: orders
        url: https://orders.internal.example.com
        routes:
        - {name: orders-route, paths: [/orders]}
        plugins:
        - name: request-termination
          config:
            status_code: 410
            content_type: application/json
            body: '{"error": {"code": "gone", "see": "@support#team"}}'
      """
    When I import it
    Then the import report lists "plugin request-termination (service orders)" as "translated"
    And every imported bundle passes migrate-check
    When I deploy the import to "test"
    And I send GET /orders/1
    Then the response status is 410
    And the response header "Content-Type" is "application/json"
    And the response body is:
      """
      {"error": {"code": "gone", "see": "@support#team"}}
      """

  # Kong: kong/plugins/request-termination/handler.lua (trigger: "trigger set but not found, nothing to do"; looked for in the headers and the query string)
  @jump-kong-request-termination
  Scenario: With a trigger only calls carrying it, as a header or a query parameter, are terminated
    Given this Kong export:
      """
      _format_version: "3.0"
      services:
      - name: orders
        url: https://orders.internal.example.com
        routes:
        - {name: orders-route, paths: [/orders]}
        plugins:
        - name: request-termination
          config: {status_code: 418, message: "debug stop", trigger: X-Stop}
      """
    When I import it
    Then the import report lists "plugin request-termination (service orders)" as "translated"
    And every imported bundle passes migrate-check
    When I deploy the import to "test"
    And I send GET /orders/1
    Then the response status is 200
    When I send GET /orders/1 with headers:
      | name   | value |
      | X-Stop | yes   |
    Then the response status is 418
    When I send GET /orders/1?X-Stop=1
    Then the response status is 418
    And the backend received 1 request

  # Kong: kong/plugins/request-termination/schema.lua (echo: "echo a copy of the request back to the client. The main usecase for this is debugging.")
  @jump-kong-request-termination
  Scenario: Echoing the request back is not translated
    Given this Kong export:
      """
      _format_version: "3.0"
      services:
      - name: orders
        url: https://orders.internal.example.com
        routes:
        - {name: orders-route, paths: [/orders]}
        plugins:
        - name: request-termination
          config: {status_code: 200, echo: true}
      """
    When I import it
    Then the import report lists "plugin request-termination (service orders)" as "not translated"
    And the import report mentions "echo"
    And no imported bundle contains "RaiseFault-orders"
