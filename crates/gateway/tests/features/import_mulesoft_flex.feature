# `rust-gateway import mulesoft` reads Flex Gateway's local-mode
# declarative configuration (apiVersion gateway.mulesoft.com/v1alpha1:
# ApiInstance, Service, PolicyBinding; several documents per file). The
# first scenarios are the cases tools/migration/migrate.py `mule` handled.
# Expected values come from MuleSoft's documentation source (Flex Gateway
# 1.12 and API Manager), cited above each scenario by page file name; where
# the docs are silent the scenario is @assumed with the reason.
@kit-mulesoft
Feature: import mulesoft translates Flex Gateway API instances and their routes

  # MuleSoft: flex-local-configuration-reference-guide.adoc (spec.address: the proxy address with an optional base path; spec.services[name].routes: if left empty, a default route sends all traffic to the service)
  # MuleSoft: policies-included-traffic-management-route.adoc (Determining a Request Path: the listener's path is not forwarded)
  @assumed
  # Assumed: the docs give a service address as protocol://host:port; a path in it (here /v1) is assumed to come before the forwarded path
  Scenario: An API instance's listener path becomes the base path and its service the target
    Given this MuleSoft export:
      """
      apiVersion: gateway.mulesoft.com/v1alpha1
      kind: ApiInstance
      metadata:
        name: orders
      spec:
        address: http://0.0.0.0:8080/orders
        services:
          backend:
            address: https://orders.internal.example.com/v1
      """
    When I import it
    Then the import exit code is 0
    And the import report lists "API instance orders" as "translated"
    And every imported bundle passes migrate-check
    And the imported file "orders/apiproxy/proxies/default.xml" contains "<BasePath>/orders</BasePath>"
    And the imported file "orders/apiproxy/targets/default.xml" contains "<URL>https://orders.internal.example.com/v1</URL>"
    When I deploy the import to "test"
    And I send GET /orders/42
    Then the response status is 200
    And the gateway called the URL "https://orders.internal.example.com/v1/42"

  # MuleSoft: flex-local-configuration-reference-guide.adoc (spec.services[name].routes[#].config.destinationPath is prepended; spec.rules[#].path: captured text is forwarded)
  # MuleSoft: policies-included-traffic-management-route.adoc (Determining a Request Path: /api | /v1(/.*) | /orders | /api/v1/items | /orders/items)
  Scenario: A route rule's path and destinationPath decide where the call goes
    Given this MuleSoft export:
      """
      apiVersion: gateway.mulesoft.com/v1alpha1
      kind: ApiInstance
      metadata:
        name: orders
      spec:
        address: http://0.0.0.0:8081/shop
        services:
          backend:
            address: https://orders.internal.example.com
            routes:
            - rules:
              - path: /api(/.*)
              config:
                destinationPath: /v2
      """
    When I import it
    Then the import exit code is 0
    And every imported bundle passes migrate-check
    And the imported file "orders/apiproxy/proxies/default.xml" contains "<BasePath>/shop/api</BasePath>"
    When I deploy the import to "test"
    And I send GET /shop/api/items/7
    Then the response status is 200
    And the gateway called the URL "https://orders.internal.example.com/v2/items/7"

  # MuleSoft: flex-local-configuration-reference-guide.adoc (API Instance Examples: path /api(/users/.*) with destinationPath /v1/apps)
  @assumed
  # Assumed: the docs give a service address as protocol://host:port; a path in it (here /base) is assumed to come before the captured path
  Scenario: The literal part inside the parentheses is matched and forwarded
    Given this MuleSoft export:
      """
      apiVersion: gateway.mulesoft.com/v1alpha1
      kind: ApiInstance
      metadata:
        name: orders
      spec:
        address: http://0.0.0.0:8081/
        services:
          backend:
            address: https://orders.internal.example.com/base
            routes:
            - rules:
              - path: /api(/v1/.*)
      """
    When I import it
    Then the import exit code is 0
    And every imported bundle passes migrate-check
    When I deploy the import to "test"
    And I send GET /api/v1/items
    Then the response status is 200
    And the gateway called the URL "https://orders.internal.example.com/base/v1/items"

  # MuleSoft: flex-local-configuration-reference-guide.adoc (spec.rules[#].methods: a regular expression of the request method)
  # MuleSoft: policies-included-traffic-management.adoc (Route Rules: a request that meets no route is answered 404)
  Scenario: A methods rule restricts a route to those methods
    Given this MuleSoft export:
      """
      apiVersion: gateway.mulesoft.com/v1alpha1
      kind: ApiInstance
      metadata:
        name: orders
      spec:
        address: http://0.0.0.0:8081/orders
        services:
          backend:
            address: https://orders.internal.example.com
            routes:
            - rules:
              - path: (/.*)
                methods: GET|HEAD
      """
    When I import it
    Then the import exit code is 0
    And every imported bundle passes migrate-check
    When I deploy the import to "test"
    And I send GET /orders/1
    Then the response status is 200
    When I send DELETE /orders/1
    Then the response status is 404
    And the backend received 1 request

  # MuleSoft: flex-local-secure-api-with-basic-auth-policy.adoc (one ApiInstance with the services products and users, each with its own path rules)
  @assumed
  # Assumed: a service address with a path (here /api) puts it before the captured path; the docs give protocol://host:port
  Scenario: Two services of one API instance become two proxies with their own base paths
    Given this MuleSoft export:
      """
      apiVersion: gateway.mulesoft.com/v1alpha1
      kind: ApiInstance
      metadata:
        name: shop
      spec:
        address: http://0.0.0.0:8081/shop
        services:
          orders:
            address: https://orders.internal.example.com
            routes:
            - rules:
              - path: /orders(/.*)
          stock:
            address: https://stock.internal.example.com/api
            routes:
            - rules:
              - path: /stock(/.*)
      """
    When I import it
    Then the import exit code is 0
    And the import report lists "API instance shop" as "translated"
    And every imported bundle passes migrate-check
    When I deploy the import to "test"
    And I send GET /shop/orders/1
    Then the response status is 200
    And the gateway called the URL "https://orders.internal.example.com/1"
    When I send GET /shop/stock/9
    Then the response status is 200
    And the gateway called the URL "https://stock.internal.example.com/api/9"

  # MuleSoft: flex-local-configuration-reference-guide.adoc (Resource-Based Configuration Example: several resources in one file; Service)
  @assumed
  # Assumed: `ref` under spec.services is not in the docs, which name a Service only from a route policy's destinationRef
  Scenario: Several documents in one file, and a service named by reference
    Given this MuleSoft export:
      """
      apiVersion: gateway.mulesoft.com/v1alpha1
      kind: Service
      metadata:
        name: stock-service
      spec:
        address: https://stock.internal.example.com/v3
      ---
      apiVersion: gateway.mulesoft.com/v1alpha1
      kind: ApiInstance
      metadata:
        name: orders
      spec:
        address: http://0.0.0.0:8081/orders
        services:
          backend:
            address: https://orders.internal.example.com
      ---
      apiVersion: gateway.mulesoft.com/v1alpha1
      kind: ApiInstance
      metadata:
        name: stock
      spec:
        address: http://0.0.0.0:8082/stock
        services:
          upstream:
            ref:
              name: stock-service
      """
    When I import it
    Then the import exit code is 0
    And the import report lists "API instance orders" as "translated"
    And the import report lists "API instance stock" as "translated"
    And the import report lists "Service stock-service" as "translated"
    And every imported bundle passes migrate-check
    When I deploy the import to "test"
    And I send GET /stock/9
    Then the response status is 200
    And the gateway called the URL "https://stock.internal.example.com/v3/9"

  @assumed
  # Assumed: configuration the kit does not read is named, never dropped (docs/design/MIGRATION-KITS.md, rule 1); migrate.py refused it
  Scenario: A field of the API instance the kit does not translate is named in the report
    Given this MuleSoft export:
      """
      apiVersion: gateway.mulesoft.com/v1alpha1
      kind: ApiInstance
      metadata:
        name: orders
      spec:
        address: http://0.0.0.0:8080/orders
        services:
          backend:
            address: https://orders.internal.example.com
        plugins: [{name: key-auth}]
      """
    When I import it
    Then the import report lists "API instance orders" as "approximated"
    And the import report mentions "`plugins` was not translated"
    And every imported bundle passes migrate-check

  @assumed
  # Assumed: a route whose path regular expression has no Apigee path pattern is named with the reason (docs/design/MIGRATION-KITS.md, rule 1); migrate.py refused it
  Scenario: A route path that is not of the form prefix(/.*) is not translated
    Given this MuleSoft export:
      """
      apiVersion: gateway.mulesoft.com/v1alpha1
      kind: ApiInstance
      metadata:
        name: orders
      spec:
        address: http://0.0.0.0:8080/orders
        services:
          backend:
            address: https://orders.internal.example.com
            routes:
            - rules:
              - path: /items/[0-9]+
            - rules:
              - path: /stock(/.*)
      """
    When I import it
    Then the import exit code is 1
    And the import report lists "route 1 of service backend (API instance orders)" as "not translated"
    And the import report mentions "/items/[0-9]+"
    And every imported bundle passes migrate-check
    When I deploy the import to "test"
    And I send GET /orders/stock/1
    Then the response status is 200

  @assumed
  # Assumed: a document of a kind the kit does not read is named with the reason (docs/design/MIGRATION-KITS.md, rule 1)
  Scenario: A document of another kind is listed as not translated
    Given this MuleSoft export:
      """
      apiVersion: gateway.mulesoft.com/v1alpha1
      kind: ApiInstance
      metadata:
        name: orders
      spec:
        address: http://0.0.0.0:8080/orders
        services:
          backend:
            address: https://orders.internal.example.com
      ---
      apiVersion: gateway.mulesoft.com/v1alpha1
      kind: Something
      metadata:
        name: odd
      spec: {}
      """
    When I import it
    Then the import exit code is 1
    And the import report lists "Something odd" as "not translated"

  @gateway-only
  Scenario: A file with no Flex or API Manager document is refused
    Given this MuleSoft export:
      """
      name: orders
      base_path: /orders
      """
    When I import it
    Then the import fails
