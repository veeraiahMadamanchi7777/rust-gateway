# MuleSoft's traffic policies: `rate-limiting` becomes Quota, `spike-control`
# SpikeArrest.
# Expected values come from MuleSoft's documentation source (Flex Gateway
# 1.12 and API Manager), cited above each scenario by page file name; where
# the docs are silent the scenario is @assumed with the reason.
@kit-mulesoft
Feature: import mulesoft translates rate limiting and spike control

  # MuleSoft: policies-included-rate-limiting.adoc (rateLimits; a fixed window that starts with the first request; 429 - Quota exceeded until the window finishes)
  @jump-mulesoft-rate-limiting
  Scenario: rate-limiting allows the configured number of requests per window
    Given this MuleSoft export:
      """
      apiVersion: gateway.mulesoft.com/v1alpha1
      kind: ApiInstance
      metadata: {name: orders}
      spec:
        address: http://0.0.0.0:8081/orders
        services:
          backend: {address: "https://orders.internal.example.com"}
      ---
      apiVersion: gateway.mulesoft.com/v1alpha1
      kind: PolicyBinding
      metadata: {name: orders-limit}
      spec:
        targetRef: {name: orders}
        policyRef: {name: rate-limiting-flex}
        config:
          rateLimits:
          - {maximumRequests: 2, timePeriodInMilliseconds: 60000}
          exposeHeaders: false
          clusterizable: true
      """
    When I import it
    Then the import exit code is 0
    And the import report lists "policy rate-limiting (binding orders-limit)" as "translated"
    And every imported bundle passes migrate-check
    When I deploy the import to "test"
    And I send GET /orders/1 3 times
    Then the response statuses were "200, 200, 429"
    When the clock advances 61 seconds
    And I send GET /orders/1
    Then the response status is 200

  # MuleSoft: policies-included-rate-limiting.adoc (keySelector: independent counters per value; exposeHeaders: X-Ratelimit-Limit, X-Ratelimit-Remaining, X-Ratelimit-Reset in milliseconds)
  @jump-mulesoft-rate-limiting
  Scenario: rate-limiting counts per key and exposes the counts
    Given this MuleSoft export:
      """
      apiVersion: gateway.mulesoft.com/v1alpha1
      kind: ApiInstance
      metadata: {name: orders}
      spec:
        address: http://0.0.0.0:8081/orders
        services:
          backend: {address: "https://orders.internal.example.com"}
        policies:
        - policyRef: {name: rate-limiting-flex}
          config:
            keySelector: "#[attributes.queryParams['customer']]"
            rateLimits:
            - {maximumRequests: 1, timePeriodInMilliseconds: 3600000}
            exposeHeaders: true
      """
    When I import it
    Then the import report lists "policy rate-limiting (API instance orders)" as "approximated"
    And the import report mentions "x-ratelimit-reset"
    And every imported bundle passes migrate-check
    When I deploy the import to "test"
    And I send GET /orders/1?customer=ada
    Then the response status is 200
    And the response header "x-ratelimit-limit" is "1"
    And the response header "x-ratelimit-remaining" is "0"
    When I send GET /orders/1?customer=grace
    Then the response status is 200
    When I send GET /orders/1?customer=ada
    Then the response status is 429

  # MuleSoft: policies-included-spike-control.adoc (sliding window; delayTimeInMillis, delayAttempts, queuingLimit: requests over the quota are queued and retried; 429 after the reattempts)
  @jump-mulesoft-spike-control
  Scenario: spike-control becomes SpikeArrest, with the difference stated
    Given this MuleSoft export:
      """
      apiVersion: gateway.mulesoft.com/v1alpha1
      kind: ApiInstance
      metadata: {name: orders}
      spec:
        address: http://0.0.0.0:8081/orders
        services:
          backend: {address: "https://orders.internal.example.com"}
      ---
      apiVersion: gateway.mulesoft.com/v1alpha1
      kind: PolicyBinding
      metadata: {name: orders-spike}
      spec:
        targetRef: {name: orders}
        policyRef: {name: spike-control-flex}
        config:
          maximumRequests: 2
          timePeriodInMilliseconds: 1000
          delayTimeInMillis: 500
          delayAttempts: 1
          queuingLimit: 5
          exposeHeaders: false
      """
    When I import it
    Then the import exit code is 0
    And the import report lists "policy spike-control (binding orders-spike)" as "approximated"
    And the import report mentions "refuses it at once"
    And every imported bundle passes migrate-check
    When I deploy the import to "test"
    And I send GET /orders/1 3 times
    Then the response statuses were "200, 200, 429"
    When the clock advances 1 second
    And I send GET /orders/1
    Then the response status is 200

  # MuleSoft: policies-included-rate-limiting.adoc (Resource Configuration Example: three requests every six seconds, clusterizable false; 429 - Quota exceeded)
  @jump-mulesoft-rate-limiting
  Scenario: The documented rate-limiting example, counted on each node
    Given this MuleSoft export:
      """
      apiVersion: gateway.mulesoft.com/v1alpha1
      kind: ApiInstance
      metadata: {name: orders}
      spec:
        address: http://0.0.0.0:8081/orders
        services:
          backend: {address: "https://orders.internal.example.com"}
        policies:
        - policyRef:
            name: rate-limiting-flex
          config:
            rateLimits:
              - maximumRequests: 3
                timePeriodInMilliseconds: 6000
            keySelector: "#[attributes.method]"
            exposeHeaders: false
            clusterizable: false
      """
    When I import it
    Then the import exit code is 0
    And the import report lists "policy rate-limiting (API instance orders)" as "translated"
    And every imported bundle passes migrate-check
    When I deploy the import to "test"
    And I send GET /orders/1 4 times
    Then the response statuses were "200, 200, 200, 429"
    When I send POST /orders/1 with body:
      """
      {}
      """
    Then the response status is 200

  # MuleSoft: policies-included-rate-limiting.adoc (with distributed rate limiting the policy resizes time windows under 10 seconds linearly; blockOnUnknownQuota)
  @jump-mulesoft-rate-limiting
  Scenario: A distributed window under ten seconds and blockOnUnknownQuota false are stated
    Given this MuleSoft export:
      """
      apiVersion: gateway.mulesoft.com/v1alpha1
      kind: ApiInstance
      metadata: {name: orders}
      spec:
        address: http://0.0.0.0:8081/orders
        services:
          backend: {address: "https://orders.internal.example.com"}
        policies:
        - policyRef: {name: rate-limiting-flex}
          config:
            rateLimits:
            - {maximumRequests: 10, timePeriodInMilliseconds: 5000}
            blockOnUnknownQuota: false
      """
    When I import it
    Then the import exit code is 0
    And the import report lists "policy rate-limiting (API instance orders)" as "approximated"
    And the import report mentions "20 per 10 seconds"
    And the import report mentions "blockOnUnknownQuota"
    And every imported bundle passes migrate-check

  # MuleSoft: policies-included-spike-control.adoc (maximumRequests default 1, timePeriodInMilliseconds default 1000; 429 after the retries)
  @jump-mulesoft-spike-control
  Scenario: spike-control with no configuration takes the documented defaults
    Given this MuleSoft export:
      """
      apiVersion: gateway.mulesoft.com/v1alpha1
      kind: ApiInstance
      metadata: {name: orders}
      spec:
        address: http://0.0.0.0:8081/orders
        services:
          backend: {address: "https://orders.internal.example.com"}
        policies:
        - policyRef: {name: spike-control-flex}
          config: {}
      """
    When I import it
    Then the import exit code is 0
    And the import report lists "policy spike-control (API instance orders)" as "approximated"
    And every imported bundle passes migrate-check
    When I deploy the import to "test"
    And I send GET /orders/1 2 times
    Then the response statuses were "200, 429"

  @assumed
  # Assumed: a time period with no whole Apigee time unit is named with the reason (docs/design/MIGRATION-KITS.md, rule 1)
  Scenario: A rate limit window that is not a whole number of seconds is not translated
    Given this MuleSoft export:
      """
      apiVersion: gateway.mulesoft.com/v1alpha1
      kind: ApiInstance
      metadata: {name: orders}
      spec:
        address: http://0.0.0.0:8081/orders
        services:
          backend: {address: "https://orders.internal.example.com"}
        policies:
        - policyRef: {name: rate-limiting-flex}
          config:
            rateLimits:
            - {maximumRequests: 5, timePeriodInMilliseconds: 1500}
      """
    When I import it
    Then the import exit code is 1
    And the import report lists "policy rate-limiting (API instance orders)" as "not translated"
    And the import report mentions "1500"

  # MuleSoft: policies-included-response-timeout.adoc (by default all API instances have a response timeout of 15 seconds)
  Scenario: Every Flex API instance waits 15 seconds for its backend
    Given this MuleSoft export:
      """
      apiVersion: gateway.mulesoft.com/v1alpha1
      kind: ApiInstance
      metadata: {name: orders}
      spec:
        address: http://0.0.0.0:8081/orders
        services:
          backend: {address: "https://orders.internal.example.com"}
      """
    When I import it
    Then the import exit code is 0
    And the imported file "orders/apiproxy/targets/default.xml" contains '<Property name="io.timeout.millis">15000</Property>'

  # MuleSoft: policies-included-response-timeout.adoc (response-timeout-flex; timeout in seconds; 504 - Upstream request timeout)
  Scenario: response-timeout sets how long the gateway waits, and a slower backend gets 504
    Given this MuleSoft export:
      """
      apiVersion: gateway.mulesoft.com/v1alpha1
      kind: ApiInstance
      metadata: {name: orders}
      spec:
        address: http://0.0.0.0:8081/orders
        services:
          backend: {address: "https://orders.internal.example.com"}
        policies:
        - policyRef:
            name: response-timeout-flex
          config:
            timeout: 1
      """
    When I import it
    Then the import exit code is 0
    And the import report lists "policy response-timeout (API instance orders)" as "translated"
    And every imported bundle passes migrate-check
    And the imported file "orders/apiproxy/targets/default.xml" contains '<Property name="io.timeout.millis">1000</Property>'
    When I deploy the import to "test"
    Given the backend takes 1500 ms to respond
    When I send GET /orders/1
    Then the response status is 504
