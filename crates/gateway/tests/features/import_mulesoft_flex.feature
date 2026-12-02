# `rust-gateway import mulesoft` reads Flex Gateway's local-mode
# declarative configuration (apiVersion gateway.mulesoft.com/v1alpha1:
# ApiInstance, Service, PolicyBinding; several documents per file). The
# first scenarios are the cases tools/migration/migrate.py `mule` handled.
# The MuleSoft documentation could not be read from the build environment
# (docs.mulesoft.com is not on its network allowlist), so every scenario
# is written from MuleSoft's documented behaviour as known, and tagged.
@kit-mulesoft
Feature: import mulesoft translates Flex Gateway API instances and their routes

  # MuleSoft: docs.mulesoft.com/gateway/latest/flex-local-configure-api-instance (address, services)
  @assumed
  # Assumed: MuleSoft docs not reachable from the build environment; the listener's path is the API's base path and the rest of the call path follows the service address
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

  # MuleSoft: docs.mulesoft.com/gateway/latest/flex-local-configure-api-instance (routes, rules, destinationPath)
  @assumed
  # Assumed: MuleSoft docs not reachable from the build environment; a route rule's path is matched after the listener's path and the part in parentheses is put after destinationPath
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

  # MuleSoft: docs.mulesoft.com/gateway/latest/flex-local-configure-api-instance (routes, rules)
  @assumed
  # Assumed: MuleSoft docs not reachable from the build environment; a literal path inside the parentheses is matched and also forwarded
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

  # MuleSoft: docs.mulesoft.com/gateway/latest/flex-local-configure-api-instance (routes, rules: methods)
  @assumed
  # Assumed: MuleSoft docs not reachable from the build environment; a route with a methods rule takes only those methods, and a call no route takes is answered 404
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

  # MuleSoft: docs.mulesoft.com/gateway/latest/flex-local-configure-api-instance (services: one API instance may route to several services)
  @assumed
  # Assumed: MuleSoft docs not reachable from the build environment; each service of an API instance takes the calls its routes match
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

  # MuleSoft: docs.mulesoft.com/gateway/latest/flex-local-configure-api-instance (several resources in one file)
  # MuleSoft: docs.mulesoft.com/gateway/latest/flex-local-configure-service (Service)
  @assumed
  # Assumed: MuleSoft docs not reachable from the build environment; a file holds several YAML documents, and a service entry may name a Service resource instead of an address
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
