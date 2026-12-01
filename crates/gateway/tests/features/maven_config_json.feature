# The Apigee Maven deploy plugin replaces per-environment values when it
# packages a bundle, from a config.json beside apiproxy/. Its documentation
# is the plugin's README, not docs.cloud.google.com:
# https://github.com/apigee/apigee-deploy-maven-plugin#step-3-create-and-configure-config-json
# (read from raw.githubusercontent.com; compat/maven-mock/config.json is the
# plugin's sample, samples/mockapi-recommended/src/gateway/Mock-v1/config.json).
Feature: The Maven deploy plugin's config.json is applied when a bundle is packaged

  # Apigee: apigee-deploy-maven-plugin README#step-3-create-and-configure-config-json
  Rule: The configuration named like the profile replaces the values its xpaths select

    Scenario: The test configuration sets the base path, the target URL and a policy value
      Given the Apigee bundle "compat/maven-mock" is deployed to "test"
      When I send GET /v1/mock/ping
      Then the response status is 200
      And the gateway called the URL "https://mocktarget.apigee.net/ping"
      And the backend received a request with header "ENV" equal to "test"
      And the backend received a request with header "X-Proxy" equal to "Mock-v1"

    Scenario: The prod configuration gives the same bundle its prod values
      Given the Apigee bundle "compat/maven-mock" is deployed to "prod"
      When I send GET /v1/mock/ping
      Then the backend received a request with header "ENV" equal to "prod"

  Rule: What the plugin's documentation does not state

    @assumed
    # Assumed: the README does not say what happens without a configuration for the profile; the bundle is deployed as it is, and deploy says so
    Scenario: An environment with no configuration of its name gets the bundle unchanged
      Given the Apigee bundle "compat/maven-mock" is deployed to "staging"
      When I send GET /local/mock/ping
      Then the response status is 200
      And the gateway called the URL "https://localhost.example.com/ping"
      And the backend received a request with header "ENV" equal to "local"

    @assumed
    # Assumed: --profile is this gateway's stand-in for the Maven profile (-P), which the README says the configuration name must match
    Scenario: A profile named on the command line picks the configuration
      When I deploy the Apigee bundle "compat/maven-mock" to "staging" with the profile "prod"
      Then the deployment succeeds
      When I send GET /v1/mock/ping
      Then the backend received a request with header "ENV" equal to "prod"
