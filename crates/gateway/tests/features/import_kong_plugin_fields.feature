# The fields every Kong plugin has besides its `config` (Kong's plugin
# entity: kong/db/schema/entities/plugins.lua in Kong/kong, and the plugin
# entity's documentation, app/_gateway_entities/plugin.md in
# Kong/developer.konghq.com). Real declarative files set them on plugins
# that have a translation; they decide whether, where and in which order
# the plugin runs, so each is either honoured or reported.
Feature: import kong reads the fields every plugin has

  # Kong: kong/db/schema/typedefs.lua (protocols: the default is every HTTP-subsystem protocol, grpc, grpcs, http, https)
  # Kong: app/_gateway_entities/plugin.md (Plugin precedence: "The instance name itself doesn't affect processing")
  @jump-kong-rate-limiting
  Scenario: A plugin limited to http and https, with an instance name and tags, is translated as if they were not there
    Given this Kong export:
      """
      _format_version: "3.0"
      services:
      - name: orders
        url: https://orders.internal.example.com
        routes:
        - {name: orders-route, paths: [/orders]}
        plugins:
        - name: rate-limiting
          id: 5d3a8f0e-1b7c-4b1e-9d0a-0c6f7d1e2a33
          instance_name: orders-limit
          tags: [team-orders]
          enabled: true
          protocols: [http, https]
          config: {minute: 2, limit_by: ip, policy: local, hide_client_headers: true}
      """
    When I import it
    Then the import exit code is 0
    And the import report lists "plugin rate-limiting (service orders)" as "translated"
    And the import report does not mention "protocols"
    And every imported bundle passes migrate-check
    When I deploy the import to "test"
    And I send GET /orders/1 3 times
    Then the response statuses were "200, 200, 429"

  # Kong: kong/db/schema/typedefs.lua (protocols: the plugin runs only for calls of the listed protocols)
  @assumed
  # Assumed: this gateway serves HTTP and HTTPS only (MIGRATION-KITS.md, G5), so a plugin limited to other protocols never runs here, as it never ran on HTTP calls in Kong
  Scenario: A plugin limited to gRPC never runs on what this gateway serves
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
          protocols: [grpc, grpcs]
          config: {key_names: [apikey]}
      """
    When I import it
    Then the import exit code is 0
    And the import report lists "plugin key-auth (service orders)" as "translated"
    And the import report mentions "runs only for `grpc`, `grpcs` calls"
    And no imported bundle contains "VerifyAPIKey"
    And every imported bundle passes migrate-check

  # Kong: kong/db/schema/entities/plugins.lua (enabled: "Whether the plugin is applied.")
  Scenario: A disabled plugin is reported as disabled and nothing is written for it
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
          enabled: false
          config: {key_names: [apikey]}
      """
    When I import it
    Then the import exit code is 0
    And the import report lists "plugin key-auth (service orders)" as "translated"
    And the import report mentions "disabled in Kong"
    And no imported bundle contains "VerifyAPIKey"
    When I deploy the import to "test"
    And I send GET /orders/1
    Then the response status is 200

  # Kong: app/_gateway_entities/plugin.md (Dynamic plugin ordering: `ordering` runs a plugin before or after others in the access phase)
  Scenario: A plugin with its own ordering is approximated
    Given this Kong export:
      """
      _format_version: "3.0"
      services:
      - name: orders
        url: https://orders.internal.example.com
        routes:
        - {name: orders-route, paths: [/orders]}
        plugins:
        - name: rate-limiting
          ordering:
            before:
              access: [key-auth]
          config: {minute: 5, limit_by: ip, hide_client_headers: true}
      """
    When I import it
    Then the import exit code is 0
    And the import report lists "plugin rate-limiting (service orders)" as "approximated"
    And the import report mentions "`ordering` was not translated"
    And every imported bundle passes migrate-check

  # Kong: app/_gateway_entities/plugin.md (Conditional plugin execution: `condition` is a CEL expression; the plugin is skipped when it does not match)
  Scenario: A plugin that runs on a condition is not translated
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
          condition: route.name != "health"
          config: {key_names: [apikey]}
      """
    When I import it
    Then the import exit code is 1
    And the import report lists "plugin key-auth (service orders)" as "not translated"
    And the import report mentions "CEL"
    And no imported bundle contains "VerifyAPIKey"

  # Kong: app/_gateway_entities/partial.md (a Partial holds shared settings, such as Redis, that plugins link to)
  Scenario: A rate limit whose Redis settings are in a partial is approximated as one with its own
    Given this Kong export:
      """
      _format_version: "3.0"
      partials:
      - name: shared-redis
        type: redis-ee
        config: {host: redis.internal, port: 6379}
      services:
      - name: orders
        url: https://orders.internal.example.com
        routes:
        - {name: orders-route, paths: [/orders]}
        plugins:
        - name: rate-limiting
          partials:
          - name: shared-redis
          config: {minute: 5, limit_by: ip, policy: redis, hide_client_headers: true}
      """
    When I import it
    Then the import exit code is 0
    And the import report lists "plugin rate-limiting (service orders)" as "approximated"
    And the import report mentions "Redis settings are not used"
    And the import report does not mention "`partials` was not translated"
    And the import report lists "partials" as "translated"
    And every imported bundle passes migrate-check
