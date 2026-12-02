Feature: TLS from a target server's sSLInfo
  A target server's `sSLInfo` (Apigee's `TlsInfo`) configures TLS to that
  server, and takes precedence over the target endpoint's `<SSLInfo>`.

  Background:
    Given a proxy "tls" with base path "/tls" that runs "" on the request
    And a TLS backend that requires a client certificate
    And the truststore "truststore-name" in "test" holds the test CA
    And the truststore "wrong-truststore" in "test" holds another CA
    And the keystore "keystore-name" in "test" holds the certificate "keystore-alias" under the alias "keystore-alias"

  # Apigee: deploy/load-balancing-across-backend-servers (Configure two-way TLS/SSL)
  # Apigee: reference/apis/apigee/rest/v1/organizations.environments.targetservers#TlsInfo
  Scenario: A target server with two-way TLS is called with its key store, alias and trust store
    Given the target server "target1" in "test" points at the TLS backend with sSLInfo:
      """
      {"enabled": "true", "clientAuthEnabled": "true", "keyStore": "keystore-name",
       "keyAlias": "keystore-alias", "trustStore": "truststore-name",
       "ignoreValidationErrors": "false", "ciphers": []}
      """
    And this target endpoint XML:
      """
      <TargetEndpoint name="default">
        <HTTPTargetConnection>
          <LoadBalancer><Server name="target1"/></LoadBalancer>
          <Path>/v1</Path>
        </HTTPTargetConnection>
      </TargetEndpoint>
      """
    And the inline bundle is deployed to "test"
    When I send GET /tls/charges
    Then the response status is 200
    And the TLS backend received a request with path "/v1/charges"
    And the TLS backend saw the client certificate "keystore-alias"

  # Apigee: deploy/load-balancing-across-backend-servers (Configure strict SSL using the API)
  Scenario: sSLInfo written with JSON booleans, enforce and empty lists is read the same way
    Given the target server "target1" in "test" points at the TLS backend with sSLInfo:
      """
      {"enabled": true, "enforce": true, "clientAuthEnabled": true, "keyStore": "keystore-name",
       "keyAlias": "keystore-alias", "ciphers": [], "protocols": [],
       "ignoreValidationErrors": false, "trustStore": "truststore-name"}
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

  # Apigee: deploy/load-balancing-across-backend-servers (Configuring a target server for TLS/SSL)
  Scenario: The target server's sSLInfo takes precedence over the target endpoint's SSLInfo
    Given the target server "target1" in "test" points at the TLS backend with sSLInfo:
      """
      {"enabled": true, "clientAuthEnabled": true, "keyStore": "keystore-name",
       "keyAlias": "keystore-alias", "trustStore": "truststore-name"}
      """
    And this target endpoint XML:
      """
      <TargetEndpoint name="default">
        <HTTPTargetConnection>
          <SSLInfo>
            <Enabled>true</Enabled>
            <TrustStore>wrong-truststore</TrustStore>
          </SSLInfo>
          <LoadBalancer><Server name="target1"/></LoadBalancer>
        </HTTPTargetConnection>
      </TargetEndpoint>
      """
    And the inline bundle is deployed to "test"
    When I send GET /tls/charges
    Then the response status is 200
    And the TLS backend saw the client certificate "keystore-alias"

  # Apigee: deploy/load-balancing-across-backend-servers (Configuring a target server for TLS/SSL)
  Scenario: The endpoint's SSLInfo does not repair a target server's sSLInfo
    Given the target server "target1" in "test" points at the TLS backend with sSLInfo:
      """
      {"enabled": true, "trustStore": "wrong-truststore"}
      """
    And this target endpoint XML:
      """
      <TargetEndpoint name="default">
        <HTTPTargetConnection>
          <SSLInfo>
            <Enabled>true</Enabled>
            <ClientAuthEnabled>true</ClientAuthEnabled>
            <KeyStore>keystore-name</KeyStore>
            <KeyAlias>keystore-alias</KeyAlias>
            <TrustStore>truststore-name</TrustStore>
          </SSLInfo>
          <LoadBalancer><Server name="target1"/></LoadBalancer>
        </HTTPTargetConnection>
      </TargetEndpoint>
      """
    And the inline bundle is deployed to "test"
    When I send GET /tls/charges
    Then the response status is 503
    And the TLS backend received 0 requests

  # Apigee: deploy/load-balancing-across-backend-servers (Configure strict SSL enforcement)
  Scenario: protocols, ciphers and commonName of a target server are applied
    Given the target server "target1" in "test" points at the TLS backend with sSLInfo:
      """
      {"enabled": true, "clientAuthEnabled": true, "keyStore": "keystore-name",
       "keyAlias": "keystore-alias", "trustStore": "truststore-name",
       "protocols": ["TLSv1.2"], "ciphers": ["TLS_ECDHE_ECDSA_WITH_AES_128_GCM_SHA256"],
       "commonName": {"value": "localhost"}}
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
    And the TLS backend negotiated the protocol "TLSv1.2"
    And the TLS backend negotiated the cipher "TLS_ECDHE_ECDSA_WITH_AES_128_GCM_SHA256"

  @assumed
  # Assumed: the pages give precedence only when both define a block; a server without sSLInfo is called with the endpoint's SSLInfo, TLS included
  Scenario: A target server without sSLInfo uses the target endpoint's SSLInfo
    Given the target server "target1" in "test" points at the TLS backend with sSLInfo:
      """
      null
      """
    And this target endpoint XML:
      """
      <TargetEndpoint name="default">
        <HTTPTargetConnection>
          <SSLInfo>
            <Enabled>true</Enabled>
            <ClientAuthEnabled>true</ClientAuthEnabled>
            <KeyStore>keystore-name</KeyStore>
            <KeyAlias>keystore-alias</KeyAlias>
            <TrustStore>truststore-name</TrustStore>
          </SSLInfo>
          <LoadBalancer><Server name="target1"/></LoadBalancer>
        </HTTPTargetConnection>
      </TargetEndpoint>
      """
    And the inline bundle is deployed to "test"
    When I send GET /tls/charges
    Then the response status is 200
    And the TLS backend saw the client certificate "keystore-alias"
