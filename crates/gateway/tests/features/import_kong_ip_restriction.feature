# Kong `ip-restriction` becomes AccessControl on the caller's address,
# with Kong's answer (status and {"message": ...}) set in the fault rule.
# Fields: kong/plugins/ip-restriction/schema.lua; behaviour:
# kong/plugins/ip-restriction/handler.lua (Kong/kong) and
# app/_kong_plugins/ip-restriction/index.md (Kong/developer.konghq.com).
# The scenarios' calls come from 127.0.0.1.
Feature: import kong translates ip-restriction

  # Kong: app/_kong_plugins/ip-restriction/index.md ("When only an `allow` list is configured, all IP addresses that aren't on that list are rejected.")
  # Apigee: reference/policies/access-control-policy
  @jump-kong-ip-restriction
  Scenario: An allow list lets its addresses through
    Given this Kong export:
      """
      _format_version: "3.0"
      services:
      - name: orders
        url: https://orders.internal.example.com
        routes:
        - {name: orders-route, paths: [/orders]}
        plugins:
        - name: ip-restriction
          config: {allow: [127.0.0.1, 10.0.0.0/8]}
      """
    When I import it
    Then the import exit code is 0
    And the import report lists "plugin ip-restriction (service orders)" as "translated"
    And every imported bundle passes migrate-check
    When I deploy the import to "test"
    And I send GET /orders/1
    Then the response status is 200

  # Kong: kong/plugins/ip-restriction/handler.lua (the deny list is checked first; a rejected call gets 403 and "IP address not allowed: <address>")
  @jump-kong-ip-restriction
  Scenario: A denied address gets Kong's 403 and message, even inside an allowed range
    Given this Kong export:
      """
      _format_version: "3.0"
      services:
      - name: orders
        url: https://orders.internal.example.com
        routes:
        - {name: orders-route, paths: [/orders]}
        plugins:
        - name: ip-restriction
          config: {allow: [127.0.0.0/8], deny: [127.0.0.1]}
      """
    When I import it
    Then the import report lists "plugin ip-restriction (service orders)" as "translated"
    And every imported bundle passes migrate-check
    When I deploy the import to "test"
    And I send GET /orders/1
    Then the response status is 403
    And the response header "Content-Type" is "application/json; charset=utf-8"
    And the response body is:
      """
      {"message":"IP address not allowed: 127.0.0.1"}
      """
    And the backend received 0 requests

  # Kong: kong/plugins/ip-restriction/schema.lua (status: "The HTTP status of the requests that will be rejected"; message: "The message to send as a response body")
  @jump-kong-ip-restriction
  Scenario: An address outside the allow list gets the configured status and message
    Given this Kong export:
      """
      _format_version: "3.0"
      services:
      - name: orders
        url: https://orders.internal.example.com
        routes:
        - {name: orders-route, paths: [/orders]}
        plugins:
        - name: ip-restriction
          config: {allow: [10.0.0.0/8], status: 401, message: "Not from here"}
      """
    When I import it
    Then the import report lists "plugin ip-restriction (service orders)" as "translated"
    When I deploy the import to "test"
    And I send GET /orders/1
    Then the response status is 401
    And the response body is:
      """
      {"message":"Not from here"}
      """
