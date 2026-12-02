# migrate-check and the deploy-time refusal are this gateway's own tooling.
@gateway-only
Feature: Apigee bundles work unchanged
  An Apigee bundle is deployed as it is. What this gateway cannot run is
  named before it is put in service, never silently ignored
  (docs/design/MIGRATION.md).

  Scenario Outline: An example bundle deploys unchanged
    Given the target server "weather-backend-1" in "test" points at the backend
    And the target server "weather-backend-2" in "test" points at the backend
    And the target server "weather-backend-dr" in "test" points at the backend
    When I deploy the Apigee bundle "<bundle>" to "test"
    Then the deployment succeeds

    Examples:
      | bundle                            |
      | examples/weatherapi               |
      | examples/weatherapi-yaml          |
      | examples/security-sharedflow      |
      | examples/security-sharedflow-yaml |

  Scenario: The report says what in an example bundle works as it is
    When I run migrate-check on "examples/weatherapi"
    Then the migration report lists "VA-VerifyKey" as "supported"
    And the migration report lists "proxies/default.xml" as "supported"
    And the migration report lists "Q-ProductQuota" as "supported"

  Scenario: A bundle the gateway runs in full gets exit code 0
    When I run migrate-check on "examples/security-sharedflow"
    Then the migration report lists "SA-Protect" as "supported"
    And the migrate-check exit code is 0

  # XSLTransform is an Apigee policy this gateway does not have:
  # https://docs.cloud.google.com/apigee/docs/api-platform/reference/policies/xsl-transform-policy
  Scenario: A bundle with an unsupported policy is refused with the policy named
    Given this policy XML:
      """
      <?xml version="1.0" encoding="UTF-8" standalone="yes"?>
      <XSL continueOnError="false" enabled="true" name="XSL-Transform">
        <DisplayName>XSL-Transform</DisplayName>
        <Source>response</Source>
        <ResourceURL>xsl://transform.xsl</ResourceURL>
      </XSL>
      """
    And a proxy "legacy" with base path "/legacy" that runs "XSL-Transform" on the request
    When I deploy the inline bundle to "test"
    Then the deployment is refused
    And the deployment error mentions "XSL"
    When I run migrate-check on the inline bundle
    Then the migration report lists "XSL-Transform" as "unsupported"
    And the migrate-check exit code is 1

  # <PreciseAtSecondsLevel> is a Quota element of Apigee Edge that the
  # Apigee page no longer lists and this gateway does not act on.
  Scenario: An element the gateway does not act on is named in the report
    Given this policy XML:
      """
      <?xml version="1.0" encoding="UTF-8" standalone="yes"?>
      <Quota continueOnError="false" enabled="true" name="Quota-1">
        <DisplayName>Quota-1</DisplayName>
        <Allow count="100"/>
        <Interval>1</Interval>
        <TimeUnit>minute</TimeUnit>
        <PreciseAtSecondsLevel>true</PreciseAtSecondsLevel>
      </Quota>
      """
    And a proxy "orders" with base path "/orders" that runs "Quota-1" on the request
    When I run migrate-check on the inline bundle
    Then the migration report lists "Quota-1" as "partially supported"
    And the migration report mentions "Quota/PreciseAtSecondsLevel"
    And the migrate-check exit code is 1

  # The supports.http11 and allow.post.without.content.length properties are
  # not applied (STATUS.md).
  Scenario: An endpoint feature the gateway does not act on is named in the report
    Given this target endpoint XML:
      """
      <?xml version="1.0" encoding="UTF-8" standalone="yes"?>
      <TargetEndpoint name="default">
        <HTTPTargetConnection>
          <URL>https://backend.example.com</URL>
          <Properties>
            <Property name="allow.post.without.content.length">true</Property>
            <Property name="supports.http11">false</Property>
          </Properties>
          <SSLInfo>
            <Enabled>true</Enabled>
            <ClientAuthEnabled>true</ClientAuthEnabled>
            <KeyStore>ref://backend-keystore</KeyStore>
            <KeyAlias>client</KeyAlias>
            <CommonName wildcardMatch="true">*.example.com</CommonName>
          </SSLInfo>
        </HTTPTargetConnection>
      </TargetEndpoint>
      """
    And this proxy endpoint XML:
      """
      <?xml version="1.0" encoding="UTF-8" standalone="yes"?>
      <ProxyEndpoint name="default">
        <HTTPProxyConnection>
          <BasePath>/mtls</BasePath>
        </HTTPProxyConnection>
        <RouteRule name="default">
          <TargetEndpoint>default</TargetEndpoint>
        </RouteRule>
      </ProxyEndpoint>
      """
    When I run migrate-check on the inline bundle
    Then the migration report lists "targets/default.xml" as "partially supported"
    And the migration report mentions "property `supports.http11`"
    And the migration report mentions "property `allow.post.without.content.length`"
    And the migrate-check exit code is 1
