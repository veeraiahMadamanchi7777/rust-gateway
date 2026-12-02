# MuleSoft's HTTP Caching policy (`http-caching-flex`) becomes ResponseCache.
# Expected values come from MuleSoft's documentation source, cited by page.
@kit-mulesoft
Feature: import mulesoft translates HTTP caching

  # MuleSoft: policies-included-http-caching.adoc (Resource Configuration Example; ttl in seconds; requestExpression default GET or HEAD; responseExpression default statuses)
  @jump-mulesoft-http-caching
  Scenario: The documented HTTP caching example serves a repeated GET from the cache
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
            name: http-caching-flex
          config:
            httpCachingKey: "#[attributes.requestPath]"
            maxCacheEntries: 10000
            ttl: 500
            useHttpCacheHeaders: false
            requestExpression: "#[attributes.method == 'GET' or attributes.method == 'HEAD']"
            responseExpression: "#[[200, 203, 204, 206, 300, 301, 404, 405, 410, 414, 501] contains attributes.statusCode]"
      """
    And the backend responds with the body:
      """
      {"id": 1}
      """
    When I import it
    Then the import exit code is 0
    And the import report lists "policy http-caching (API instance orders)" as "approximated"
    And the import report mentions "one per replica"
    And every imported bundle passes migrate-check
    And the imported file "orders/apiproxy/policies/ResponseCache-orders.xml" contains "<TimeoutInSeconds>500</TimeoutInSeconds>"
    When I deploy the import to "test"
    And I send GET /orders/1 2 times
    Then the response statuses were "200, 200"
    And the response body is:
      """
      {"id": 1}
      """
    And the backend received 1 request
    When I send POST /orders/1 with body:
      """
      {}
      """
    Then the backend received 2 requests

  # MuleSoft: policies-included-http-caching.adoc (the distributed example: httpCachingKey #[attributes.method ++ attributes.requestPath], invalidationHeader)
  @jump-mulesoft-http-caching
  Scenario: A key joined with ++ and an invalidation header
    Given this MuleSoft export:
      """
      apiVersion: gateway.mulesoft.com/v1alpha1
      kind: ApiInstance
      metadata: {name: ingress-http}
      spec:
        address: http://0.0.0.0:8081/orders
        services:
          backend: {address: "https://orders.internal.example.com"}
      ---
      apiVersion: gateway.mulesoft.com/v1alpha1
      kind: PolicyBinding
      metadata:
        name: ingress-http-caching
      spec:
        targetRef:
          kind: ApiInstance
          name: ingress-http
        policyRef:
          kind: Extension
          name: http-caching-flex
        config:
          httpCachingKey: "#[attributes.method ++ attributes.requestPath]"
          useHttpCacheHeaders: true
          maxCacheEntries: 100
          ttl: 600
          distributed: true
          persistCache: true
          invalidationHeader: AGW-CACHE-CONTROL
      """
    When I import it
    Then the import exit code is 0
    And the import report lists "policy http-caching (binding ingress-http-caching)" as "approximated"
    And the import report mentions "AGW-CACHE-CONTROL"
    And the import report mentions "`maxCacheEntries` (100)"
    And every imported bundle passes migrate-check
    And the imported file "ingress-http/apiproxy/policies/ResponseCache-ingress-http.xml" contains '<KeyFragment ref="request.verb"/>'
