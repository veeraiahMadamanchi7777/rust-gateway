# Kong `acl` with the consumers' `acls` (their groups). The groups go to
# a key value map, `kong-acl-groups`, keyed by the consumer's app name and
# holding its groups as Kong writes them in X-Consumer-Groups
# (`admin, anon`); the plugin becomes a lookup in that map after the
# key check, a RaiseFault for a caller with no consumer (401) or not
# allowed (403), and the X-Consumer-Groups header. A group membership
# added later is an entry of that map, as it was a Kong `acls` entry.
# Fields and defaults: kong/plugins/acl/schema.lua; behaviour:
# kong/plugins/acl/handler.lua (Kong/kong) and
# app/_kong_plugins/acl/index.md (Kong/developer.konghq.com).
Feature: import kong translates acl and the consumers' groups

  Background:
    Given this Kong export:
      """
      _format_version: "2.1"
      consumers:
      - username: anon
        keyauth_credentials: [{key: anon-key}]
      - username: service_role
        keyauth_credentials: [{key: service-key}]
        acls: [{group: admin}, {group: ops}]
      - username: nobody
        keyauth_credentials: [{key: nobody-key}]
      acls:
      - consumer: anon
        group: anon
      services:
      - name: rest
        url: https://rest.internal.example.com
        routes:
        - {name: rest-all, paths: [/rest/v1/]}
        plugins:
        - {name: key-auth, config: {hide_credentials: false}}
        - name: acl
          config: {allow: [admin, anon]}
      - name: meta
        url: https://meta.internal.example.com
        routes:
        - {name: meta-all, paths: [/pg/]}
        plugins:
        - {name: key-auth, config: {hide_credentials: false}}
        - name: acl
          config: {hide_groups_header: true, allow: [admin]}
      - name: open
        url: https://open.internal.example.com
        routes:
        - {name: open-all, paths: [/open/]}
        plugins:
        - {name: key-auth}
        - name: acl
          config: {deny: [anon]}
      """
    When I import it

  # Kong: app/_kong_plugins/acl/index.md (an allow list of groups; "a comma separated list of groups that belong to the Consumer, for example `admin, pro_user`" in X-Consumer-Groups)
  # Kong: kong/plugins/acl/handler.lua (403 "You cannot consume this service" for a consumer in no allowed group)
  @jump-kong-acl
  Scenario: Consumers in an allowed group are let through with their groups; the others get 403, as Supabase's ACLs work
    Then the import exit code is 0
    And the import report lists "plugin acl (service rest)" as "translated"
    And the import report lists "consumer service_role" as "translated"
    And the import report lists "acls" as "translated"
    And the imported file "config/env/test/kvms.json" contains "kong-acl-groups"
    And every imported bundle passes migrate-check
    When I deploy the import to "test"
    And I send GET /rest/v1/items with headers:
      | name   | value       |
      | apikey | service-key |
    Then the response status is 200
    And the backend received a request with header "X-Consumer-Groups" equal to "admin, ops"
    When I send GET /rest/v1/items with headers:
      | name   | value    |
      | apikey | anon-key |
    Then the response status is 200
    When I send GET /rest/v1/items with headers:
      | name   | value      |
      | apikey | nobody-key |
    Then the response status is 403
    And the response body is:
      """
      {"message":"You cannot consume this service"}
      """

  # Kong: kong/plugins/acl/schema.lua (hide_groups_header: "prevents the `X-Consumer-Groups` header from being sent")
  @jump-kong-acl
  Scenario: With hide_groups_header the groups are not sent, and only the allowed group gets in
    When I deploy the import to "test"
    And I send GET /pg/tables with headers:
      | name   | value       |
      | apikey | service-key |
    Then the response status is 200
    And the backend received a request without the header "X-Consumer-Groups"
    When I send GET /pg/tables with headers:
      | name   | value    |
      | apikey | anon-key |
    Then the response status is 403

  # Kong: kong/plugins/acl/handler.lua (a deny list blocks the consumers in it; a consumer with no group is let through)
  @jump-kong-acl
  Scenario: A deny list refuses its groups and lets the others through
    When I deploy the import to "test"
    And I send GET /open/x with headers:
      | name   | value    |
      | apikey | anon-key |
    Then the response status is 403
    When I send GET /open/x with headers:
      | name   | value      |
      | apikey | nobody-key |
    Then the response status is 200

  # Kong: kong/plugins/acl/handler.lua (no authenticated consumer: 401)
  # Kong: app/_kong_plugins/acl/index.md ("you must also configure an authentication plugin ... before configuring the ACL plugin")
  @jump-kong-acl
  Scenario: Without an authentication plugin no caller is a consumer, and every call gets 401
    Given this Kong export:
      """
      _format_version: "3.0"
      consumers:
      - {username: alice, acls: [{group: admin}]}
      services:
      - name: orders
        url: https://orders.internal.example.com
        routes:
        - {name: orders-route, paths: [/orders]}
        plugins:
        - {name: acl, config: {allow: [admin]}}
      """
    When I import it
    Then the import report lists "plugin acl (service orders)" as "translated"
    And every imported bundle passes migrate-check
    When I deploy the import to "test"
    And I send GET /orders/1
    Then the response status is 401
    And the backend received 0 requests

  # Kong: app/_kong_plugins/acl/index.md (Dynamic allow and deny rules: allow_when and deny_when are CEL expressions)
  @jump-kong-acl
  Scenario: Rules written as CEL expressions are not translated
    Given this Kong export:
      """
      _format_version: "3.0"
      services:
      - name: orders
        url: https://orders.internal.example.com
        routes:
        - {name: orders-route, paths: [/orders]}
        plugins:
        - name: acl
          config: {allow_when: ['principal.metadata.tier == "partner"']}
      """
    When I import it
    Then the import report lists "plugin acl (service orders)" as "not translated"
    And the import report mentions "CEL"
