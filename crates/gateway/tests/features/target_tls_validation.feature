Feature: How strictly the backend's certificate is checked
  `Enabled` on an https URL, `Enforce` against expired and self-signed
  certificates, the host name that `IgnoreValidationErrors` cannot
  excuse, `CommonName` with `wildcardMatch`, the environment-wide
  `features.SSLInfo.Enforce`, and `allow.tls.session.resumption`.

  Background:
    Given a proxy "tls" with base path "/tls" that runs "" on the request
    And the truststore "backend-truststore" in "test" holds the test CA

  # Apigee: system-administration/options-configuring-tls (About configuring TLS: Enabled)
  Scenario: Without Enabled an https URL uses the SSLInfo block
    Given a TLS backend
    And this target endpoint XML:
      """
      <TargetEndpoint name="default">
        <HTTPTargetConnection>
          <SSLInfo>
            <TrustStore>backend-truststore</TrustStore>
          </SSLInfo>
          <URL>https://${tls.backend}/v1</URL>
        </HTTPTargetConnection>
      </TargetEndpoint>
      """
    And the inline bundle is deployed to "test"
    When I send GET /tls/charges
    Then the response status is 200

  # Apigee: reference/api-proxy-configuration-reference#advancedtargetendpoint
  Scenario: With Enabled false an https URL still uses TLS and the block is ignored
    Given a TLS backend
    And this target endpoint XML:
      """
      <TargetEndpoint name="default">
        <HTTPTargetConnection>
          <SSLInfo>
            <Enabled>false</Enabled>
            <TrustStore>backend-truststore</TrustStore>
          </SSLInfo>
          <URL>https://${tls.backend}/v1</URL>
        </HTTPTargetConnection>
      </TargetEndpoint>
      """
    And the inline bundle is deployed to "test"
    When I send GET /tls/charges
    Then the response status is 503
    And the TLS backend received 0 requests

  # Apigee: reference/api-proxy-configuration-reference#advancedtargetendpoint
  Scenario: An expired certificate is refused
    Given a TLS backend whose certificate has expired
    And this target endpoint XML:
      """
      <TargetEndpoint name="default">
        <HTTPTargetConnection>
          <SSLInfo>
            <Enabled>true</Enabled>
            <TrustStore>backend-truststore</TrustStore>
          </SSLInfo>
          <URL>https://${tls.backend}/v1</URL>
        </HTTPTargetConnection>
      </TargetEndpoint>
      """
    And the inline bundle is deployed to "test"
    When I send GET /tls/charges
    Then the response status is 503
    And the TLS backend received 0 requests

  # Apigee: reference/api-proxy-configuration-reference#advancedtargetendpoint
  Scenario: IgnoreValidationErrors accepts an expired certificate
    Given a TLS backend whose certificate has expired
    And this target endpoint XML:
      """
      <TargetEndpoint name="default">
        <HTTPTargetConnection>
          <SSLInfo>
            <Enabled>true</Enabled>
            <TrustStore>backend-truststore</TrustStore>
            <IgnoreValidationErrors>true</IgnoreValidationErrors>
          </SSLInfo>
          <URL>https://${tls.backend}/v1</URL>
        </HTTPTargetConnection>
      </TargetEndpoint>
      """
    And the inline bundle is deployed to "test"
    When I send GET /tls/charges
    Then the response status is 200

  # Apigee: reference/api-proxy-configuration-reference#advancedtargetendpoint
  Scenario: With Enforce an expired certificate is refused even with IgnoreValidationErrors
    Given a TLS backend whose certificate has expired
    And this target endpoint XML:
      """
      <TargetEndpoint name="default">
        <HTTPTargetConnection>
          <SSLInfo>
            <Enabled>true</Enabled>
            <Enforce>true</Enforce>
            <TrustStore>backend-truststore</TrustStore>
            <IgnoreValidationErrors>true</IgnoreValidationErrors>
          </SSLInfo>
          <URL>https://${tls.backend}/v1</URL>
        </HTTPTargetConnection>
      </TargetEndpoint>
      """
    And the inline bundle is deployed to "test"
    When I send GET /tls/charges
    Then the response status is 503

  # Apigee: reference/api-proxy-configuration-reference#advancedtargetendpoint
  Scenario: IgnoreValidationErrors accepts a self-signed certificate
    Given a TLS backend with a self-signed certificate
    And this target endpoint XML:
      """
      <TargetEndpoint name="default">
        <HTTPTargetConnection>
          <SSLInfo>
            <Enabled>true</Enabled>
            <TrustStore>backend-truststore</TrustStore>
            <IgnoreValidationErrors>true</IgnoreValidationErrors>
          </SSLInfo>
          <URL>https://${tls.backend}/v1</URL>
        </HTTPTargetConnection>
      </TargetEndpoint>
      """
    And the inline bundle is deployed to "test"
    When I send GET /tls/charges
    Then the response status is 200

  # Apigee: reference/api-proxy-configuration-reference#advancedtargetendpoint
  Scenario: With Enforce a self-signed certificate is refused even with IgnoreValidationErrors
    Given a TLS backend with a self-signed certificate
    And this target endpoint XML:
      """
      <TargetEndpoint name="default">
        <HTTPTargetConnection>
          <SSLInfo>
            <Enabled>true</Enabled>
            <Enforce>true</Enforce>
            <TrustStore>backend-truststore</TrustStore>
            <IgnoreValidationErrors>true</IgnoreValidationErrors>
          </SSLInfo>
          <URL>https://${tls.backend}/v1</URL>
        </HTTPTargetConnection>
      </TargetEndpoint>
      """
    And the inline bundle is deployed to "test"
    When I send GET /tls/charges
    Then the response status is 503

  # Apigee: reference/api-proxy-configuration-reference#advancedtargetendpoint (IgnoreValidationErrors)
  # Apigee: reference/apis/apigee/rest/v1/organizations.environments.targetservers#TlsInfo
  Scenario: IgnoreValidationErrors does not excuse a certificate whose name does not match the host
    Given a TLS backend whose certificate is for "payments.internal.example.com"
    And this target endpoint XML:
      """
      <TargetEndpoint name="default">
        <HTTPTargetConnection>
          <SSLInfo>
            <Enabled>true</Enabled>
            <TrustStore>backend-truststore</TrustStore>
            <IgnoreValidationErrors>true</IgnoreValidationErrors>
          </SSLInfo>
          <URL>https://${tls.backend}/v1</URL>
        </HTTPTargetConnection>
      </TargetEndpoint>
      """
    And the inline bundle is deployed to "test"
    When I send GET /tls/charges
    Then the response status is 503
    And the TLS backend received 0 requests

  @assumed
  # Assumed: the reference says only that wildcardMatch matches "as a wildcard cert"; a value such as *.example.com is met by a certificate for that wildcard
  Scenario: CommonName with wildcardMatch accepts a wildcard certificate
    Given a TLS backend whose certificate is for "*.example.com"
    And this target endpoint XML:
      """
      <TargetEndpoint name="default">
        <HTTPTargetConnection>
          <SSLInfo>
            <Enabled>true</Enabled>
            <TrustStore>backend-truststore</TrustStore>
            <CommonName wildcardMatch="true">*.example.com</CommonName>
          </SSLInfo>
          <URL>https://${tls.backend}/v1</URL>
        </HTTPTargetConnection>
      </TargetEndpoint>
      """
    And the inline bundle is deployed to "test"
    When I send GET /tls/charges
    Then the response status is 200

  @assumed
  # Assumed: without wildcardMatch a CommonName holding a wildcard is not a pattern, so no certificate meets it
  Scenario: CommonName without wildcardMatch does not treat * as a wildcard
    Given a TLS backend whose certificate is for "*.example.com"
    And this target endpoint XML:
      """
      <TargetEndpoint name="default">
        <HTTPTargetConnection>
          <SSLInfo>
            <Enabled>true</Enabled>
            <TrustStore>backend-truststore</TrustStore>
            <CommonName>*.example.com</CommonName>
          </SSLInfo>
          <URL>https://${tls.backend}/v1</URL>
        </HTTPTargetConnection>
      </TargetEndpoint>
      """
    And the inline bundle is deployed to "test"
    When I send GET /tls/charges
    Then the response status is 503

  # Apigee: reference/apis/apigee/rest/v1/organizations.environments.targetservers#CommonName
  Scenario: A target server's commonName with wildcardMatch accepts a wildcard certificate
    Given a TLS backend whose certificate is for "*.example.com"
    And the target server "target1" in "test" points at the TLS backend with sSLInfo:
      """
      {"enabled": true, "trustStore": "backend-truststore",
       "commonName": {"value": "*.example.com", "wildcardMatch": true}}
      """
    And this target endpoint XML:
      """
      <TargetEndpoint name="default">
        <HTTPTargetConnection>
          <LoadBalancer><Server name="target1"/></LoadBalancer>
        </HTTPTargetConnection>
      </TargetEndpoint>
      """
    And the inline bundle is deployed to "test"
    When I send GET /tls/charges
    Then the response status is 200

  # Apigee: reference/api-proxy-configuration-reference#environment-level-ssl-enforcement
  Scenario: features.SSLInfo.Enforce true on the environment overrides IgnoreValidationErrors
    Given a TLS backend whose certificate is from an unknown CA
    And the environment "test" has the property "features.SSLInfo.Enforce" set to "true"
    And this target endpoint XML:
      """
      <TargetEndpoint name="default">
        <HTTPTargetConnection>
          <SSLInfo>
            <Enabled>true</Enabled>
            <TrustStore>backend-truststore</TrustStore>
            <IgnoreValidationErrors>true</IgnoreValidationErrors>
          </SSLInfo>
          <URL>https://${tls.backend}/v1</URL>
        </HTTPTargetConnection>
      </TargetEndpoint>
      """
    And the inline bundle is deployed to "test"
    When I send GET /tls/charges
    Then the response status is 503

  # Apigee: reference/api-proxy-configuration-reference#environment-level-ssl-enforcement
  Scenario: features.SSLInfo.Enforce false on the environment overrides Enforce
    Given a TLS backend whose certificate is from an unknown CA
    And the environment "test" has the property "features.SSLInfo.Enforce" set to "false"
    And this target endpoint XML:
      """
      <TargetEndpoint name="default">
        <HTTPTargetConnection>
          <SSLInfo>
            <Enabled>true</Enabled>
            <Enforce>true</Enforce>
            <TrustStore>backend-truststore</TrustStore>
            <IgnoreValidationErrors>true</IgnoreValidationErrors>
          </SSLInfo>
          <URL>https://${tls.backend}/v1</URL>
        </HTTPTargetConnection>
      </TargetEndpoint>
      """
    And the inline bundle is deployed to "test"
    When I send GET /tls/charges
    Then the response status is 200

  # Apigee: reference/endpoint-properties-reference (TargetEndpoint Transport Property Specification, allow.tls.session.resumption)
  Scenario: TLS sessions to the target are resumed by default
    Given a TLS backend
    And this target endpoint XML:
      """
      <TargetEndpoint name="default">
        <HTTPTargetConnection>
          <SSLInfo>
            <Enabled>true</Enabled>
            <TrustStore>backend-truststore</TrustStore>
          </SSLInfo>
          <URL>https://${tls.backend}/v1</URL>
        </HTTPTargetConnection>
      </TargetEndpoint>
      """
    And the inline bundle is deployed to "test"
    When I send GET /tls/charges 2 times
    Then the TLS backend received 2 requests
    And the TLS backend's last handshake resumed a session

  # Apigee: reference/endpoint-properties-reference (TargetEndpoint Transport Property Specification, allow.tls.session.resumption)
  Scenario: allow.tls.session.resumption false makes every connection a full handshake
    Given a TLS backend
    And this target endpoint XML:
      """
      <TargetEndpoint name="default">
        <HTTPTargetConnection>
          <Properties>
            <Property name="allow.tls.session.resumption">false</Property>
          </Properties>
          <SSLInfo>
            <Enabled>true</Enabled>
            <TrustStore>backend-truststore</TrustStore>
          </SSLInfo>
          <URL>https://${tls.backend}/v1</URL>
        </HTTPTargetConnection>
      </TargetEndpoint>
      """
    And the inline bundle is deployed to "test"
    When I send GET /tls/charges 2 times
    Then the TLS backend received 2 requests
    And the TLS backend's last handshake was a full handshake
