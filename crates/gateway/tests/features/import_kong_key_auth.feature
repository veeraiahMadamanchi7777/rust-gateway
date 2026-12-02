# Kong consumers and their key-auth credentials become developers, apps
# and imported keys with the same values; the key-auth plugin becomes
# VerifyAPIKey. Expected values are from Kong's code (Kong/kong: the plugin's schema.lua and handler.lua,
# kong/db/schema/entities/) and its documentation source (Kong/developer.konghq.com), cited
# above each scenario.
Feature: import kong translates consumers and key-auth

  Background:
    Given this Kong export:
      """
      _format_version: "3.0"
      services:
      - name: orders
        url: https://orders.internal.example.com
        routes:
        - {name: orders-route, paths: [/orders]}
        plugins:
        - name: key-auth
          config:
            key_names: [apikey]
            hide_credentials: true
            key_in_header: true
            key_in_query: true
            key_in_body: false
            run_on_preflight: true
            anonymous: null
      consumers:
      - username: alice
        custom_id: alice-001
        keyauth_credentials:
        - key: abc123
      - username: bob
        keyauth_credentials:
        - key: bob-key-1
        - key: bob-key-2
      """
    When I import it

  # Kong: kong/plugins/key-auth/handler.lua (401 "No API key found in request" without a key, 401 "Unauthorized" for an unknown one)
  # Kong: kong/plugins/key-auth/schema.lua (key_names defaults to apikey; key_in_header and key_in_query default to true)
  @jump-kong-key-auth
  Scenario: The key that worked on Kong works here, and a call without a key gets 401
    Then the import exit code is 0
    And the import report lists "plugin key-auth (service orders)" as "translated"
    And the import report lists "consumer alice" as "translated"
    And every imported bundle passes migrate-check
    When I deploy the import to "test"
    And I send GET /orders/1 with headers:
      | name   | value  |
      | apikey | abc123 |
    Then the response status is 200
    When I send GET /orders/1
    Then the response status is 401
    When I send GET /orders/1 with headers:
      | name   | value     |
      | apikey | not-a-key |
    Then the response status is 401

  # Kong: kong/plugins/key-auth/handler.lua (with key_in_query the key is read from the query string; hide_credentials clears the query argument)
  @jump-kong-key-auth
  Scenario: The key may also be sent as a query parameter
    When I deploy the import to "test"
    And I send GET /orders/1?apikey=bob-key-2
    Then the response status is 200
    And the backend received a request without the query parameter "apikey"

  # Kong: kong/plugins/key-auth/handler.lua (hide_credentials: kong.service.request.clear_header(name))
  @jump-kong-key-auth
  Scenario: With hide_credentials the key is not sent to the upstream
    When I deploy the import to "test"
    And I send GET /orders/1 with headers:
      | name   | value     |
      | apikey | bob-key-1 |
    Then the response status is 200
    And the backend received a request without the header "apikey"

  # The kit's rule: credentials are secrets and stay in the config files apply reads (docs/design/MIGRATION-KITS.md, rule 5)
  @gateway-only
  Scenario: Key values are written to the config files only
    Then the imported file "config/org/importKeys.json" contains "abc123"
    And no imported bundle contains "abc123"
    And the import report does not mention "abc123"
    And the import report mentions "3 credential(s)"

  # Apigee: docs.cloud.google.com/apigee/docs/reference/apis/apigee/rest/v1/organizations.developers.apps.keys/create ("Consumer keys and secrets can contain letters, numbers, underscores, and hyphens. No other special characters are allowed.")
  Scenario: A key the management API cannot hold, and other credentials, are named
    Given this Kong export:
      """
      _format_version: "3.0"
      consumers:
      - username: carol
        keyauth_credentials:
        - key: has.a.dot
        - key: fine-key
        basicauth_credentials:
        - {username: carol, password: secret-password}
      """
    When I import it
    Then the import report lists "consumer carol" as "approximated"
    And the import report mentions "`basicauth_credentials` was not translated"
    And the import report mentions "1 key holds characters"
    And the import report does not mention "has.a.dot"
    And the import report does not mention "secret-password"

  # Apigee: docs.cloud.google.com/apigee/docs/reference/apis/apigee/rest/v1/organizations.developers.apps.keys/create ("Consumer keys and secrets can contain letters, numbers, underscores, and hyphens. No other special characters are allowed.")
  # Kong: kong/plugins/key-auth/daos.lua (a key-auth credential's key is any string)
  Scenario: A key that is a JWT, as Supabase's are, cannot be an Apigee consumer key and is named with the reason
    Given this Kong export:
      """
      _format_version: "2.1"
      consumers:
      - username: anon
        keyauth_credentials:
        - key: eyJhbGciOiJIUzI1NiJ9.eyJyb2xlIjoiYW5vbiJ9.c2lnbmF0dXJl
        - key: $SUPABASE_PUBLISHABLE_KEY
      """
    When I import it
    Then the import report lists "consumer anon" as "approximated"
    And the import report mentions "2 keys hold characters Apigee does not accept in a consumer key"
    And the import report mentions "organizations.developers.apps.keys/create"
    And the import report mentions "1 looks like a placeholder"
    And the import report does not mention "eyJhbGci"
    And the import report does not mention "SUPABASE_PUBLISHABLE_KEY"
    And the imported file "config/org/developers.json" contains "anon@consumers.invalid"
