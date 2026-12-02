# `rust-gateway import kong` reads a decK declarative file (format 3.0).
# Each scenario names the Kong page its expected values come from. The
# Kong documentation could not be read from the build environment
# (docs.konghq.com is not on its network allowlist), so every scenario
# is written from Kong's documented behaviour as known, and tagged.
Feature: import kong translates services, routes and upstreams

  # Kong: docs.konghq.com/gateway/latest/key-concepts/routes/ (strip_path)
  # Kong: docs.konghq.com/gateway/latest/key-concepts/services/ (url)
  @assumed
  # Assumed: Kong docs not reachable from the build environment; strip_path defaults to true and removes the matched prefix
  Scenario: A route's path prefix is removed before the call to the service's URL
    Given this Kong export:
      """
      _format_version: "3.0"
      services:
      - name: orders
        url: https://orders.internal.example.com/v1
        routes:
        - name: orders-route
          paths: [/orders]
      """
    When I import it
    Then the import exit code is 0
    And the import report lists "service orders" as "translated"
    And the import report lists "route orders-route" as "translated"
    And every imported bundle passes migrate-check
    When I deploy the import to "test"
    And I send GET /orders/42
    Then the response status is 200
    And the gateway called the URL "https://orders.internal.example.com/v1/42"

  # Kong: docs.konghq.com/gateway/latest/key-concepts/routes/ (strip_path)
  @assumed
  # Assumed: Kong docs not reachable from the build environment; with strip_path false the whole request path follows the service path
  Scenario: With strip_path false the route's path is kept
    Given this Kong export:
      """
      _format_version: "3.0"
      services:
      - name: orders
        protocol: https
        host: orders.internal.example.com
        port: 443
        path: /v1
        routes:
        - name: orders-route
          paths: [/orders]
          strip_path: false
      """
    When I import it
    Then the import exit code is 0
    And every imported bundle passes migrate-check
    When I deploy the import to "test"
    And I send GET /orders/42
    Then the response status is 200
    And the gateway called the URL "https://orders.internal.example.com:443/v1/orders/42"

  # Kong: docs.konghq.com/gateway/latest/key-concepts/routes/ (methods)
  @assumed
  # Assumed: Kong docs not reachable from the build environment; a call no route matches gets 404 "no Route matched with those values"
  Scenario: A route limited to some methods does not take the others
    Given this Kong export:
      """
      _format_version: "3.0"
      services:
      - name: orders
        url: https://orders.internal.example.com
        routes:
        - name: read-orders
          paths: [/orders]
          methods: [GET, HEAD]
      """
    When I import it
    Then the import report lists "route read-orders" as "translated"
    And every imported bundle passes migrate-check
    When I deploy the import to "test"
    And I send GET /orders/1
    Then the response status is 200
    When I send POST /orders/1
    Then the response status is 404
    And the response body contains "no Route matched with those values"
    And the backend received 1 request

  # Kong: docs.konghq.com/gateway/latest/key-concepts/routes/ (paths, priority)
  @assumed
  # Assumed: Kong docs not reachable from the build environment; routes of one service on different paths all reach it, the longest prefix first
  Scenario: Routes on different paths become one proxy
    Given this Kong export:
      """
      _format_version: "3.0"
      services:
      - name: orders
        url: https://orders.internal.example.com
        routes:
        - name: v1
          paths: [/v1/orders]
        - name: legacy
          paths: [/orders, /old/orders]
      """
    When I import it
    Then the import exit code is 0
    And the import report lists "route legacy" as "translated"
    And every imported bundle passes migrate-check
    When I deploy the import to "test"
    And I send GET /v1/orders/7
    Then the response status is 200
    When I send GET /old/orders/8
    Then the response status is 200
    And the gateway called the URL "https://orders.internal.example.com/8"

  # Kong: docs.konghq.com/gateway/latest/key-concepts/routes/ (top-level routes naming their service)
  @assumed
  # Assumed: Kong docs not reachable from the build environment; decK writes routes at the top level with `service`
  Scenario: A route declared at the top level belongs to the service it names
    Given this Kong export:
      """
      {"_format_version": "3.0",
       "services": [{"name": "orders", "url": "https://orders.internal.example.com"}],
       "routes": [{"name": "orders-route", "service": {"name": "orders"}, "paths": ["/orders"]}]}
      """
    When I import it
    Then the import report lists "route orders-route" as "translated"
    When I deploy the import to "test"
    And I send GET /orders
    Then the response status is 200

  # Kong: docs.konghq.com/gateway/latest/how-kong-works/load-balancing/ (upstreams, targets, weights)
  @assumed
  # Assumed: Kong docs not reachable from the build environment; a service whose host names an upstream is balanced over its targets by weight
  Scenario: An upstream with weighted targets becomes target servers and a load balancer
    Given this Kong export:
      """
      _format_version: "3.0"
      upstreams:
      - name: orders-upstream
        algorithm: round-robin
        targets:
        - {target: "orders-a.internal.example.com:8080", weight: 100}
        - {target: "orders-b.internal.example.com:8080", weight: 50}
      services:
      - name: orders
        host: orders-upstream
        path: /api
        routes:
        - name: orders-route
          paths: [/orders]
      """
    When I import it
    Then the import exit code is 0
    And the import report lists "upstream orders-upstream" as "translated"
    And every imported bundle passes migrate-check
    And the imported file "config/env/test/targetServers.json" contains "orders-b.internal.example.com"
    And the imported file "orders/apiproxy/targets/default.xml" contains "<Algorithm>Weighted</Algorithm>"
    When I deploy the import to "test"
    And I send GET /orders/3
    Then the response status is 200
    And the backend received a request with path "/api/3"

  # Kong: docs.konghq.com/gateway/latest/key-concepts/routes/expressions/ (regex paths start with ~)
  @assumed
  # Assumed: Kong docs not reachable from the build environment; a path starting with ~ is a regular expression
  Scenario: A route with a regular expression path is not translated
    Given this Kong export:
      """
      _format_version: "3.0"
      services:
      - name: orders
        url: https://orders.internal.example.com
        routes:
        - name: by-id
          paths: ['~/orders/\d+$']
        - name: all
          paths: [/orders]
      """
    When I import it
    Then the import report lists "route by-id" as "not translated"
    And the import report lists "route all" as "translated"
    And the import exit code is 1
    And every imported bundle passes migrate-check

  # Kong: docs.konghq.com/gateway/latest/key-concepts/services/ (retries, timeouts)
  @assumed
  # Assumed: Kong docs not reachable from the build environment; timeouts are in milliseconds and retries has no Apigee equivalent
  Scenario: Timeouts become target properties and retries is named as approximated
    Given this Kong export:
      """
      _format_version: "3.0"
      services:
      - name: orders
        url: https://orders.internal.example.com
        connect_timeout: 5000
        read_timeout: 30000
        retries: 3
        routes:
        - name: orders-route
          paths: [/orders]
      """
    When I import it
    Then the import report lists "service orders" as "approximated"
    And the import report mentions "`retries` was not translated"
    And the imported file "orders/apiproxy/targets/default.xml" contains '<Property name="connect.timeout.millis">5000</Property>'
    And every imported bundle passes migrate-check

  # Kong: docs.konghq.com/gateway/latest/key-concepts/routes/ (hosts)
  @assumed
  # Assumed: Kong docs not reachable from the build environment; a route with hosts takes only calls whose Host header is one of them
  Scenario: A route's hosts become a condition, and the report asks for the hostnames
    Given this Kong export:
      """
      _format_version: "3.0"
      services:
      - name: orders
        url: https://orders.internal.example.com
        routes:
        - name: orders-route
          hosts: [api.example.com]
          paths: [/orders]
      """
    When I import it
    Then the import report lists "route orders-route" as "approximated"
    And the import report mentions "api.example.com"
    And every imported bundle passes migrate-check
    When I deploy the import to "test"
    And I send GET /orders/1
    Then the response status is 404

  @assumed
  # Assumed: an export with a format this kit does not read is refused rather than guessed at
  Scenario: An export that is not a decK file is refused
    Given this Kong export:
      """
      services: []
      """
    When I import it
    Then the import fails

  # Kong: docs.konghq.com/gateway/latest/key-concepts/routes/ (matching priorities: the longest path first, then the other routes)
  @assumed
  # Assumed: Kong docs not reachable from the build environment; a call the longest-path route does not take may still match a route with a shorter path
  Scenario: A call the longer route does not take falls back to the shorter one
    Given this Kong export:
      """
      _format_version: "3.0"
      services:
      - name: orders
        url: https://orders.internal.example.com
        routes:
        - name: public-reads
          paths: [/orders/public]
          methods: [GET]
        - name: everything
          paths: [/orders]
      """
    When I import it
    Then every imported bundle passes migrate-check
    When I deploy the import to "test"
    And I send GET /orders/public/1
    Then the response status is 200
    And the gateway called the URL "https://orders.internal.example.com/1"
    When I send POST /orders/public/2
    Then the response status is 200
    And the gateway called the URL "https://orders.internal.example.com/public/2"
