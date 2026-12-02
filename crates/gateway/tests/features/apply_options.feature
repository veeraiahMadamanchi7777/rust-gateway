# The Apigee Maven config plugin's `apigee.config.options` (README, "Options"):
#   none   - No action (default)
#   create - Create when not found. Pre-existing config is NOT updated even if it is different.
#   update - Update when found; create when not found, updates individual entries for kvms.
#   delete - Delete all config listed in edge.json.
#   sync   - Delete and recreate.
# Read from raw.githubusercontent.com/apigee/apigee-config-maven-plugin/master/README.md.
Feature: apply takes the config plugin's create, update, delete, sync and none options

  Background:
    Given the Apigee config file "env/test/targetServers.json":
      """
      [{"name": "backend", "host": "one.example.com", "port": 443, "isEnabled": true}]
      """
    And the Apigee config file "env/test/kvms.json":
      """
      [{"name": "settings", "entry": [{"name": "color", "value": "blue"}]}]
      """
    And the Apigee config file "org/apiProducts.json":
      """
      [{"name": "gold", "displayName": "Gold", "approvalType": "auto",
        "apiResources": ["/"], "environments": ["test"]}]
      """
    When I apply the Apigee config files
    Then the apply succeeds
    When I call the management API PUT /environments/test/targetservers/backend with body:
      """
      {"name": "backend", "host": "two.example.com", "port": 443, "isEnabled": true}
      """
    And I call the management API POST /environments/test/keyvaluemaps/settings/entries with body:
      """
      {"name": "extra", "value": "added by hand"}
      """

  # Apigee: apigee-config-maven-plugin README (Options: create)
  Scenario: create leaves what exists as it is
    When I apply the Apigee config files with the option "create"
    Then the apply succeeds
    When I call the management API GET /environments/test/targetservers/backend
    Then the management API JSON at "host" is "two.example.com"
    When I call the management API GET /apiproducts/gold
    Then the management API status is 200

  # Apigee: apigee-config-maven-plugin README (Options: update)
  Scenario: update replaces what exists and writes the listed map entries
    When I apply the Apigee config files with the option "update"
    Then the apply succeeds
    When I call the management API GET /environments/test/targetservers/backend
    Then the management API JSON at "host" is "one.example.com"
    When I call the management API GET /environments/test/keyvaluemaps/settings/entries/extra
    Then the management API status is 200

  # Apigee: apigee-config-maven-plugin README (Options: delete)
  Scenario: delete removes everything the configuration lists
    When I apply the Apigee config files with the option "delete"
    Then the apply succeeds
    When I call the management API GET /environments/test/targetservers/backend
    Then the management API status is 404
    When I call the management API GET /environments/test/keyvaluemaps/settings/entries/color
    Then the management API status is 404
    When I call the management API GET /apiproducts/gold
    Then the management API status is 404

  # Apigee: apigee-config-maven-plugin README (Options: sync)
  Scenario: sync deletes and recreates, so what was added by hand goes
    When I apply the Apigee config files with the option "sync"
    Then the apply succeeds
    When I call the management API GET /environments/test/targetservers/backend
    Then the management API JSON at "host" is "one.example.com"
    When I call the management API GET /environments/test/keyvaluemaps/settings/entries/color
    Then the management API status is 200
    When I call the management API GET /environments/test/keyvaluemaps/settings/entries/extra
    Then the management API status is 404

  # Apigee: apigee-config-maven-plugin README (Options: none)
  Scenario: none does nothing
    When I apply the Apigee config files with the option "none"
    Then the apply succeeds
    When I call the management API GET /environments/test/targetservers/backend
    Then the management API JSON at "host" is "two.example.com"

  # Apigee: apigee-config-maven-plugin README (Options: delete)
  Scenario: delete twice succeeds: what is already gone is not an error
    When I apply the Apigee config files with the option "delete"
    And I apply the Apigee config files with the option "delete"
    Then the apply succeeds
