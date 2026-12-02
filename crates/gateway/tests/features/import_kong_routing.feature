# `rust-gateway import kong` reads a decK declarative file (format 3.0).
# Expected values are from Kong's code (Kong/kong: the plugin's schema.lua and handler.lua,
# kong/db/schema/entities/) and its documentation source (Kong/developer.konghq.com), cited
# above each scenario.
Feature: import kong translates services, routes and upstreams

  # Kong: app/_gateway_entities/route.md (strip_path: "it should **not** include the matched part of the URL path in the upstream request's URL")
  # Kong: kong/db/schema/entities/routes.lua (strip_path defaults to true)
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

  # Kong: app/_gateway_entities/route.md (path_handling v0: service path /s, route path /fv0, strip_path false, request /fv0/req: upstream path /s/fv0/req)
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

  # Kong: app/gateway/routing/traditional.md (HTTP method: a route with methods takes only those)
  # Kong: kong/runloop/handler.lua (404 "no Route matched with those values")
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

  # Kong: app/gateway/routing/traditional.md (Path: "the longest paths get evaluated first")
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

  # Kong: kong/db/schema/entities/routes.lua (service: "The Service this Route is associated to")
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

  # Kong: app/_gateway_entities/upstream.md (Round-robin: "The round-robin algorithm is done in a weighted manner")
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

  # Kong: app/gateway/routing/traditional.md (Using regex in paths: "For a path to be considered a regular expression, it must be prefixed with a `~`")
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

  # Kong: kong/db/schema/entities/services.lua (connect_timeout, read_timeout in milliseconds, 60000 by default; retries, 5 by default)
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

  # Kong: app/gateway/routing/traditional.md (Host header: a route with hosts takes the calls whose Host header is one of them)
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

  # The kit's rule: an export with a format this kit does not read is refused rather than guessed at
  @gateway-only
  Scenario: An export that is not a decK file is refused
    Given this Kong export:
      """
      services: []
      """
    When I import it
    Then the import fails

  # Kong: app/gateway/routing/traditional.md (Route priority: routes are tried in order; "`A`'s longest path is longer than `B`'s longest path" breaks ties, so a call the longer route does not match is matched by the next)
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
