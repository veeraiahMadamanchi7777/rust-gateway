# Kong `rate-limiting`: `second` becomes SpikeArrest, `minute` to `year`
# become Quota; `limit_by` becomes the Identifier, `policy: redis` the
# Distributed counter. The Kong documentation could not be read from the
# build environment (docs.konghq.com is not on its network allowlist), so
# the scenarios are tagged @assumed.
Feature: import kong translates rate-limiting

  # Kong: docs.konghq.com/hub/kong-inc/rate-limiting/ (minute, limit_by ip, 429 once the limit is reached)
  # Apigee: reference/policies/quota-policy#quota-policy-types
  @assumed @jump-kong-rate-limiting
  # Assumed: Kong docs not reachable from the build environment; Kong counts per minute in fixed windows and answers 429 past the limit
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

  # Kong: docs.konghq.com/hub/kong-inc/rate-limiting/ (second; response headers X-RateLimit-*)
  @assumed @jump-kong-rate-limiting
  # Assumed: Kong docs not reachable from the build environment; Kong allows the limit anywhere within each second, where SpikeArrest spreads it evenly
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

  # Kong: docs.konghq.com/hub/kong-inc/rate-limiting/ (limit_by consumer; a plugin on a consumer)
  # Kong: docs.konghq.com/gateway/latest/key-concepts/plugins/ (consumer scope)
  @assumed @jump-kong-rate-limiting
  # Assumed: Kong docs not reachable from the build environment; a plugin on a consumer applies to that consumer's calls only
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

  # Kong: docs.konghq.com/hub/kong-inc/rate-limiting/ (policy: redis shares the counters between nodes)
  @assumed @jump-kong-rate-limiting
  # Assumed: Kong docs not reachable from the build environment; with policy redis every Kong node shares one counter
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

  # Kong: docs.konghq.com/hub/kong-inc/rate-limiting/ (limit_by path)
  @assumed @jump-kong-rate-limiting
  # Assumed: Kong docs not reachable from the build environment; limit_by path counts only calls to one path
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
