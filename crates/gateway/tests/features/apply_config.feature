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

  # Apigee: apigee-config-maven-plugin README#sample-project
  # Apigee: apigee-config-maven-plugin samples/EdgeConfig/resources/edge/env/test/aliases.json
  Rule: Keystores, aliases and references (multi-file form)

    Scenario: A keystore, its keycertfile alias and a reference to it are created
      When I apply the Apigee config "compat/edge-config/multi"
      Then the apply succeeds
      When I call the management API GET /environments/test/keystores/testKeyStorename
      Then the management API status is 200
      And the management API JSON at "aliases[0]" is "testAliasKeyCertFileAndKey"
      When I call the management API GET /environments/test/keystores/testKeyStorename/aliases/testAliasKeyCertFileAndKey
      Then the management API JSON at "type" is "KEY_CERT"
      And the management API JSON at "certsInfo.certInfo[0].subject" is "CN=backend.example.com"
      When I call the management API GET /environments/test/references/sampleReference
      Then the management API JSON at "refers" is "testKeyStorename"
      And the management API JSON at "resourceType" is "KeyStore"

    @assumed
    # Assumed: the README says apply creates or updates; applying twice leaves one keystore, alias and reference
    Scenario: Applying the same keystores, aliases and references twice succeeds
      When I apply the Apigee config "compat/edge-config/multi"
      And I apply the Apigee config "compat/edge-config/multi"
      Then the apply succeeds
      When I call the management API GET /environments/test/keystores/testKeyStorename/aliases
      Then the management API JSON at "" has 1 items

    # The sample's selfsignedcert and pkcs12 entries, with the PKCS #12 file
    # beside the configuration.
    Scenario: Aliases in the selfsignedcert and pkcs12 formats are created
      Given the certificate "gateway-client" from the test CA is kept as "client"
      And the Apigee config file "certs/myKeystore.p12" is the PKCS #12 file of "client" protected by "dummy"
      And the Apigee config file "env/test/keystores.json":
        """
        [{"name": "testKeyStorename"}]
        """
      And the Apigee config file "env/test/aliases.json":
        """
        [
          {"alias": "testSelfSignedCert", "keystorename": "testKeyStorename", "format": "selfsignedcert",
           "keySize": "2048", "sigAlg": "SHA256withRSA", "subject": {"commonName": "testcommonName"}},
          {"alias": "testAliasPKCS12", "keystorename": "testKeyStorename", "format": "pkcs12",
           "filePath": "certs/myKeystore.p12", "password": "dummy"}
        ]
        """
      When I apply the Apigee config files
      Then the apply succeeds
      When I call the management API GET /environments/test/keystores/testKeyStorename
      Then the management API JSON at "aliases" has 2 items
      When I call the management API GET /environments/test/keystores/testKeyStorename/aliases/testSelfSignedCert
      Then the management API JSON at "certsInfo.certInfo[0].sigAlgName" is "SHA256withRSA"
      And the management API JSON at "certsInfo.certInfo[0].subject" is "CN=testcommonName"
      When I call the management API GET /environments/test/keystores/testKeyStorename/aliases/testAliasPKCS12
      Then the management API JSON at "type" is "KEY_CERT"

    @assumed
    # Assumed: as for keycertfile, applying again leaves the aliases as one each
    Scenario: Applying selfsignedcert and pkcs12 aliases twice succeeds
      Given the certificate "gateway-client" from the test CA is kept as "client"
      And the Apigee config file "certs/myKeystore.p12" is the PKCS #12 file of "client" protected by "dummy"
      And the Apigee config file "env/test/keystores.json":
        """
        [{"name": "testKeyStorename"}]
        """
      And the Apigee config file "env/test/aliases.json":
        """
        [
          {"alias": "testSelfSignedCert", "keystorename": "testKeyStorename", "format": "selfsignedcert",
           "subject": {"commonName": "testcommonName"}},
          {"alias": "testAliasPKCS12", "keystorename": "testKeyStorename", "format": "pkcs12",
           "filePath": "certs/myKeystore.p12", "password": "dummy"}
        ]
        """
      When I apply the Apigee config files
      And I apply the Apigee config files
      Then the apply succeeds
      When I call the management API GET /environments/test/keystores/testKeyStorename
      Then the management API JSON at "aliases" has 2 items

  # Apigee: apigee-config-maven-plugin README#sample-project
  # Apigee: apigee-config-maven-plugin samples/EdgeConfig/resources/edge/org/appGroups.json
  Rule: Resource files and AppGroups (multi-file form)

    Background:
      When I apply the Apigee config "compat/edge-config/multi"
      Then the apply succeeds

    Scenario: An environment resource file is uploaded from the file it names
      When I call the management API GET /environments/test/resourcefiles/jsc/set-header.js
      Then the management API status is 200
      And the management API reply text contains "context"

    Scenario: An AppGroup, its app and an imported key are created
      When I call the management API GET /appgroups/appGroup1
      Then the management API JSON at "channelUri" is "marketplace"
      And the management API JSON at "attributes[0].value" is "public"
      When I call the management API GET /appgroups/appGroup1/apps/appGroupApp1
      Then the management API JSON at "callbackUrl" is "http://weatherapp.com"
      When I call the management API GET /appgroups/appGroup1/apps/appGroupApp1/keys/abcd
      Then the management API JSON at "consumerSecret" is "xyz"
      And the management API JSON at "apiProducts[0].apiproduct" is "weatherProduct"

    @assumed
    # Assumed: the README says apply creates or updates; applying twice succeeds and changes nothing
    Scenario: Applying resource files and AppGroups twice succeeds
      When I apply the Apigee config "compat/edge-config/multi"
      Then the apply succeeds
      When I call the management API GET /appgroups/appGroup1/apps
      Then the management API JSON at "appGroupApps" has 1 items

  Rule: Entities whose management resources are not built yet are named

    @assumed
    # Assumed: Apigee X has no method that creates a cache (caches.list and caches.delete only); the entry is named as not applied
    Scenario: Cache entities are reported, not sent
      When I apply the Apigee config "compat/edge-config/multi"
      Then the apply succeeds
      And apply reports "environment test caches: not supported by this gateway"
      When I call the management API GET /apiproducts
      Then the management API status is 200

  Rule: What is refused

    @gateway-only
    Scenario: A path that holds no configuration is refused
      When I apply the Apigee config "compat/edge-config/files"
      Then the apply fails
      And the apply error mentions "no org/, env/ or api/ directory and no edge.json"
