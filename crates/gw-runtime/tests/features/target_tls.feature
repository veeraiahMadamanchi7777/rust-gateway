Feature: TLS to the backend from the target endpoint's SSLInfo
  One-way TLS: the `<SSLInfo>` elements Enabled, TrustStore, Enforce,
  IgnoreValidationErrors, Protocols, Ciphers and CommonName. The backend
  is a TLS server on `localhost` with a certificate from a test CA.

  Background:
    Given a proxy "tls" with base path "/tls" that runs "" on the request

  # Apigee: reference/api-proxy-configuration-reference#advancedtargetendpoint
  Scenario: A backend whose certificate chains to the TrustStore is called over TLS
    Given a TLS backend
    And the truststore "backend-truststore" in "test" holds the test CA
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
    Then the response status is 200
    And the TLS backend received a request with path "/v1/charges"
    And the TLS backend saw no client certificate

  # Apigee: reference/api-proxy-configuration-reference#advancedtargetendpoint
  Scenario: A backend whose certificate does not chain to the TrustStore is not called
    Given a TLS backend
    And the truststore "backend-truststore" in "test" holds another CA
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
    Then the TLS backend received 0 requests

  @assumed
  # Assumed: the TLS pages name the fault code SslHandshakeFailed but not its status; Apigee's runtime answers 503
  Scenario: A failed handshake gives 503 SslHandshakeFailed
    Given a TLS backend
    And the truststore "backend-truststore" in "test" holds another CA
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
    And the fault code is "messaging.adaptors.http.flow.SslHandshakeFailed"

  @assumed
  # Assumed: the TLS pages do not say what is trusted without a TrustStore; the gateway validates against the public web roots, which is stricter than Apigee
  Scenario: Without a TrustStore the backend's certificate must chain to a public CA
    Given a TLS backend
    And this target endpoint XML:
      """
      <TargetEndpoint name="default">
        <HTTPTargetConnection>
          <SSLInfo>
            <Enabled>true</Enabled>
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
  Scenario: An http URL is called without TLS even when Enabled is true
    Given this target endpoint XML:
      """
      <TargetEndpoint name="default">
        <HTTPTargetConnection>
          <SSLInfo>
            <Enabled>true</Enabled>
            <TrustStore>no-such-truststore</TrustStore>
          </SSLInfo>
          <URL>http://backend.example.com/v1</URL>
        </HTTPTargetConnection>
      </TargetEndpoint>
      """
    And the inline bundle is deployed to "test"
    When I send GET /tls/charges
    Then the response status is 200
    And the backend received a request with path "/v1/charges"

  # Apigee: reference/api-proxy-configuration-reference#advancedtargetendpoint
  Scenario: IgnoreValidationErrors true accepts a certificate from an unknown CA
    Given a TLS backend whose certificate is from an unknown CA
    And the truststore "backend-truststore" in "test" holds the test CA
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
  Scenario: IgnoreValidationErrors is false by default: a certificate for another host is refused
    Given a TLS backend whose certificate is for "payments.internal.example.com"
    And the truststore "backend-truststore" in "test" holds the test CA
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
  Scenario: With Enforce true the value of IgnoreValidationErrors is ignored
    Given a TLS backend whose certificate is for "payments.internal.example.com"
    And the truststore "backend-truststore" in "test" holds the test CA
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
    And the TLS backend received 0 requests

  # Apigee: reference/api-proxy-configuration-reference#advancedtargetendpoint
  Scenario: With Enforce true a valid certificate is accepted
    Given a TLS backend
    And the truststore "backend-truststore" in "test" holds the test CA
    And this target endpoint XML:
      """
      <TargetEndpoint name="default">
        <HTTPTargetConnection>
          <SSLInfo>
            <Enabled>true</Enabled>
            <Enforce>true</Enforce>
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
  Scenario: CommonName is checked against the certificate instead of the host name
    Given a TLS backend whose certificate is for "payments.internal.example.com"
    And the truststore "backend-truststore" in "test" holds the test CA
    And this target endpoint XML:
      """
      <TargetEndpoint name="default">
        <HTTPTargetConnection>
          <SSLInfo>
            <Enabled>true</Enabled>
            <TrustStore>backend-truststore</TrustStore>
            <CommonName>payments.internal.example.com</CommonName>
          </SSLInfo>
          <URL>https://${tls.backend}/v1</URL>
        </HTTPTargetConnection>
      </TargetEndpoint>
      """
    And the inline bundle is deployed to "test"
    When I send GET /tls/charges
    Then the response status is 200

  # Apigee: reference/api-proxy-configuration-reference#advancedtargetendpoint
  Scenario: A CommonName the certificate does not carry is refused
    Given a TLS backend
    And the truststore "backend-truststore" in "test" holds the test CA
    And this target endpoint XML:
      """
      <TargetEndpoint name="default">
        <HTTPTargetConnection>
          <SSLInfo>
            <Enabled>true</Enabled>
            <TrustStore>backend-truststore</TrustStore>
            <CommonName>payments.internal.example.com</CommonName>
          </SSLInfo>
          <URL>https://${tls.backend}/v1</URL>
        </HTTPTargetConnection>
      </TargetEndpoint>
      """
    And the inline bundle is deployed to "test"
    When I send GET /tls/charges
    Then the response status is 503
    And the TLS backend received 0 requests

  # Apigee: system-administration/options-configuring-tls
  Scenario: Protocols restricts the TLS versions offered
    Given a TLS backend
    And the truststore "backend-truststore" in "test" holds the test CA
    And this target endpoint XML:
      """
      <TargetEndpoint name="default">
        <HTTPTargetConnection>
          <SSLInfo>
            <Enabled>true</Enabled>
            <TrustStore>backend-truststore</TrustStore>
            <Protocols>
              <Protocol>TLSv1.2</Protocol>
            </Protocols>
          </SSLInfo>
          <URL>https://${tls.backend}/v1</URL>
        </HTTPTargetConnection>
      </TargetEndpoint>
      """
    And the inline bundle is deployed to "test"
    When I send GET /tls/charges
    Then the response status is 200
    And the TLS backend negotiated the protocol "TLSv1.2"

  # Apigee: system-administration/options-configuring-tls
  Scenario: With no Protocols every supported version is offered
    Given a TLS backend
    And the truststore "backend-truststore" in "test" holds the test CA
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
    Then the response status is 200
    And the TLS backend negotiated the protocol "TLSv1.3"

  # Apigee: system-administration/options-configuring-tls
  Scenario: Both listed protocols are offered
    Given a TLS backend that accepts TLSv1.2 only
    And the truststore "backend-truststore" in "test" holds the test CA
    And this target endpoint XML:
      """
      <TargetEndpoint name="default">
        <HTTPTargetConnection>
          <SSLInfo>
            <Enabled>true</Enabled>
            <TrustStore>backend-truststore</TrustStore>
            <Protocols>
              <Protocol>TLSv1.2</Protocol>
              <Protocol>TLSv1.3</Protocol>
            </Protocols>
          </SSLInfo>
          <URL>https://${tls.backend}/v1</URL>
        </HTTPTargetConnection>
      </TargetEndpoint>
      """
    And the inline bundle is deployed to "test"
    When I send GET /tls/charges
    Then the response status is 200
    And the TLS backend negotiated the protocol "TLSv1.2"

  # Apigee: system-administration/options-configuring-tls
  Scenario: A backend that speaks none of the listed Protocols is not called
    Given a TLS backend that accepts TLSv1.2 only
    And the truststore "backend-truststore" in "test" holds the test CA
    And this target endpoint XML:
      """
      <TargetEndpoint name="default">
        <HTTPTargetConnection>
          <SSLInfo>
            <Enabled>true</Enabled>
            <TrustStore>backend-truststore</TrustStore>
            <Protocols>
              <Protocol>TLSv1.3</Protocol>
            </Protocols>
          </SSLInfo>
          <URL>https://${tls.backend}/v1</URL>
        </HTTPTargetConnection>
      </TargetEndpoint>
      """
    And the inline bundle is deployed to "test"
    When I send GET /tls/charges
    Then the response status is 503
    And the TLS backend received 0 requests

  # Apigee: system-administration/options-configuring-tls
  Scenario: TLS 1.0 and 1.1 are not supported and give SslHandshakeFailed
    Given a TLS backend
    And the truststore "backend-truststore" in "test" holds the test CA
    And this target endpoint XML:
      """
      <TargetEndpoint name="default">
        <HTTPTargetConnection>
          <SSLInfo>
            <Enabled>true</Enabled>
            <TrustStore>backend-truststore</TrustStore>
            <Protocols>
              <Protocol>TLSv1</Protocol>
              <Protocol>TLSv1.1</Protocol>
            </Protocols>
          </SSLInfo>
          <URL>https://${tls.backend}/v1</URL>
        </HTTPTargetConnection>
      </TargetEndpoint>
      """
    And the inline bundle is deployed to "test"
    When I send GET /tls/charges
    Then the fault code is "messaging.adaptors.http.flow.SslHandshakeFailed"

  # Apigee: system-administration/options-configuring-tls
  Scenario: Ciphers restricts the cipher suites offered
    Given a TLS backend
    And the truststore "backend-truststore" in "test" holds the test CA
    And this target endpoint XML:
      """
      <TargetEndpoint name="default">
        <HTTPTargetConnection>
          <SSLInfo>
            <Enabled>true</Enabled>
            <TrustStore>backend-truststore</TrustStore>
            <Protocols>
              <Protocol>TLSv1.2</Protocol>
            </Protocols>
            <Ciphers>
              <Cipher>TLS_ECDHE_ECDSA_WITH_AES_256_GCM_SHA384</Cipher>
            </Ciphers>
          </SSLInfo>
          <URL>https://${tls.backend}/v1</URL>
        </HTTPTargetConnection>
      </TargetEndpoint>
      """
    And the inline bundle is deployed to "test"
    When I send GET /tls/charges
    Then the response status is 200
    And the TLS backend negotiated the cipher "TLS_ECDHE_ECDSA_WITH_AES_256_GCM_SHA384"

  @assumed
  # Assumed: the TLS pages give only TLS 1.2 examples; TLS 1.3 suites are matched by their Java standard names
  Scenario: TLS 1.3 suites are listed by their Java names
    Given a TLS backend
    And the truststore "backend-truststore" in "test" holds the test CA
    And this target endpoint XML:
      """
      <TargetEndpoint name="default">
        <HTTPTargetConnection>
          <SSLInfo>
            <Enabled>true</Enabled>
            <TrustStore>backend-truststore</TrustStore>
            <Ciphers>
              <Cipher>TLS_CHACHA20_POLY1305_SHA256</Cipher>
            </Ciphers>
          </SSLInfo>
          <URL>https://${tls.backend}/v1</URL>
        </HTTPTargetConnection>
      </TargetEndpoint>
      """
    And the inline bundle is deployed to "test"
    When I send GET /tls/charges
    Then the response status is 200
    And the TLS backend negotiated the cipher "TLS_CHACHA20_POLY1305_SHA256"

  @assumed
  # Assumed: the pages list these suites as examples; the gateway has neither, so nothing can be negotiated
  Scenario: Ciphers the backend does not share fail the handshake
    Given a TLS backend
    And the truststore "backend-truststore" in "test" holds the test CA
    And this target endpoint XML:
      """
      <TargetEndpoint name="default">
        <HTTPTargetConnection>
          <SSLInfo>
            <Enabled>true</Enabled>
            <TrustStore>backend-truststore</TrustStore>
            <Ciphers>
              <Cipher>TLS_RSA_WITH_3DES_EDE_CBC_SHA</Cipher>
              <Cipher>TLS_RSA_WITH_DES_CBC_SHA</Cipher>
            </Ciphers>
          </SSLInfo>
          <URL>https://${tls.backend}/v1</URL>
        </HTTPTargetConnection>
      </TargetEndpoint>
      """
    And the inline bundle is deployed to "test"
    When I send GET /tls/charges
    Then the response status is 503
    And the TLS backend received 0 requests
