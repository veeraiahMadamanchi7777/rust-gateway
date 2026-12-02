Feature: Two-way TLS, references and flow variables in SSLInfo
  `<ClientAuthEnabled>` with `<KeyStore>` and `<KeyAlias>`, stores named
  through `ref://` references, and message templates in SSLInfo values.

  Background:
    Given a proxy "tls" with base path "/tls" that runs "" on the request
    And the truststore "backend-truststore" in "test" holds the test CA

  # Apigee: reference/api-proxy-configuration-reference#advancedtargetendpoint
  Scenario: ClientAuthEnabled presents the certificate of the KeyAlias in the KeyStore
    Given a TLS backend that requires a client certificate
    And the keystore "gateway-keystore" in "test" holds the certificate "gateway-client" under the alias "gateway-client"
    And this target endpoint XML:
      """
      <TargetEndpoint name="default">
        <HTTPTargetConnection>
          <SSLInfo>
            <Enabled>true</Enabled>
            <ClientAuthEnabled>true</ClientAuthEnabled>
            <KeyStore>gateway-keystore</KeyStore>
            <KeyAlias>gateway-client</KeyAlias>
            <TrustStore>backend-truststore</TrustStore>
          </SSLInfo>
          <URL>https://${tls.backend}/v1</URL>
        </HTTPTargetConnection>
      </TargetEndpoint>
      """
    And the inline bundle is deployed to "test"
    When I send GET /tls/charges
    Then the response status is 200
    And the TLS backend saw the client certificate "gateway-client"

  # Apigee: reference/api-proxy-configuration-reference#advancedtargetendpoint
  Scenario: ClientAuthEnabled is false by default: no client certificate is presented
    Given a TLS backend
    And the keystore "gateway-keystore" in "test" holds the certificate "gateway-client" under the alias "gateway-client"
    And this target endpoint XML:
      """
      <TargetEndpoint name="default">
        <HTTPTargetConnection>
          <SSLInfo>
            <Enabled>true</Enabled>
            <KeyStore>gateway-keystore</KeyStore>
            <KeyAlias>gateway-client</KeyAlias>
            <TrustStore>backend-truststore</TrustStore>
          </SSLInfo>
          <URL>https://${tls.backend}/v1</URL>
        </HTTPTargetConnection>
      </TargetEndpoint>
      """
    And the inline bundle is deployed to "test"
    When I send GET /tls/charges
    Then the response status is 200
    And the TLS backend saw no client certificate

  @assumed
  # Assumed: the pages do not give the outcome of a rejected client; the gateway answers as for any failed handshake, 503
  Scenario: A backend that requires a client certificate refuses a call without one
    Given a TLS backend that requires a client certificate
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

  @assumed
  # Assumed: the pages do not give the outcome of a rejected client; the gateway answers as for any failed handshake, 503
  Scenario: A client certificate the backend does not trust is refused
    Given a TLS backend that requires a client certificate
    And the keystore "gateway-keystore" in "test" holds the untrusted certificate "stranger" under the alias "gateway-client"
    And this target endpoint XML:
      """
      <TargetEndpoint name="default">
        <HTTPTargetConnection>
          <SSLInfo>
            <Enabled>true</Enabled>
            <ClientAuthEnabled>true</ClientAuthEnabled>
            <KeyStore>gateway-keystore</KeyStore>
            <KeyAlias>gateway-client</KeyAlias>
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
  Scenario: ClientAuthEnabled true requires KeyStore and KeyAlias
    Given this target endpoint XML:
      """
      <TargetEndpoint name="default">
        <HTTPTargetConnection>
          <SSLInfo>
            <Enabled>true</Enabled>
            <ClientAuthEnabled>true</ClientAuthEnabled>
            <TrustStore>backend-truststore</TrustStore>
          </SSLInfo>
          <URL>https://${tls.backend}/v1</URL>
        </HTTPTargetConnection>
      </TargetEndpoint>
      """
    When I deploy the inline bundle to "test"
    Then the deployment is refused
    And the deployment error mentions "KeyStore and KeyAlias are required"

  # Apigee: reference/api-proxy-configuration-reference#advancedtargetendpoint
  Scenario: The KeyAlias chooses among the certificates of a keystore
    Given a TLS backend that requires a client certificate
    And the keystore "other-keystore" in "test" holds the certificate "batch-client" under the alias "batch"
    And this target endpoint XML:
      """
      <TargetEndpoint name="default">
        <HTTPTargetConnection>
          <SSLInfo>
            <Enabled>true</Enabled>
            <ClientAuthEnabled>true</ClientAuthEnabled>
            <KeyStore>other-keystore</KeyStore>
            <KeyAlias>batch</KeyAlias>
            <TrustStore>backend-truststore</TrustStore>
          </SSLInfo>
          <URL>https://${tls.backend}/v1</URL>
        </HTTPTargetConnection>
      </TargetEndpoint>
      """
    And the inline bundle is deployed to "test"
    When I send GET /tls/charges
    Then the response status is 200
    And the TLS backend saw the client certificate "batch-client"

  # Apigee: system-administration/options-configuring-tls
  # Apigee: reference/api-proxy-configuration-reference#advancedtargetendpoint
  Scenario: KeyStore and TrustStore may be named through ref:// references
    Given a TLS backend that requires a client certificate
    And the keystore "gateway-keystore" in "test" holds the certificate "gateway-client" under the alias "gateway-client"
    And the reference "myKeystoreRef" in "test" refers to the keystore "gateway-keystore"
    And the reference "myTruststoreRef" in "test" refers to the keystore "backend-truststore"
    And this target endpoint XML:
      """
      <TargetEndpoint name="default">
        <HTTPTargetConnection>
          <SSLInfo>
            <Enabled>true</Enabled>
            <ClientAuthEnabled>true</ClientAuthEnabled>
            <KeyStore>ref://myKeystoreRef</KeyStore>
            <KeyAlias>gateway-client</KeyAlias>
            <TrustStore>ref://myTruststoreRef</TrustStore>
          </SSLInfo>
          <URL>https://${tls.backend}/v1</URL>
        </HTTPTargetConnection>
      </TargetEndpoint>
      """
    And the inline bundle is deployed to "test"
    When I send GET /tls/charges
    Then the response status is 200
    And the TLS backend saw the client certificate "gateway-client"

  # Apigee: system-administration/working-references
  # Apigee: system-administration/options-configuring-tls
  Scenario: Changing a reference changes the keystore used, without a new deployment
    Given a TLS backend that requires a client certificate
    And the keystore "gateway-keystore" in "test" holds the certificate "gateway-client" under the alias "gateway-client"
    And the keystore "renewed-keystore" in "test" holds the certificate "renewed-client" under the alias "gateway-client"
    And the reference "myKeystoreRef" in "test" refers to the keystore "gateway-keystore"
    And the reference "myTruststoreRef" in "test" refers to the keystore "backend-truststore"
    And this target endpoint XML:
      """
      <TargetEndpoint name="default">
        <HTTPTargetConnection>
          <SSLInfo>
            <Enabled>true</Enabled>
            <ClientAuthEnabled>true</ClientAuthEnabled>
            <KeyStore>ref://myKeystoreRef</KeyStore>
            <KeyAlias>gateway-client</KeyAlias>
            <TrustStore>ref://myTruststoreRef</TrustStore>
          </SSLInfo>
          <URL>https://${tls.backend}/v1</URL>
        </HTTPTargetConnection>
      </TargetEndpoint>
      """
    And the inline bundle is deployed to "test"
    And the reference "myKeystoreRef" in "test" refers to the keystore "renewed-keystore"
    When I send GET /tls/charges
    Then the response status is 200
    And the TLS backend saw the client certificate "renewed-client"

  @assumed
  # Assumed: on Apigee a missing reference fails the deployment; the gateway resolves stores per request so that references and variables can change, and fails the call
  Scenario: A reference that does not exist fails the call
    Given a TLS backend
    And this target endpoint XML:
      """
      <TargetEndpoint name="default">
        <HTTPTargetConnection>
          <SSLInfo>
            <Enabled>true</Enabled>
            <TrustStore>ref://no-such-reference</TrustStore>
          </SSLInfo>
          <URL>https://${tls.backend}/v1</URL>
        </HTTPTargetConnection>
      </TargetEndpoint>
      """
    And the inline bundle is deployed to "test"
    When I send GET /tls/charges
    Then the response status is 503
    And the fault string is "SSL Handshake failed reference `no-such-reference` does not exist"

  # Apigee: reference/api-proxy-configuration-reference#advancedtargetendpoint
  Scenario: Enabled, ClientAuthEnabled, KeyStore, KeyAlias and TrustStore may be flow variables
    Given a TLS backend that requires a client certificate
    And the keystore "gateway-keystore" in "test" holds the certificate "gateway-client" under the alias "gateway-client"
    And this policy XML:
      """
      <AssignMessage name="AM-SetTlsVariables">
        <AssignVariable><Name>myvars.ssl.enabled</Name><Value>true</Value></AssignVariable>
        <AssignVariable><Name>myvars.ssl.client.auth.enabled</Name><Value>true</Value></AssignVariable>
        <AssignVariable><Name>myvars.ssl.keystore</Name><Value>gateway-keystore</Value></AssignVariable>
        <AssignVariable><Name>myvars.ssl.keyAlias</Name><Value>gateway-client</Value></AssignVariable>
        <AssignVariable><Name>myvars.ssl.trustStore</Name><Value>backend-truststore</Value></AssignVariable>
      </AssignMessage>
      """
    And this target endpoint XML:
      """
      <TargetEndpoint name="default">
        <PreFlow name="PreFlow"><Request><Step><Name>AM-SetTlsVariables</Name></Step></Request></PreFlow>
        <HTTPTargetConnection>
          <SSLInfo>
            <Enabled>{myvars.ssl.enabled}</Enabled>
            <ClientAuthEnabled>{myvars.ssl.client.auth.enabled}</ClientAuthEnabled>
            <KeyStore>{myvars.ssl.keystore}</KeyStore>
            <KeyAlias>{myvars.ssl.keyAlias}</KeyAlias>
            <TrustStore>{myvars.ssl.trustStore}</TrustStore>
          </SSLInfo>
          <URL>https://${tls.backend}/v1</URL>
        </HTTPTargetConnection>
      </TargetEndpoint>
      """
    And the inline bundle is deployed to "test"
    When I send GET /tls/charges
    Then the response status is 200
    And the TLS backend saw the client certificate "gateway-client"

  @assumed
  # Assumed: the pages show a variable holding a keystore name; one holding a ref:// value is resolved the same way
  Scenario: A flow variable may hold a reference
    Given a TLS backend
    And the reference "myTruststoreRef" in "test" refers to the keystore "backend-truststore"
    And this policy XML:
      """
      <AssignMessage name="AM-SetTlsVariables">
        <AssignVariable><Name>ssl.truststore</Name><Value>ref://myTruststoreRef</Value></AssignVariable>
      </AssignMessage>
      """
    And this target endpoint XML:
      """
      <TargetEndpoint name="default">
        <PreFlow name="PreFlow"><Request><Step><Name>AM-SetTlsVariables</Name></Step></Request></PreFlow>
        <HTTPTargetConnection>
          <SSLInfo>
            <Enabled>true</Enabled>
            <TrustStore>{ssl.truststore}</TrustStore>
          </SSLInfo>
          <URL>https://${tls.backend}/v1</URL>
        </HTTPTargetConnection>
      </TargetEndpoint>
      """
    And the inline bundle is deployed to "test"
    When I send GET /tls/charges
    Then the response status is 200
