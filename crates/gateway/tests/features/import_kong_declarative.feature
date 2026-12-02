# What a declarative file holds besides Kong's entities: decK's and
# Kong's own keys (`_comment`, `_ignore`, `_info`, `_plugin_configs`),
# read as Kong reads them. Sources: Kong's documentation source
# (Kong/developer.konghq.com).
Feature: import kong reads the keys of the declarative format

  # Kong: app/deck/dbless-vs-deck.md (`_comment`, `_ignore`: "Kong ignores this field. Can appear on any entity, including the root object.")
  Scenario: Comments and ignored data on any entity are not reported
    Given this Kong export:
      """
      _format_version: "2.1"
      _transform: true
      _comment: the whole file
      _ignore: [kept for the operators]
      services:
      - name: orders
        _comment: 'Orders: /orders/* -> https://orders.internal.example.com/*'
        _ignore: [ticket-123]
        url: https://orders.internal.example.com
        routes:
        - name: orders-route
          _comment: the only route
          paths: [/orders]
          plugins:
          - {name: cors, _comment: open to the shop, config: {origins: [https://shop.example.com], max_age: 60}}
      consumers:
      - username: alice
        _comment: a consumer
        keyauth_credentials: [{key: alice-key}]
      """
    When I import it
    Then the import exit code is 0
    And the import report lists "service orders" as "translated"
    And the import report lists "route orders-route" as "translated"
    And the import report lists "consumer alice" as "translated"
    And the import report lists "plugin cors (route orders-route)" as "translated"
    And the import report does not mention "_comment"
    And the import report does not mention "_ignore"
    And every imported bundle passes migrate-check

  # Kong: app/deck/gateway/deduplicate.md (a plugin's `_config` names an entry of `_plugin_configs`; "Specific values set for entities take precedence over values defined in `_plugin_configs`")
  @jump-kong-rate-limiting
  Scenario: A plugin's configuration shared through _plugin_configs is translated with the plugin's own values on top
    Given this Kong export:
      """
      _format_version: "3.0"
      _plugin_configs:
        orders-limit:
          minute: 100
          limit_by: ip
          policy: local
          hide_client_headers: true
      services:
      - name: orders
        url: https://orders.internal.example.com
        routes:
        - {name: orders-route, paths: [/orders]}
        plugins:
        - name: rate-limiting
          _config: orders-limit
          config: {minute: 2}
      """
    When I import it
    Then the import exit code is 0
    And the import report lists "plugin rate-limiting (service orders)" as "translated"
    And the import report does not mention "_plugin_configs"
    And every imported bundle passes migrate-check
    When I deploy the import to "test"
    And I send GET /orders/1 3 times
    Then the response statuses were "200, 200, 429"

  # Kong: app/deck/gateway/deduplicate.md (`_config` names an entry of `_plugin_configs`)
  Scenario: A plugin naming a shared configuration that is not in the file is not translated
    Given this Kong export:
      """
      _format_version: "3.0"
      services:
      - name: orders
        url: https://orders.internal.example.com
        routes:
        - {name: orders-route, paths: [/orders]}
        plugins:
        - {name: rate-limiting, _config: missing-limit}
      """
    When I import it
    Then the import exit code is 1
    And the import report lists "plugin rate-limiting (service orders)" as "not translated"
    And the import report mentions "`missing-limit`"

  # Kong: app/deck/dbless-vs-deck.md (`_info.defaults`: "Default values applied to entities during sync."; `_info.select_tags` only filters what decK syncs)
  Scenario: Defaults decK fills into entities are named, not applied
    Given this Kong export:
      """
      _format_version: "3.0"
      _info:
        select_tags: [managed-by-deck]
        defaults:
          service: {connect_timeout: 30000}
      services:
      - name: orders
        url: https://orders.internal.example.com
        routes:
        - {name: orders-route, paths: [/orders]}
      """
    When I import it
    Then the import exit code is 1
    And the import report lists "_info.defaults" as "not translated"
    And the import report lists "service orders" as "translated"
