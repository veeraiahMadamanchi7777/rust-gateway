# Kong `correlation-id` becomes AssignMessage: a call without the header
# gets one, with the gateway's message id (a UUID) as the value, before
# anything else runs (Kong priority 100001); with echo_downstream the
# value goes back to the client, on the gateway's own answers too.
# Fields and defaults: kong/plugins/correlation-id/schema.lua; behaviour:
# kong/plugins/correlation-id/handler.lua (Kong/kong).
Feature: import kong translates correlation-id

  # Kong: kong/plugins/correlation-id/handler.lua (a call without the header, or with it empty, gets a generated id; one with it keeps its own)
  # Kong: kong/plugins/correlation-id/schema.lua (generator uuid; echo_downstream)
  # Apigee: reference/variables-reference#messageid
  @jump-kong-correlation-id
  Scenario: A call gets a UUID in the header unless it has one, and it is echoed back
    Given this Kong export:
      """
      _format_version: "3.0"
      plugins:
      - name: correlation-id
        config: {header_name: X-Request-ID, generator: uuid, echo_downstream: true}
      services:
      - name: orders
        url: https://orders.internal.example.com
        routes:
        - {name: orders-route, paths: [/orders]}
      """
    When I import it
    Then the import exit code is 0
    And the import report lists "plugin correlation-id (global)" as "translated"
    And every imported bundle passes migrate-check
    When I deploy the import to "test"
    And I send GET /orders/1
    Then the response status is 200
    And the backend received a request with a header "X-Request-ID" matching:
      """
      [0-9a-f]{8}-[0-9a-f]{4}-4[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}
      """
    And the response header "X-Request-ID" is present
    When I send GET /orders/2 with headers:
      | name         | value     |
      | X-Request-ID | mine-1234 |
    Then the response header "X-Request-ID" is "mine-1234"
    And the backend received a request with header "X-Request-ID" equal to "mine-1234"

  # Kong: kong/plugins/correlation-id/handler.lua (header_filter echoes the id on every answer, Kong's own refusals included)
  @jump-kong-correlation-id
  Scenario: The id is echoed on an answer the gateway gives itself
    Given this Kong export:
      """
      _format_version: "3.0"
      services:
      - name: orders
        url: https://orders.internal.example.com
        routes:
        - {name: orders-route, paths: [/orders]}
        plugins:
        - {name: correlation-id, config: {header_name: X-Request-ID, generator: uuid, echo_downstream: true}}
        - {name: key-auth}
      """
    When I import it
    And I deploy the import to "test"
    And I send GET /orders/1 with headers:
      | name         | value     |
      | X-Request-ID | mine-5678 |
    Then the response status is 401
    And the response header "X-Request-ID" is "mine-5678"

  # Kong: kong/plugins/correlation-id/schema.lua (generator defaults to uuid#counter: a UUID of the worker, "#" and a counter; header_name defaults to Kong-Request-ID)
  @jump-kong-correlation-id
  Scenario: The default generator is approximated by a UUID per call
    Given this Kong export:
      """
      _format_version: "3.0"
      plugins:
      - {name: correlation-id}
      services:
      - name: orders
        url: https://orders.internal.example.com
        routes:
        - {name: orders-route, paths: [/orders]}
      """
    When I import it
    Then the import report lists "plugin correlation-id (global)" as "approximated"
    And the import report mentions "uuid#counter"
    And every imported bundle passes migrate-check
    When I deploy the import to "test"
    And I send GET /orders/1
    Then the backend received a request with a header "Kong-Request-ID" matching:
      """
      [0-9a-f-]{36}
      """
    And the response header "Kong-Request-ID" is absent
