# Kong `rate-limiting-advanced`: each limit per window becomes a Quota, by
# the identifier, with the window type and the counter's sharing.
# Fields and defaults: app/_schemas/gateway/plugins/3.14/RateLimitingAdvanced.json;
# behaviour: app/_kong_plugins/rate-limiting-advanced/index.md
# (Kong/developer.konghq.com).
Feature: import kong translates rate-limiting-advanced

  # Kong: app/_kong_plugins/rate-limiting-advanced/index.md (Window types: "Fixed windows consist of buckets that are statically assigned to a definitive time range")
  # Kong: app/_schemas/gateway/plugins/3.14/RateLimitingAdvanced.json (identifier ip; strategy local; error_code 429)
  # Apigee: reference/policies/quota-policy
  @jump-kong-rate-limiting-advanced
  Scenario: A fixed window by IP lets the limit through and refuses the next call
    Given this Kong export:
      """
      _format_version: "3.0"
      services:
      - name: orders
        url: https://orders.internal.example.com
        routes:
        - {name: orders-route, paths: [/orders]}
        plugins:
        - name: rate-limiting-advanced
          config:
            limit: [2]
            window_size: [60]
            window_type: fixed
            identifier: ip
            strategy: local
            sync_rate: -1
            namespace: orders-ns
            dictionary_name: kong_rate_limiting_counters
            hide_client_headers: true
            retry_after_jitter_max: 0
            disable_penalty: false
            enforce_consumer_groups: false
            error_code: 429
            error_message: API rate limit exceeded
      """
    When I import it
    Then the import exit code is 0
    And the import report lists "plugin rate-limiting-advanced (service orders)" as "translated"
    And every imported bundle passes migrate-check
    And the imported file "orders/apiproxy/policies/Quota-orders.xml" contains "<TimeUnit>minute</TimeUnit>"
    When I deploy the import to "test"
    And I send GET /orders/1 3 times
    Then the response statuses were "200, 200, 429"

  # Kong: app/_kong_plugins/rate-limiting-advanced/index.md (Window types: the sliding window, the default, takes "into account previous hit rates"; Multiple limits and window sizes: "each nth limit will apply to each nth window size")
  @jump-kong-rate-limiting-advanced
  Scenario: Several sliding windows become rolling-window quotas, and the difference is stated
    Given this Kong export:
      """
      _format_version: "3.0"
      services:
      - name: orders
        url: https://orders.internal.example.com
        routes:
        - {name: orders-route, paths: [/orders]}
        plugins:
        - name: rate-limiting-advanced
          config: {limit: [1, 100], window_size: [30, 3600], identifier: ip, strategy: local, sync_rate: -1}
      """
    When I import it
    Then the import report lists "plugin rate-limiting-advanced (service orders)" as "approximated"
    And the import report mentions "sliding window"
    And the import report mentions "X-RateLimit"
    And every imported bundle passes migrate-check
    And the imported file "orders/apiproxy/policies/Quota-orders.xml" contains 'type="rollingwindow"'
    And the imported file "orders/apiproxy/policies/Quota-orders.xml" contains "<Interval>30</Interval>"
    And the imported file "orders/apiproxy/policies/Quota-orders-2.xml" contains "<TimeUnit>hour</TimeUnit>"
    When I deploy the import to "test"
    And I send GET /orders/1 2 times
    Then the response statuses were "200, 429"

  # Kong: app/_schemas/gateway/plugins/3.14/RateLimitingAdvanced.json (sync_rate: "A value of 0 results in synchronous behavior"; strategy redis)
  @jump-kong-rate-limiting-advanced
  Scenario: A Redis strategy synchronized on every call is a distributed, synchronous quota
    Given this Kong export:
      """
      _format_version: "3.0"
      services:
      - name: orders
        url: https://orders.internal.example.com
        routes:
        - {name: orders-route, paths: [/orders]}
        plugins:
        - name: rate-limiting-advanced
          config:
            limit: [1000]
            window_size: [86400]
            window_type: fixed
            identifier: header
            header_name: X-Tenant
            strategy: redis
            sync_rate: 0
            hide_client_headers: true
            redis: {host: redis.internal, port: 6379, password: hunter2}
      """
    When I import it
    Then the import report lists "plugin rate-limiting-advanced (service orders)" as "approximated"
    And the import report mentions "Redis"
    And the import report does not mention "hunter2"
    And the imported file "orders/apiproxy/policies/Quota-orders.xml" contains "<Distributed>true</Distributed>"
    And the imported file "orders/apiproxy/policies/Quota-orders.xml" contains "<Synchronous>true</Synchronous>"
    And the imported file "orders/apiproxy/policies/Quota-orders.xml" contains 'ref="request.header.X-Tenant"'
    And every imported bundle passes migrate-check

  # Kong: app/_schemas/gateway/plugins/3.14/RateLimitingAdvanced.json (enforce_consumer_groups: "Determines if consumer groups are allowed to override the rate limiting settings")
  @jump-kong-rate-limiting-advanced
  Scenario: Limits that consumer groups override are not translated
    Given this Kong export:
      """
      _format_version: "3.0"
      services:
      - name: orders
        url: https://orders.internal.example.com
        routes:
        - {name: orders-route, paths: [/orders]}
        plugins:
        - name: rate-limiting-advanced
          config: {limit: [10], window_size: [60], enforce_consumer_groups: true, consumer_groups: [gold]}
      """
    When I import it
    Then the import report lists "plugin rate-limiting-advanced (service orders)" as "not translated"
    And no imported bundle contains "Quota"
