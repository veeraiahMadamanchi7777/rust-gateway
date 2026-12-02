# Kong `rate-limiting`: `second` becomes SpikeArrest, `minute` to `year`
# become Quota; `limit_by` becomes the Identifier, `policy: redis` the
# Distributed counter. Expected values are from Kong's code (Kong/kong: the plugin's schema.lua and handler.lua,
# kong/db/schema/entities/) and its documentation source (Kong/developer.konghq.com), cited
# above each scenario.
Feature: import kong translates rate-limiting

  # Kong: kong/plugins/rate-limiting/handler.lua (counts per window and answers error_code, 429 by default, past the limit)
  # Kong: kong/plugins/rate-limiting/schema.lua (limit_by ip; policy local)
  @jump-kong-rate-limiting
  Scenario: A per-minute limit by IP lets the allowed calls through and refuses the next
    Given this Kong export:
      """
      _format_version: "3.0"
      services:
      - name: orders
        url: https://orders.internal.example.com
        routes:
        - {name: orders-route, paths: [/orders]}
        plugins:
        - name: rate-limiting
          config: {minute: 2, limit_by: ip, policy: local, hide_client_headers: true, fault_tolerant: true}
      """
    When I import it
    Then the import exit code is 0
    And the import report lists "plugin rate-limiting (service orders)" as "translated"
    And every imported bundle passes migrate-check
    And the imported file "orders/apiproxy/policies/Quota-orders.xml" contains "<TimeUnit>minute</TimeUnit>"
    When I deploy the import to "test"
    And I send GET /orders/1 3 times
    Then the response statuses were "200, 200, 429"

  # Kong: kong/plugins/rate-limiting/handler.lua (X-RateLimit-Limit-Second and RateLimit-* response headers; a fixed window per second)
  @jump-kong-rate-limiting
  Scenario: A per-second limit becomes a spike arrest, and the differences are stated
    Given this Kong export:
      """
      _format_version: "3.0"
      services:
      - name: orders
        url: https://orders.internal.example.com
        routes:
        - {name: orders-route, paths: [/orders]}
        plugins:
        - name: rate-limiting
          config: {second: 1, limit_by: ip}
      """
    When I import it
    Then the import report lists "plugin rate-limiting (service orders)" as "approximated"
    And the import report mentions "SpikeArrest"
    And the import report mentions "X-RateLimit"
    And every imported bundle passes migrate-check
    When I deploy the import to "test"
    And I send GET /orders/1 2 times
    Then the response statuses were "200, 429"

  # Kong: app/_gateway_entities/plugin.md (Scoping plugins: a plugin scoped to a Consumer applies to that consumer's requests)
  @jump-kong-rate-limiting
  Scenario: A consumer's limit applies to that consumer only
    Given this Kong export:
      """
      _format_version: "3.0"
      services:
      - name: orders
        url: https://orders.internal.example.com
        routes:
        - {name: orders-route, paths: [/orders]}
        plugins:
        - {name: key-auth, config: {key_names: [apikey]}}
      consumers:
      - username: alice
        keyauth_credentials: [{key: alice-key}]
        plugins:
        - name: rate-limiting
          config: {hour: 1, limit_by: consumer, hide_client_headers: true}
      - username: bob
        keyauth_credentials: [{key: bob-key}]
      """
    When I import it
    Then the import report lists "plugin rate-limiting (consumer alice)" as "translated"
    And every imported bundle passes migrate-check
    When I deploy the import to "test"
    And I send GET /orders/1 with headers:
      | name   | value     |
      | apikey | alice-key |
    And I send GET /orders/1 with headers:
      | name   | value     |
      | apikey | alice-key |
    And I send GET /orders/1 with headers:
      | name   | value   |
      | apikey | bob-key |
    And I send GET /orders/1 with headers:
      | name   | value   |
      | apikey | bob-key |
    Then the response statuses were "200, 429, 200, 200"

  # Kong: kong/plugins/rate-limiting/schema.lua (policy redis with redis_host, redis_port, redis_password; limit_by header with header_name)
  @jump-kong-rate-limiting
  Scenario: A Redis-backed limit becomes a distributed quota on the gateway's own store
    Given this Kong export:
      """
      _format_version: "3.0"
      services:
      - name: orders
        url: https://orders.internal.example.com
        routes:
        - {name: orders-route, paths: [/orders]}
        plugins:
        - name: rate-limiting
          config: {day: 1000, limit_by: header, header_name: X-Tenant, policy: redis,
                   redis_host: redis.internal, redis_port: 6379, redis_password: hunter2, hide_client_headers: true}
      """
    When I import it
    Then the import report lists "plugin rate-limiting (service orders)" as "approximated"
    And the import report mentions "Redis"
    And the import report does not mention "hunter2"
    And the imported file "orders/apiproxy/policies/Quota-orders.xml" contains "<Distributed>true</Distributed>"
    And the imported file "orders/apiproxy/policies/Quota-orders.xml" contains 'ref="request.header.X-Tenant"'
    And every imported bundle passes migrate-check

  # Kong: kong/plugins/rate-limiting/schema.lua (limit_by path with path: one counter for calls to that path)
  @jump-kong-rate-limiting
  Scenario: A limit by path is not translated
    Given this Kong export:
      """
      _format_version: "3.0"
      services:
      - name: orders
        url: https://orders.internal.example.com
        routes:
        - {name: orders-route, paths: [/orders]}
        plugins:
        - name: rate-limiting
          config: {minute: 5, limit_by: path, path: /orders/slow}
      """
    When I import it
    Then the import report lists "plugin rate-limiting (service orders)" as "not translated"
    And the import exit code is 1
    And no imported bundle contains "Quota"

  # Kong: kong/plugins/rate-limiting/handler.lua (get_identifier: `return identifier or kong.client.get_forwarded_ip()`: with no consumer the caller's address is counted)
  @jump-kong-rate-limiting
  Scenario: A limit by consumer counts a call with no consumer by the caller's address
    Given this Kong export:
      """
      _format_version: "3.0"
      services:
      - name: orders
        url: https://orders.internal.example.com
        routes:
        - {name: orders-route, paths: [/orders]}
        plugins:
        - name: rate-limiting
          config: {minute: 1, limit_by: consumer, hide_client_headers: true}
      """
    When I import it
    Then the import report lists "plugin rate-limiting (service orders)" as "translated"
    And every imported bundle passes migrate-check
    And the imported file "orders/apiproxy/policies/Quota-orders.xml" contains 'ref="kong.ratelimit.identifier"'
    And the imported file "orders/apiproxy/policies/AssignMessage-orders-2.xml" contains "<Ref>client.ip</Ref>"
    When I deploy the import to "test"
    And I send GET /orders/1 2 times
    Then the response statuses were "200, 429"
