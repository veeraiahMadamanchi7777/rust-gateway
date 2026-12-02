# MuleSoft's traffic policies: `rate-limiting` becomes Quota, `spike-control`
# SpikeArrest. The MuleSoft documentation could not be read from the build
# environment (docs.mulesoft.com is not on its network allowlist), so the
# scenarios are written from MuleSoft's documented behaviour as known and
# tagged @assumed.
@kit-mulesoft
Feature: import mulesoft translates rate limiting and spike control

  # MuleSoft: docs.mulesoft.com/mule-gateway/policies-included-rate-limiting (rateLimits, maximumRequests, timePeriodInMilliseconds)
  @assumed @jump-mulesoft-rate-limiting
  # Assumed: MuleSoft docs not reachable from the build environment; the window starts with the first request, a request over the limit is answered 429 until the window ends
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

  # MuleSoft: docs.mulesoft.com/mule-gateway/policies-included-rate-limiting (keySelector, exposeHeaders)
  @assumed @jump-mulesoft-rate-limiting
  # Assumed: MuleSoft docs not reachable from the build environment; keySelector gives each value its own count, and exposeHeaders adds x-ratelimit-limit and x-ratelimit-remaining to the response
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

  # MuleSoft: docs.mulesoft.com/mule-gateway/policies-included-spike-control (maximumRequests, timePeriodInMilliseconds, delayAttempts, queuingLimit)
  @assumed @jump-mulesoft-spike-control
  # Assumed: MuleSoft docs not reachable from the build environment; requests over the rate are delayed and retried, then answered 429; SpikeArrest answers 429 at once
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
