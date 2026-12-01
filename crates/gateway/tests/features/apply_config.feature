# `rust-gateway apply` reads what the Apigee Maven config plugin reads. Its
# documentation is the plugin's README and samples, not docs.cloud.google.com:
# https://github.com/apigee/apigee-config-maven-plugin (read from
# raw.githubusercontent.com). compat/edge-config holds files shaped like its
# samples (see the README there).
Feature: apply loads the Apigee Maven config plugin's configuration

  # Apigee: apigee-config-maven-plugin README#single-file-config-structure---edgejson
  Rule: The single-file form, edge.json

    Background:
      Given the Apigee bundle "compat/sf-security" is deployed to "test"
      When I apply the Apigee config "compat/edge-config/single/edge.json"
      Then the apply succeeds

    Scenario: orgConfig holds API products, developers and their apps
      When I call the management API GET /apiproducts/EchoProduct
      Then the management API JSON at "quota" is "10000"
      When I call the management API GET /developers/john@example.com/apps/coolechoapp
      Then the management API status is 200
      And the management API JSON at "callbackUrl" is "http://coolapp.com"

    Scenario: envConfig holds each environment's target servers and key value maps
      When I call the management API GET /environments/test/targetservers/ESBTarget
      Then the management API JSON at "host" is "enterprise.com"
      When I call the management API GET /environments/test/keyvaluemaps/backend_account_config/entries/PREFIX
      Then the management API JSON at "value" is "EXMPL"

    Scenario: An organization key value map and a proxy's key value map are written
      When I call the management API GET /keyvaluemaps/org_config/entries/REGION
      Then the management API JSON at "value" is "eu"
      When I call the management API GET /apis/forecastweatherapi/keyvaluemaps/proxy_config/entries/UNITS
      Then the management API JSON at "value" is "metric"

    # The plugin's edge.json sample names the hook point `name` and writes
    # continueOnError as a string.
    Scenario: A flow hook is attached
      When I call the management API GET /environments/test/flowhooks/PreProxyFlowHook
      Then the management API JSON at "sharedFlow" is "sf-security"
      And the management API JSON at "continueOnError" is "true"

    # The plugin's importKeys sample is a list of keys per developer, each
    # naming its app.
    Scenario: importKeys gives an app a key with a chosen value
      When I call the management API GET /developers/john@example.com/apps/coolechoapp/keys/abcd
      Then the management API status is 200
      And the management API JSON at "consumerSecret" is "xyz123"
      And the management API JSON at "apiProducts[0].apiproduct" is "EchoProduct"

    @assumed
    # Assumed: the plugin's README does not say what a server without the entity does; this gateway names what it did not apply
    Scenario: An entity the gateway has no resource for is named, not silently skipped
      Then apply reports "organization reports: not supported by this gateway"

  Rule: Entities whose management resources are not built yet are named

    @assumed
    # Assumed: the plugin's README does not say what a server without the entity does; this gateway names what it did not apply
    Scenario: TLS, resource file, cache and AppGroup entities are reported, not sent
      When I apply the Apigee config "compat/edge-config/multi"
      Then the apply succeeds
      And apply reports "environment test keystores: not supported by this gateway"
      And apply reports "environment test aliases: not supported by this gateway"
      And apply reports "environment test references: not supported by this gateway"
      And apply reports "environment test resourcefiles: not supported by this gateway"
      And apply reports "environment test caches: not supported by this gateway"
      And apply reports "organization appGroups: not supported by this gateway"
      And apply reports "organization appGroupApps: not supported by this gateway"
      And apply reports "organization importAppGroupAppKeys: not supported by this gateway"
      When I call the management API GET /apiproducts
      Then the management API status is 200

  Rule: What is refused

    @gateway-only
    Scenario: A path that holds no configuration is refused
      When I apply the Apigee config "compat/edge-config/files"
      Then the apply fails
      And the apply error mentions "no org/, env/ or api/ directory and no edge.json"
