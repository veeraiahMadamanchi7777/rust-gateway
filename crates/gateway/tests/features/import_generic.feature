# `rust-gateway import generic` is this gateway's own tooling: the plain
# "name, base path, upstream URL" form that tools/migration/migrate.py
# read as `generic` (docs/design/MIGRATION-KITS.md, phase K0).
@gateway-only
Feature: import translates the generic form into Apigee bundles
  The output is an ordinary Apigee bundle: migrate-check finds nothing
  unsupported in it, and it deploys and answers like any other.

  Scenario: One API with a base path and an upstream URL answers through the gateway
    Given this generic export:
      """
      name: orders
      base_path: /orders
      upstream: https://orders.internal.example.com/v1
      """
    When I import it
    Then the import exit code is 0
    And the import report lists "API orders" as "translated"
    And every imported bundle passes migrate-check
    And the imported file "orders/apiproxy/proxies/default.xml" contains "<BasePath>/orders</BasePath>"
    And the imported file "orders/apiproxy/targets/default.xml" contains "<URL>https://orders.internal.example.com/v1</URL>"
    When I deploy the import to "test"
    And I send GET /orders/42
    Then the response status is 200
    And the gateway called the URL "https://orders.internal.example.com/v1/42"

  Scenario: A list of APIs becomes one bundle each
    Given this generic export:
      """
      - {name: orders, base_path: /orders, upstream: "https://orders.internal.example.com"}
      - {name: stock, base_path: /stock, upstream: "https://stock.internal.example.com/api"}
      """
    When I import it
    Then the import report lists "API stock" as "translated"
    And every imported bundle passes migrate-check
    When I deploy the import to "test"
    And I send GET /stock/items
    Then the response status is 200
    And the gateway called the URL "https://stock.internal.example.com/api/items"

  Scenario: A field the generic form does not have is refused, not ignored
    Given this generic export:
      """
      name: orders
      base_path: /orders
      upstream: https://orders.internal.example.com
      plugins: [{name: key-auth}]
      """
    When I import it
    Then the import fails

  Scenario: A base path that is not a literal path is refused
    Given this generic export:
      """
      name: orders
      base_path: /orders/{id}
      upstream: https://orders.internal.example.com
      """
    When I import it
    Then the import fails
