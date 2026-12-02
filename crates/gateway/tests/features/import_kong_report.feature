# The import report, end to end, on a realistic decK dump
# (compat/kong/shop.yaml). The three lists follow the rule migrate-check
# uses for bundles (docs/design/MIGRATION-KITS.md, rule 1). Expected values are from Kong's code (Kong/kong: the plugin's schema.lua and handler.lua,
# kong/db/schema/entities/) and its documentation source (Kong/developer.konghq.com), cited
# above each scenario.
Feature: import kong reports every object as translated, approximated or not translated

  # Kong: app/_kong_plugins/pre-function/index.md (Lua code per phase)
  # Kong: app/_kong_plugins/post-function/index.md
  @jump-kong-pre-function @jump-kong-post-function
  Scenario: A realistic export lists something in each list and exits 1
    Given the Kong export "compat/kong/shop.yaml"
    When I import it
    Then the import report lists "service orders" as "translated"
    And the import report lists "route orders-read" as "translated"
    And the import report lists "consumer shop-frontend" as "translated"
    And the import report lists "plugin cors (global)" as "translated"
    And the import report lists "plugin key-auth (service orders)" as "translated"
    And the import report lists "plugin rate-limiting (service orders)" as "approximated"
    And the import report lists "plugin pre-function (route orders-read)" as "not translated"
    And the import report lists "plugin post-function (route orders-write)" as "not translated"
    And the import report lists "plugin prometheus (global)" as "approximated"
    And the import report mentions "X-Tenant is required"
    And the import report mentions "2 credential(s)"
    And the import report does not mention "shop-frontend-key-2024"
    And the import exit code is 1
    And every imported bundle passes migrate-check

  # Kong: kong/plugins/key-auth/handler.lua (401 without a key)
  # Kong: kong/plugins/cors/handler.lua (a configured origin is sent back as written)
  # Kong: app/_gateway_entities/route.md (strip_path removes the matched prefix)
  Scenario: What was translated from the realistic export runs
    Given the Kong export "compat/kong/shop.yaml"
    When I import it
    And I deploy the import to "test"
    And I send GET /orders/12 with headers:
      | name   | value                  |
      | apikey | shop-frontend-key-2024 |
      | Origin | https://shop.example.com |
    Then the response status is 200
    And the response header "Access-Control-Allow-Origin" is "https://shop.example.com"
    And the gateway called the URL "https://orders.internal.example.com:443/api/v2/12"
    When I send GET /orders/12
    Then the response status is 401
