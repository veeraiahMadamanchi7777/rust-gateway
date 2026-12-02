# MuleSoft policies are translated by jumps (docs/design/MIGRATION-KITS.md):
# a Flex PolicyBinding (or an API instance's own `policies` list) applies
# to the whole API instance, or, with `rules`, to the calls whose path and
# methods match. The first jumps are the policies with a direct Apigee
# equivalent. The MuleSoft documentation could not be read from the build
# environment (docs.mulesoft.com is not on its network allowlist), so the
# scenarios are written from MuleSoft's documented behaviour as known and
# tagged @assumed; the configuration key names are the ones MuleSoft
# documents for each policy, as remembered.
@kit-mulesoft
Feature: import mulesoft translates policy bindings with jumps

  # MuleSoft: flex-local-configuration-reference-guide.adoc (PolicyBinding: targetRef, policyRef, spec.rules[#].path)
  # MuleSoft: policies-included-ip-blocklist.adoc (403 - IP is rejected; ipExpression default #[attributes.headers['x-forwarded-for']])
  # Corrected: the docs' default ipExpression reads X-Forwarded-For, so the binding without one is approximated, not translated
  @jump-mulesoft-ip-blocklist
  Scenario: A binding with a path rule applies to the calls under that path only
    Given this MuleSoft export:
      """
      apiVersion: gateway.mulesoft.com/v1alpha1
      kind: ApiInstance
      metadata: {name: orders}
      spec:
        address: http://0.0.0.0:8081/orders
        services:
          backend: {address: "https://orders.internal.example.com/v1"}
      ---
      apiVersion: gateway.mulesoft.com/v1alpha1
      kind: PolicyBinding
      metadata: {name: orders-admin-block}
      spec:
        targetRef: {kind: ApiInstance, name: orders}
        policyRef: {kind: Extension, name: ip-blocklist-flex}
        rules:
        - path: /admin/.*
        config:
          ips: [127.0.0.1]
      """
    When I import it
    Then the import exit code is 0
    And the import report lists "policy ip-blocklist (binding orders-admin-block)" as "approximated"
    And the import report mentions "X-Forwarded-For"
    And every imported bundle passes migrate-check
    When I deploy the import to "test"
    And I send GET /orders/admin/users
    Then the response status is 403
    When I send GET /orders/items/1
    Then the response status is 200
    And the gateway called the URL "https://orders.internal.example.com/v1/items/1"

  # MuleSoft: docs.mulesoft.com/gateway/latest/flex-local-apply-policies (rules: methods)
  # MuleSoft: docs.mulesoft.com/mule-gateway/policies-included-header-injection (inboundHeaders, outboundHeaders)
  @assumed @jump-mulesoft-header-injection
  # Assumed: MuleSoft docs not reachable from the build environment; inbound headers are added to the request, outbound headers to the response, and a methods rule narrows the binding to those methods
  Scenario: A binding with a methods rule applies to those methods only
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
      metadata: {name: orders-headers}
      spec:
        targetRef: {name: orders}
        policyRef: {name: header-injection-flex}
        rules:
        - methods: POST
        config:
          inboundHeaders:
          - {key: x-source, value: flex}
          outboundHeaders:
          - {key: x-served-by, value: gateway}
      """
    When I import it
    Then the import exit code is 0
    And the import report lists "policy header-injection (binding orders-headers)" as "translated"
    And every imported bundle passes migrate-check
    When I deploy the import to "test"
    And I send POST /orders/1 with body:
      """
      {}
      """
    Then the response status is 200
    And the backend received a request with header "x-source" equal to "flex"
    And the response header "x-served-by" is "gateway"
    When I send GET /orders/1
    Then the response status is 200
    And the response header "x-served-by" is absent

  # MuleSoft: docs.mulesoft.com/gateway/latest/flex-local-configure-api-instance (spec.policies)
  # MuleSoft: docs.mulesoft.com/mule-gateway/policies-included-header-injection (DataWeave values)
  @assumed @jump-mulesoft-header-injection
  # Assumed: MuleSoft docs not reachable from the build environment; an API instance's own policies apply to the whole instance, and a value may be a DataWeave expression reading a request header
  Scenario: An API instance's own policy list, with a value read from a request header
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
        - policyRef: {name: header-injection-flex}
          config:
            inboundHeaders:
            - {key: x-caller, value: "#[attributes.headers['x-user']]"}
      """
    When I import it
    Then the import report lists "policy header-injection (API instance orders)" as "translated"
    And every imported bundle passes migrate-check
    When I deploy the import to "test"
    And I send GET /orders/1 with headers:
      | name   | value |
      | x-user | ada   |
    Then the backend received a request with header "x-caller" equal to "ada"

  # MuleSoft: policies-included-header-injection.adoc (If the injected header already exists, the policy creates a new header without overriding the value of the existing one; content-type and three others are overwritten)
  @jump-mulesoft-header-injection
  Scenario: header-injection adds a value beside an existing header and overwrites Content-Type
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
        - policyRef: {name: header-injection-flex}
          config:
            inboundHeaders:
            - {key: x-source, value: flex}
            outboundHeaders:
            - {key: content-type, value: application/vnd.orders+json}
      """
    And the backend responds with the header "Content-Type" set to "application/json"
    When I import it
    Then the import exit code is 0
    And the import report lists "policy header-injection (API instance orders)" as "translated"
    And every imported bundle passes migrate-check
    When I deploy the import to "test"
    And I send GET /orders/1 with headers:
      | name     | value  |
      | x-source | client |
    Then the response status is 200
    And the backend received a request with header "x-source" equal to "client"
    And the response header "Content-Type" is "application/vnd.orders+json"

  # MuleSoft: policies-included-header-injection.adoc (inboundHeaders.key: a string or DataWeave expression for header name)
  @jump-mulesoft-header-injection
  Scenario: A header name written as DataWeave is not translated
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
        - policyRef: {name: header-injection-flex}
          config:
            inboundHeaders:
            - {key: "#['x-' ++ attributes.method]", value: "yes"}
      """
    When I import it
    Then the import exit code is 1
    And the import report lists "policy header-injection (API instance orders)" as "not translated"
    And the import report mentions "the header name"

  # MuleSoft: docs.mulesoft.com/mule-gateway/policies-included-header-removal (inboundHeaders, outboundHeaders)
  @assumed @jump-mulesoft-header-removal
  # Assumed: MuleSoft docs not reachable from the build environment; inbound headers are removed before the backend call, outbound headers before the response
  Scenario: header-removal removes request and response headers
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
        - policyRef: {name: header-removal-flex}
          config:
            inboundHeaders: [x-debug]
            outboundHeaders: [x-internal]
      """
    And the backend responds with the header "x-internal" set to "secret-host"
    When I import it
    Then the import report lists "policy header-removal (API instance orders)" as "translated"
    And every imported bundle passes migrate-check
    When I deploy the import to "test"
    And I send GET /orders/1 with headers:
      | name    | value |
      | x-debug | on    |
    Then the response status is 200
    And the backend received a request without the header "x-debug"
    And the response header "x-internal" is absent

  # MuleSoft: docs.mulesoft.com/mule-gateway/policies-included-ip-allowlist (ips, ipExpression)
  @assumed @jump-mulesoft-ip-allowlist
  # Assumed: MuleSoft docs not reachable from the build environment; only the listed addresses and CIDR ranges are let through, by the caller's address, and the others are answered 403
  Scenario: ip-allowlist lets the listed addresses through and refuses the others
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
      kind: ApiInstance
      metadata: {name: stock}
      spec:
        address: http://0.0.0.0:8081/stock
        services:
          backend: {address: "https://stock.internal.example.com"}
      ---
      apiVersion: gateway.mulesoft.com/v1alpha1
      kind: PolicyBinding
      metadata: {name: orders-allow}
      spec:
        targetRef: {name: orders}
        policyRef: {name: ip-allowlist-flex}
        config:
          ipExpression: "#[attributes.remoteAddress]"
          ips: [127.0.0.0/8, 192.168.1.10]
      ---
      apiVersion: gateway.mulesoft.com/v1alpha1
      kind: PolicyBinding
      metadata: {name: stock-allow}
      spec:
        targetRef: {name: stock}
        policyRef: {name: ip-allowlist-flex}
        config:
          ips: [10.0.0.0/8]
      """
    When I import it
    Then the import exit code is 0
    And the import report lists "policy ip-allowlist (binding orders-allow)" as "translated"
    And every imported bundle passes migrate-check
    When I deploy the import to "test"
    And I send GET /orders/1
    Then the response status is 200
    When I send GET /stock/1
    Then the response status is 403
    And the backend received 1 request

  # MuleSoft: policies-included-ip-blocklist.adoc (ipExpression default #[attributes.headers['x-forwarded-for']]: the starting address of the header; ranges by octets such as 192.168)
  @jump-mulesoft-ip-blocklist
  Scenario: ip-blocklist without ipExpression checks the first address of X-Forwarded-For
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
        - policyRef: {name: ip-blocklist-flex}
          config:
            ips: ["192.168.2", "10.1.2.3"]
      """
    When I import it
    Then the import exit code is 0
    And the import report lists "policy ip-blocklist (API instance orders)" as "approximated"
    And the import report mentions "without an X-Forwarded-For header"
    And every imported bundle passes migrate-check
    When I deploy the import to "test"
    And I send GET /orders/1 with headers:
      | name            | value                 |
      | X-Forwarded-For | 192.168.2.7, 10.0.0.1 |
    Then the response status is 403
    When I send GET /orders/1 with headers:
      | name            | value    |
      | X-Forwarded-For | 10.1.2.3 |
    Then the response status is 403
    When I send GET /orders/1 with headers:
      | name            | value    |
      | X-Forwarded-For | 10.1.2.4 |
    Then the response status is 200
    When I send GET /orders/1
    Then the response status is 200

  # MuleSoft: docs.mulesoft.com/mule-gateway/policies-included-ip-allowlist (ipExpression)
  @assumed @jump-mulesoft-ip-allowlist
  # Assumed: MuleSoft docs not reachable from the build environment; ipExpression may read the address from a header instead of the connection
  Scenario: ip-allowlist reads the address from the header its ipExpression names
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
        - policyRef: {name: ip-allowlist-flex}
          config:
            ipExpression: "#[attributes.headers['x-client-ip']]"
            ips: [10.1.2.3]
      """
    When I import it
    Then the import report lists "policy ip-allowlist (API instance orders)" as "translated"
    And every imported bundle passes migrate-check
    When I deploy the import to "test"
    And I send GET /orders/1 with headers:
      | name        | value    |
      | x-client-ip | 10.1.2.3 |
    Then the response status is 200
    When I send GET /orders/1 with headers:
      | name        | value    |
      | x-client-ip | 10.9.9.9 |
    Then the response status is 403

  # MuleSoft: docs.mulesoft.com/mule-gateway/policies-included-cors (publicResource, originGroups)
  @assumed @jump-mulesoft-cors
  # Assumed: MuleSoft docs not reachable from the build environment; with publicResource false only the origin groups' origins are allowed, and a preflight is answered by the gateway with the group's methods, headers and max age
  Scenario: cors with an origin group answers preflight requests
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
      metadata: {name: orders-cors}
      spec:
        targetRef: {name: orders}
        policyRef: {name: cors-flex}
        config:
          publicResource: false
          supportCredentials: false
          originGroups:
          - origins: [https://shop.example.com]
            accessControlMaxAge: 600
            allowedMethods:
            - {methodName: GET, isAllowed: true}
            - {methodName: POST, isAllowed: true}
            - {methodName: DELETE, isAllowed: false}
            headers: [Content-Type]
            exposedHeaders: [x-request-id]
      """
    When I import it
    Then the import exit code is 0
    And the import report lists "policy cors (binding orders-cors)" as "translated"
    And every imported bundle passes migrate-check
    When I deploy the import to "test"
    And I send OPTIONS /orders/1 with headers:
      | name                          | value                    |
      | Origin                        | https://shop.example.com |
      | Access-Control-Request-Method | POST                     |
    Then the response status is 200
    And the response header "Access-Control-Allow-Origin" is "https://shop.example.com"
    And the response header "Access-Control-Allow-Methods" is "GET,POST"
    And the response header "Access-Control-Allow-Headers" is "Content-Type"
    And the response header "Access-Control-Max-Age" is "600"
    And the backend received 0 requests
    When I send GET /orders/1 with headers:
      | name   | value                    |
      | Origin | https://shop.example.com |
    Then the response status is 200
    And the response header "Access-Control-Allow-Origin" is "https://shop.example.com"
    And the response header "Access-Control-Expose-Headers" is "x-request-id"

  # MuleSoft: policies-included-cors.adoc (originGroups.origins.accessControlMaxAge default 30; allowedMethods default CONNECT, DELETE, GET, OPTIONS, PATCH, POST, PUT, TRACE)
  @jump-mulesoft-cors
  Scenario: An origin group without a max age or methods takes MuleSoft's documented defaults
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
        - policyRef: {name: cors-flex}
          config:
            publicResource: false
            originGroups:
            - origins: [https://shop.example.com]
              headers: [Content-Type]
      """
    When I import it
    Then the import exit code is 0
    And the import report lists "policy cors (API instance orders)" as "translated"
    And every imported bundle passes migrate-check
    When I deploy the import to "test"
    And I send OPTIONS /orders/1 with headers:
      | name                          | value                    |
      | Origin                        | https://shop.example.com |
      | Access-Control-Request-Method | TRACE                    |
    Then the response status is 200
    And the response header "Access-Control-Allow-Methods" is "CONNECT,DELETE,GET,OPTIONS,PATCH,POST,PUT,TRACE"
    And the response header "Access-Control-Max-Age" is "30"
    And the backend received 0 requests

  # MuleSoft: policies-included-cors.adoc (publicResource default true; Public Resources and Groups: a public resource mirrors the preflight data in the response)
  # Corrected: mirroring the caller's origin is what MuleSoft documents, so the policy is translated, not approximated
  @jump-mulesoft-cors
  Scenario: A public cors resource mirrors the preflight request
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
        - policyRef: {name: cors-flex}
          config: {publicResource: true}
      """
    When I import it
    Then the import report lists "policy cors (API instance orders)" as "translated"
    And every imported bundle passes migrate-check
    When I deploy the import to "test"
    And I send GET /orders/1 with headers:
      | name   | value                   |
      | Origin | https://any.example.com |
    Then the response status is 200
    And the response header "Access-Control-Allow-Origin" is "https://any.example.com"
    When I send OPTIONS /orders/1 with headers:
      | name                          | value                   |
      | Origin                        | https://any.example.com |
      | Access-Control-Request-Method | PATCH                   |
    Then the response status is 200
    And the response header "Access-Control-Allow-Methods" is "PATCH"

  # MuleSoft: policies-included-json-threat-protection.adoc (400 - Bad Request; maxContainerDepth, maxArrayElementCount; -1 means no limit; the Players example has a container depth of 3)
  # Corrected: the kit now answers MuleSoft's documented 400, so the policy is translated, not approximated
  @jump-mulesoft-json-threat-protection
  Scenario: json-threat-protection refuses a body nested deeper than allowed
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
        - policyRef: {name: json-threat-protection-flex}
          config:
            maxContainerDepth: 3
            maxStringValueLength: -1
            maxObjectEntryNameLength: -1
            maxObjectEntryCount: -1
            maxArrayElementCount: 3
      """
    And the request header "Content-Type" is "application/json"
    When I import it
    Then the import report lists "policy json-threat-protection (API instance orders)" as "translated"
    And every imported bundle passes migrate-check
    When I deploy the import to "test"
    And I send POST /orders/1 with body:
      """
      {"a": {"b": [1, 2]}}
      """
    Then the response status is 200
    When I send POST /orders/1 with body:
      """
      {"a": {"b": {"c": [1]}}}
      """
    Then the response status is 400
    And the fault name is "ExecutionFailed"
    And the backend received 1 request

  # MuleSoft: policies-included-xml-threat-protection.adoc (400 - Bad Request; maxNodeDepth, maxChildCount; -1 means no limit)
  # Corrected: the kit now answers MuleSoft's documented 400, so the policy is translated, not approximated
  @jump-mulesoft-xml-threat-protection
  Scenario: xml-threat-protection refuses a body with more children than allowed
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
        - policyRef: {name: xml-threat-protection-flex}
          config:
            maxNodeDepth: 5
            maxAttributeCountPerElement: -1
            maxChildCount: 2
            maxTextLength: -1
            maxAttributeLength: -1
            maxCommentLength: -1
      """
    And the request header "Content-Type" is "application/xml"
    When I import it
    Then the import report lists "policy xml-threat-protection (API instance orders)" as "translated"
    And every imported bundle passes migrate-check
    When I deploy the import to "test"
    And I send POST /orders/1 with body:
      """
      <order><item/><item/></order>
      """
    Then the response status is 200
    When I send POST /orders/1 with body:
      """
      <order><item/><item/><item/></order>
      """
    Then the response status is 400
    And the fault name is "ExecutionFailed"

  @assumed
  # Assumed: a binding whose API instance is not in the export is named with the reason (docs/design/MIGRATION-KITS.md, rule 1)
  Scenario: A binding to an API instance that is not in the export is not translated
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
      metadata: {name: lost}
      spec:
        targetRef: {name: payments}
        policyRef: {name: cors-flex}
        config: {}
      """
    When I import it
    Then the import exit code is 1
    And the import report lists "policy cors (binding lost)" as "not translated"
    And the import report mentions "the API instance `payments` it names is not in the export"
