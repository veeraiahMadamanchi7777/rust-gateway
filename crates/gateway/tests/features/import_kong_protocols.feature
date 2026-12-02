# Services and routes this gateway cannot serve: other protocols than
# HTTP and HTTPS (MIGRATION-KITS.md, G5) and routes of the expressions
# router. "Approximated" means the translation deploys and behaves nearly
# the same; these do not, so they are not translated, with what belongs
# to them. Sources: Kong's schemas (Kong/kong,
# kong/db/schema/entities/{services,routes}.lua) and Kong's documentation
# source (Kong/developer.konghq.com).
Feature: import kong does not translate what this gateway cannot serve

  # Kong: kong/db/schema/entities/services.lua (protocol: one of Kong's protocols, ws and wss among them; default http)
  # Kong: app/_gateway_entities/service.md (a Gateway Service's protocol is how Kong talks to the upstream)
  @assumed
  # Assumed: this gateway proxies HTTP and HTTPS only (MIGRATION-KITS.md, G5: WebSocket, gRPC and TCP proxying are not planned)
  Scenario: A WebSocket service is not translated, nor are its routes and plugins
    Given this Kong export:
      """
      _format_version: "2.1"
      services:
      - name: realtime
        url: http://realtime.internal.example.com:4000/socket
        protocol: ws
        routes:
        - {name: realtime-route, strip_path: true, paths: [/realtime/v1/]}
        plugins:
        - {name: key-auth, config: {hide_credentials: false}}
      - name: orders
        url: https://orders.internal.example.com
        routes:
        - {name: orders-route, paths: [/orders]}
      """
    When I import it
    Then the import exit code is 1
    And the import report lists "service realtime" as "not translated"
    And the import report mentions "`ws`"
    And the import report lists "route realtime-route" as "not translated"
    And the import report lists "plugin key-auth (service realtime)" as "not translated"
    And the import report lists "service orders" as "translated"
    And every imported bundle passes migrate-check
    When I deploy the import to "test"
    And I send GET /realtime/v1/websocket
    Then the response status is 404
    When I send GET /orders/1
    Then the response status is 200

  # Kong: kong/db/schema/entities/routes.lua (expression: "The route expression."; it replaces paths, methods and hosts)
  # Kong: app/_gateway_entities/route.md (Configuration formats: the expressions router)
  Scenario: A route of the expressions router is not translated, so it takes no call
    Given this Kong export:
      """
      _format_version: "3.0"
      services:
      - name: rest
        url: https://rest.internal.example.com
        routes:
        - name: rest-root
          expression: 'http.path == "/rest/v1/"'
        - {name: rest-all, paths: [/rest/v1/items]}
      """
    When I import it
    Then the import exit code is 1
    And the import report lists "route rest-root" as "not translated"
    And the import report mentions "http.path == "
    And the import report lists "route rest-all" as "translated"
    And every imported bundle passes migrate-check
    When I deploy the import to "test"
    And I send GET /rest/v1/
    Then the response status is 404
    When I send GET /rest/v1/items
    Then the response status is 200

  # Kong: kong/db/schema/entities/routes.lua (protocols: http and https by default; grpc, grpcs, tcp, tls, udp, tls_passthrough otherwise)
  @assumed
  # Assumed: this gateway proxies HTTP and HTTPS only (MIGRATION-KITS.md, G5)
  Scenario: A gRPC route is not translated
    Given this Kong export:
      """
      _format_version: "3.0"
      services:
      - name: greeter
        url: https://greeter.internal.example.com
        routes:
        - {name: greeter-grpc, protocols: [grpc, grpcs], paths: [/hello.HelloService/]}
      """
    When I import it
    Then the import exit code is 1
    And the import report lists "route greeter-grpc" as "not translated"
    And the import report mentions "`grpc`, `grpcs`"
    And the import report lists "service greeter" as "not translated"

  # Kong: kong/db/schema/entities/routes.lua (https_redirect_status_code: "The status code Kong responds with when all properties of a Route match except the protocol"; default 426)
  Scenario: A redirect status on a route that takes HTTP and HTTPS changes nothing
    Given this Kong export:
      """
      _format_version: "3.0"
      services:
      - name: orders
        url: https://orders.internal.example.com
        routes:
        - {name: orders-route, paths: [/orders], protocols: [http, https], https_redirect_status_code: 301,
           regex_priority: 0, preserve_host: false, request_buffering: true, response_buffering: true}
      """
    When I import it
    Then the import exit code is 0
    And the import report lists "route orders-route" as "translated"
    And the import report does not mention "https_redirect_status_code"

  # Kong: kong/db/schema/entities/routes.lua (https_redirect_status_code: Kong answers it when only the protocol does not match)
  @assumed
  # Assumed: this kit leaves which listener serves a route to the environment, so an HTTPS-only route also takes plain HTTP calls here
  Scenario: A route that takes HTTPS only is approximated, with the status Kong answers plain HTTP with
    Given this Kong export:
      """
      _format_version: "3.0"
      services:
      - name: orders
        url: https://orders.internal.example.com
        routes:
        - {name: orders-route, paths: [/orders], protocols: [https], https_redirect_status_code: 301}
      """
    When I import it
    Then the import exit code is 0
    And the import report lists "route orders-route" as "approximated"
    And the import report mentions "301"
    And every imported bundle passes migrate-check
