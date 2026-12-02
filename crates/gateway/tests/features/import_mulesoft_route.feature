# Flex Gateway's documented routing in local mode: an API instance with no
# `spec.services` routes with a PolicyBinding of the `route` policy (one
# Service, a destinationPath and rules) or of the `route-weighted` policy
# (several Services, each with a weight). Routing is not a jump: the reader
# turns each binding into routes and upstreams of the neutral model.
@kit-mulesoft
Feature: import mulesoft translates the route and route-weighted policies

  # MuleSoft: policies-included-traffic-management-route.adoc (Resource Configuration Example)
  Scenario: The documented route example sends /api/v1/... to the Service under destinationPath
    Given this MuleSoft export:
      """
      apiVersion: gateway.mulesoft.com/v1alpha1
      kind: ApiInstance
      metadata:
        name: ingress-http
      spec:
        address: http://0.0.0.0:8080/api
      ---
      apiVersion: gateway.mulesoft.com/v1alpha1
      kind: PolicyBinding
      metadata:
        name: ingress-httpbin-route
      spec:
        targetRef:
          name: ingress-http
        policyRef:
          name: route
        config:
          destinationPath: /orders
          destinationRef:
            name: orders-svc
        rules:
        - path: /v1(/.*)
      ---
      apiVersion: gateway.mulesoft.com/v1alpha1
      kind: Service
      metadata:
        name: orders-svc
      spec:
        address: https://orders.svc.local:443/
      """
    When I import it
    Then the import exit code is 0
    And the import report lists "policy route (binding ingress-httpbin-route)" as "translated"
    And the import report lists "Service orders-svc" as "translated"
    And every imported bundle passes migrate-check
    And the imported file "ingress-http/apiproxy/proxies/default.xml" contains "<BasePath>/api/v1</BasePath>"
    When I deploy the import to "test"
    And I send GET /api/v1/items
    Then the response status is 200
    And the backend received a request with path "/orders/items"
    When I send GET /api/v2/items
    Then the response status is 404

  # MuleSoft: policies-included-traffic-management-route.adoc (Determining a Request Path)
  Scenario Outline: The request path the route policy forwards, as MuleSoft's table gives it
    Given this MuleSoft export:
      """
      apiVersion: gateway.mulesoft.com/v1alpha1
      kind: ApiInstance
      metadata: {name: ingress-http}
      spec:
        address: http://0.0.0.0:8080<listener>
      ---
      apiVersion: gateway.mulesoft.com/v1alpha1
      kind: PolicyBinding
      metadata: {name: ingress-route}
      spec:
        targetRef: {name: ingress-http}
        policyRef: {name: route}
        config:
          destinationPath: "<destination>"
          destinationRef: {name: orders-svc}
        rules:
        - path: <rule>
      ---
      apiVersion: gateway.mulesoft.com/v1alpha1
      kind: Service
      metadata: {name: orders-svc}
      spec:
        address: https://orders.svc.local:443/
      """
    When I import it
    Then the import exit code is 0
    And every imported bundle passes migrate-check
    When I deploy the import to "test"
    And I send GET <input>
    Then the response status is 200
    And the backend received a request with path "<output>"

    Examples:
      | listener | rule      | destination | input         | output           |
      |          | /api/.*   |             | /api/v1/items | /api/v1/items    |
      |          | /api(/.*) |             | /api/v1/items | /v1/items        |
      |          | /api/.*   | /orders     | /api/v1/items | /orders/api/v1/items |
      |          | /api(/.*) | /orders     | /api/v1/items | /orders/v1/items |
      | /api     | /v1/.*    |             | /api/v1/items | /v1/items        |
      | /api     | /v1(/.*)  |             | /api/v1/items | /items           |
      | /api     | /v1/.*    | /orders     | /api/v1/items | /orders/v1/items |
      | /api     | /v1(/.*)  | /orders     | /api/v1/items | /orders/items    |
      | /api     | /checkout() | /orders   | /api/checkout | /orders          |

  # MuleSoft: policies-included-traffic-management-route.adoc (Determining a Request Path: /api/v1/.* under /api has no match)
  # MuleSoft: policies-included-traffic-management.adoc (Route Rules: a request no route takes is answered 404)
  Scenario: A rule path that repeats the listener's path takes nothing
    Given this MuleSoft export:
      """
      apiVersion: gateway.mulesoft.com/v1alpha1
      kind: ApiInstance
      metadata: {name: ingress-http}
      spec:
        address: http://0.0.0.0:8080/api
      ---
      apiVersion: gateway.mulesoft.com/v1alpha1
      kind: PolicyBinding
      metadata: {name: ingress-route}
      spec:
        targetRef: {name: ingress-http}
        policyRef: {name: route}
        config:
          destinationPath: /orders
          destinationRef: {name: orders-svc}
        rules:
        - path: /api/v1/.*
      ---
      apiVersion: gateway.mulesoft.com/v1alpha1
      kind: Service
      metadata: {name: orders-svc}
      spec:
        address: https://orders.svc.local:443/
      """
    When I import it
    Then the import exit code is 0
    When I deploy the import to "test"
    And I send GET /api/v1/items
    Then the response status is 404
    And the backend received 0 requests

  # MuleSoft: policies-included-traffic-management-route.adoc (Route Requests to an Unrelated Upstream Path)
  Scenario: An empty capture group sends the call to destinationPath unchanged
    Given this MuleSoft export:
      """
      apiVersion: gateway.mulesoft.com/v1alpha1
      kind: ApiInstance
      metadata:
        name: ingress-soap
      spec:
        address: http://0.0.0.0:8080/api/masterdata
      ---
      apiVersion: gateway.mulesoft.com/v1alpha1
      kind: PolicyBinding
      metadata:
        name: ingress-soap-route
      spec:
        targetRef:
          name: ingress-soap
        policyRef:
          name: route
        config:
          destinationPath: /sap/bc/srt/scs/sap/customer_service
          destinationRef:
            name: soap-svc
        rules:
        - path: /CustomerService()
      ---
      apiVersion: gateway.mulesoft.com/v1alpha1
      kind: Service
      metadata:
        name: soap-svc
      spec:
        address: https://soap.svc.local:443/
      """
    When I import it
    Then the import exit code is 0
    And the import report lists "policy route (binding ingress-soap-route)" as "translated"
    And every imported bundle passes migrate-check
    When I deploy the import to "test"
    And I send POST /api/masterdata/CustomerService with body:
      """
      <Envelope/>
      """
    Then the response status is 200
    And the backend received a request with path "/sap/bc/srt/scs/sap/customer_service"
    When I send POST /api/masterdata/CustomerService/other with body:
      """
      <Envelope/>
      """
    Then the response status is 404

  # MuleSoft: flex-local-configuration-reference-guide.adoc (Resource-Based Configuration Example; spec.rules: rules are checked in an OR fashion)
  Scenario: Two rules of one route binding, and a policy bound beside it
    Given this MuleSoft export:
      """
      apiVersion: gateway.mulesoft.com/v1alpha1
      kind: ApiInstance
      metadata:
        name: ingress-http
      spec:
        address: http://0.0.0.0:8080
      ---
      apiVersion: gateway.mulesoft.com/v1alpha1
      kind: Service
      metadata:
        name: json
      spec:
        address: https://json.internal.example.com:443/
      ---
      apiVersion: gateway.mulesoft.com/v1alpha1
      kind: PolicyBinding
      metadata:
        name: ingress-http-route
      spec:
        targetRef:
          name: ingress-http
        policyRef:
          name: route
        config:
          destinationRef:
            name: json
        rules:
        - path: /api(/users/.*)
        - path: /api(/comments/.*)
      ---
      apiVersion: gateway.mulesoft.com/v1alpha1
      kind: PolicyBinding
      metadata:
        name: ingress-http-headers
      spec:
        targetRef:
          name: ingress-http
        policyRef:
          name: header-injection-flex
        config:
          outboundHeaders:
          - {key: x-served-by, value: flex}
      """
    When I import it
    Then the import exit code is 0
    And the import report lists "policy route (binding ingress-http-route)" as "translated"
    And every imported bundle passes migrate-check
    When I deploy the import to "test"
    And I send GET /api/users/1
    Then the response status is 200
    And the backend received a request with path "/users/1"
    And the response header "x-served-by" is "flex"
    When I send GET /api/comments/2
    Then the response status is 200
    And the response header "x-served-by" is "flex"
    When I send GET /api/posts/3
    Then the response status is 404

  # MuleSoft: policies-included-traffic-management.adoc (Configuring Policy Parameters; Upstream Services: weight divided by the total weight)
  Scenario: route-weighted to two Services on the same path becomes a weighted load balancer
    Given this MuleSoft export:
      """
      apiVersion: gateway.mulesoft.com/v1alpha1
      kind: ApiInstance
      metadata:
        name: json-http
      spec:
        address: http://0.0.0.0:8080/json
      ---
      apiVersion: gateway.mulesoft.com/v1alpha1
      kind: PolicyBinding
      metadata:
        name: weight-routing-test
      spec:
        targetRef:
          name: json-http
        policyRef:
          name: route-weighted
        config:
          routes:
          - weight: 75
            destinationPath: /posts/
            destinationRef:
              name: products-api
          - weight: 25
            destinationPath: /posts/
            destinationRef:
              name: products-api-beta
        rules:
        - path: (.*)
          methods: GET|POST
      ---
      apiVersion: gateway.mulesoft.com/v1alpha1
      kind: Service
      metadata: {name: products-api}
      spec:
        address: https://products.internal.example.com:443/
      ---
      apiVersion: gateway.mulesoft.com/v1alpha1
      kind: Service
      metadata: {name: products-api-beta}
      spec:
        address: https://products-beta.internal.example.com:8443/
      """
    When I import it
    Then the import exit code is 0
    And the import report lists "policy route-weighted (binding weight-routing-test)" as "translated"
    And every imported bundle passes migrate-check
    And the imported file "json-http/apiproxy/targets/default.xml" contains "<Algorithm>Weighted</Algorithm>"
    And the imported file "json-http/apiproxy/targets/default.xml" contains "<Weight>75</Weight>"
    And the imported file "config/env/test/targetServers.json" contains "products-beta.internal.example.com"
    When I deploy the import to "test"
    And I send GET /json/7
    Then the response status is 200
    And the backend received a request with path "/posts/7"
    When I send DELETE /json/7
    Then the response status is 404

  # MuleSoft: policies-included-traffic-management.adoc (routes.destinationPath; all upstream services of a route adhere to the same API contract)
  Scenario: route-weighted to Services on different paths is not translated, with the reason
    Given this MuleSoft export:
      """
      apiVersion: gateway.mulesoft.com/v1alpha1
      kind: ApiInstance
      metadata: {name: json-http}
      spec:
        address: http://0.0.0.0:8080/json
      ---
      apiVersion: gateway.mulesoft.com/v1alpha1
      kind: PolicyBinding
      metadata: {name: split}
      spec:
        targetRef: {name: json-http}
        policyRef: {name: route-weighted}
        config:
          routes:
          - {weight: 50, destinationPath: /v1, destinationRef: {name: products-api}}
          - {weight: 50, destinationPath: /v2, destinationRef: {name: products-api}}
      ---
      apiVersion: gateway.mulesoft.com/v1alpha1
      kind: Service
      metadata: {name: products-api}
      spec:
        address: https://products.internal.example.com:443/
      """
    When I import it
    Then the import exit code is 1
    And the import report lists "policy route-weighted (binding split)" as "not translated"
    And the import report mentions "different paths"
    And every imported bundle passes migrate-check

  # MuleSoft: policies-included-traffic-management-route.adoc (destinationRef.name: the Service configuration resource)
  @gateway-only
  Scenario: A route to a Service that is not in the export is not translated
    Given this MuleSoft export:
      """
      apiVersion: gateway.mulesoft.com/v1alpha1
      kind: ApiInstance
      metadata: {name: ingress-http}
      spec:
        address: http://0.0.0.0:8080/api
      ---
      apiVersion: gateway.mulesoft.com/v1alpha1
      kind: PolicyBinding
      metadata: {name: lost-route}
      spec:
        targetRef: {name: ingress-http}
        policyRef: {name: route}
        config:
          destinationRef: {name: nowhere}
      """
    When I import it
    Then the import exit code is 1
    And the import report lists "policy route (binding lost-route)" as "not translated"
    And the import report mentions "the Service `nowhere` it names is not in the export"

  # MuleSoft: policies-included-traffic-management.adoc (rules.headers: only requests that meet all of the header requirements are sent to this route)
  # MuleSoft: flex-local-configuration-reference-guide.adoc (spec.rules[#].headers: header names and value regular expressions)
  Scenario: A route rule on headers takes only the calls whose headers match
    Given this MuleSoft export:
      """
      apiVersion: gateway.mulesoft.com/v1alpha1
      kind: ApiInstance
      metadata: {name: json-http}
      spec:
        address: http://0.0.0.0:8080/json
      ---
      apiVersion: gateway.mulesoft.com/v1alpha1
      kind: PolicyBinding
      metadata: {name: beta-route}
      spec:
        targetRef: {name: json-http}
        policyRef: {name: route}
        config:
          destinationPath: /posts/
          destinationRef: {name: products-api}
        rules:
        - path: (.*)
          methods: GET|POST
          headers:
            x-test: true
            x-tenant: acme|globex
      ---
      apiVersion: gateway.mulesoft.com/v1alpha1
      kind: Service
      metadata: {name: products-api}
      spec:
        address: https://products.internal.example.com:443/
      """
    When I import it
    Then the import exit code is 0
    And the import report lists "policy route (binding beta-route)" as "translated"
    And every imported bundle passes migrate-check
    When I deploy the import to "test"
    And I send GET /json/7 with headers:
      | name     | value |
      | x-test   | true  |
      | x-tenant | acme  |
    Then the response status is 200
    And the backend received a request with path "/posts/7"
    When I send GET /json/7 with headers:
      | name     | value  |
      | x-test   | false  |
      | x-tenant | acme   |
    Then the response status is 404
    When I send GET /json/7 with headers:
      | name   | value |
      | x-test | true  |
    Then the response status is 404

  # MuleSoft: flex-local-configuration-reference-guide.adoc (spec.rules: the attributes of a rule apply in an AND fashion; headers)
  Scenario: A policy binding rule on a header applies the policy to those calls only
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
      metadata: {name: debug-headers}
      spec:
        targetRef: {name: orders}
        policyRef: {name: header-injection-flex}
        rules:
        - headers: {x-debug: "on"}
        config:
          outboundHeaders:
          - {key: x-debugged, value: "yes"}
      """
    When I import it
    Then the import exit code is 0
    And the import report lists "policy header-injection (binding debug-headers)" as "translated"
    And every imported bundle passes migrate-check
    When I deploy the import to "test"
    And I send GET /orders/1 with headers:
      | name    | value |
      | x-debug | on    |
    Then the response status is 200
    And the response header "x-debugged" is "yes"
    When I send GET /orders/1
    Then the response status is 200
    And the response header "x-debugged" is absent

  # MuleSoft: flex-local-publish-api-multiple-services.adoc (the configuration directory can contain multiple configuration files)
  # MuleSoft: policies-included-traffic-management-route.adoc (the ApiInstance, the PolicyBinding and the Service as three resources)
  Scenario: A directory whose files each hold one resource imports as one configuration
    Given the MuleSoft file "api.yaml":
      """
      apiVersion: gateway.mulesoft.com/v1alpha1
      kind: ApiInstance
      metadata: {name: ingress-http}
      spec:
        address: http://0.0.0.0:8080/api
      """
    And the MuleSoft file "route.yaml":
      """
      apiVersion: gateway.mulesoft.com/v1alpha1
      kind: PolicyBinding
      metadata: {name: ingress-route}
      spec:
        targetRef: {name: ingress-http}
        policyRef: {name: route}
        config:
          destinationPath: /orders
          destinationRef: {name: orders-svc}
        rules:
        - path: /v1(/.*)
      """
    And the MuleSoft file "service.yaml":
      """
      apiVersion: gateway.mulesoft.com/v1alpha1
      kind: Service
      metadata: {name: orders-svc}
      spec:
        address: https://orders.svc.local:443/
      """
    When I import the MuleSoft files as one directory
    Then the import exit code is 0
    And the import report lists "policy route (binding ingress-route)" as "translated"
    And every imported bundle passes migrate-check
    When I deploy the import to "test"
    And I send GET /api/v1/items
    Then the response status is 200
    And the backend received a request with path "/orders/items"

  @gateway-only
  Scenario: A file of bindings and services alone is refused, naming the API instance it needs
    Given the MuleSoft file "route.yaml":
      """
      apiVersion: gateway.mulesoft.com/v1alpha1
      kind: PolicyBinding
      metadata: {name: ingress-route}
      spec:
        targetRef: {name: ingress-http}
        policyRef: {name: route}
        config:
          destinationRef: {name: orders-svc}
      ---
      apiVersion: gateway.mulesoft.com/v1alpha1
      kind: Service
      metadata: {name: orders-svc}
      spec:
        address: https://orders.svc.local:443/
      """
    When I import the MuleSoft files as one directory
    Then the import fails
    And the import error mentions "1 PolicyBinding and 1 Service"
    And the import error mentions "the API instance `ingress-http`"
    And the import error mentions "import it with the file that defines"
