# Kong plugins are translated by jumps (docs/design/MIGRATION-KITS.md):
# the core places each plugin's policies by the plugin's scope. These
# pin the scopes with `cors`, the first jump. Expected values are from Kong's code (Kong/kong: the plugin's schema.lua and handler.lua,
# kong/db/schema/entities/) and its documentation source (Kong/developer.konghq.com), cited
# above each scenario.
Feature: import kong translates the cors plugin at every scope

  # Kong: kong/plugins/cors/handler.lua (a preflight is answered with 200; a single origin is sent as configured; methods and headers joined by ","; Access-Control-Max-Age from max_age)
  # Kong: app/_gateway_entities/plugin.md (Global scope: a global plugin "will be run on every request")
  @jump-kong-cors
  Scenario: A global cors plugin answers preflight requests for every service
    Given this Kong export:
      """
      _format_version: "3.0"
      plugins:
      - name: cors
        config:
          origins: [https://shop.example.com]
          methods: [GET, POST]
          headers: [Content-Type]
          max_age: 3600
      services:
      - name: orders
        url: https://orders.internal.example.com
        routes:
        - {name: orders-route, paths: [/orders]}
      """
    When I import it
    Then the import exit code is 0
    And the import report lists "plugin cors (global)" as "translated"
    And every imported bundle passes migrate-check
    And the imported file "config/env/test/flowhooks.json" contains "global-request"
    When I deploy the import to "test"
    And I send OPTIONS /orders/1 with headers:
      | name                          | value                    |
      | Origin                        | https://shop.example.com |
      | Access-Control-Request-Method | POST                     |
    Then the response status is 200
    And the response header "Access-Control-Allow-Origin" is "https://shop.example.com"
    And the response header "Access-Control-Allow-Methods" is "GET,POST"
    And the response header "Access-Control-Allow-Headers" is "Content-Type"
    And the response header "Access-Control-Max-Age" is "3600"
    And the backend received 0 requests
    When I send GET /orders/1 with headers:
      | name   | value                    |
      | Origin | https://shop.example.com |
    Then the response status is 200
    And the response header "Access-Control-Allow-Origin" is "https://shop.example.com"

  # Kong: app/_gateway_entities/plugin.md (Scoping plugins: a plugin scoped to a Gateway Service runs for that service only)
  @jump-kong-cors
  Scenario: A service's cors plugin applies to that service only
    Given this Kong export:
      """
      _format_version: "3.0"
      services:
      - name: orders
        url: https://orders.internal.example.com
        routes:
        - {name: orders-route, paths: [/orders]}
        plugins:
        - name: cors
          config: {origins: [https://shop.example.com], max_age: 600}
      - name: stock
        url: https://stock.internal.example.com
        routes:
        - {name: stock-route, paths: [/stock]}
      """
    When I import it
    Then the import report lists "plugin cors (service orders)" as "translated"
    And every imported bundle passes migrate-check
    When I deploy the import to "test"
    And I send GET /orders/1 with headers:
      | name   | value                    |
      | Origin | https://shop.example.com |
    Then the response header "Access-Control-Allow-Origin" is "https://shop.example.com"
    When I send GET /stock/1 with headers:
      | name   | value                    |
      | Origin | https://shop.example.com |
    Then the response status is 200
    And the response header "Access-Control-Allow-Origin" is absent

  # Kong: app/_gateway_entities/plugin.md (Scoping plugins: "if you apply a plugin to a single Route, that plugin will only trigger when a request matches the Route's specific path")
  @jump-kong-cors
  Scenario: A route's cors plugin applies to that route only
    Given this Kong export:
      """
      _format_version: "3.0"
      services:
      - name: orders
        url: https://orders.internal.example.com
        routes:
        - name: public
          paths: [/orders/public]
          plugins:
          - name: cors
            config: {origins: [https://shop.example.com], max_age: 600}
        - name: private
          paths: [/orders]
      """
    When I import it
    Then the import report lists "plugin cors (route public)" as "translated"
    And every imported bundle passes migrate-check
    When I deploy the import to "test"
    And I send GET /orders/public/1 with headers:
      | name   | value                    |
      | Origin | https://shop.example.com |
    Then the response header "Access-Control-Allow-Origin" is "https://shop.example.com"
    When I send GET /orders/1 with headers:
      | name   | value                    |
      | Origin | https://shop.example.com |
    Then the response status is 200
    And the response header "Access-Control-Allow-Origin" is absent

  # Kong: kong/plugins/cors/handler.lua (origins empty or `*`: Access-Control-Allow-Origin `*`; no Access-Control-Max-Age without max_age)
  # Kong: kong/plugins/cors/schema.lua (max_age has no default)
  @jump-kong-cors
  Scenario: The differences of a default cors plugin are stated
    Given this Kong export:
      """
      _format_version: "3.0"
      plugins:
      - name: cors
        config: {origins: ["*"], max_age: null, credentials: false, private_network: false}
      services:
      - name: orders
        url: https://orders.internal.example.com
        routes:
        - {name: orders-route, paths: [/orders]}
      """
    When I import it
    Then the import report lists "plugin cors (global)" as "approximated"
    And the import report mentions "the caller's origin"
    And the import report mentions "Access-Control-Max-Age"
    And the import exit code is 0
    And every imported bundle passes migrate-check

  # The kit's rule: configuration a jump does not read is named, never dropped (docs/design/MIGRATION-KITS.md, rule 1); private_network is a field of kong/plugins/cors/schema.lua
  @gateway-only
  Scenario: A field the jump does not translate is named in the report
    Given this Kong export:
      """
      _format_version: "3.0"
      plugins:
      - name: cors
        config: {origins: [https://shop.example.com], max_age: 60, private_network: true}
      services:
      - name: orders
        url: https://orders.internal.example.com
        routes:
        - {name: orders-route, paths: [/orders]}
      """
    When I import it
    Then the import report lists "plugin cors (global)" as "approximated"
    And the import report mentions "`private_network` was not translated"

  # The kit's rule: a plugin with no translation is named with its scope and makes the import exit 1 (docs/design/MIGRATION-KITS.md, rule 1)
  @gateway-only
  Scenario: A plugin with no translation is listed as not translated with its scope
    Given this Kong export:
      """
      _format_version: "3.0"
      services:
      - name: orders
        url: https://orders.internal.example.com
        routes:
        - name: orders-route
          paths: [/orders]
          plugins:
          - {name: some-custom-plugin, config: {}}
      """
    When I import it
    Then the import report lists "plugin some-custom-plugin (route orders-route)" as "not translated"
    And the import exit code is 1
    And every imported bundle passes migrate-check
