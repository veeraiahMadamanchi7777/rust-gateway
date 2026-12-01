Feature: A reference switches a keystore without a redeployment
  A target names its keystore as `ref://<reference>`; pointing the
  reference at another keystore through the management API changes the
  client certificate presented on the next call, with the same revision.

  # Apigee: system-administration/options-configuring-tls
  # Apigee: reference/apis/apigee/rest/v1/organizations.environments.references/update
  Scenario: Updating the reference changes the client certificate without redeploying
    Given a TLS backend that requires a client certificate
    And the truststore "backend-truststore" in "test" holds the test CA
    And the keystore "keystore-2026" in "test" holds the certificate "client-2026" under the alias "client"
    And the keystore "keystore-2027" in "test" holds the certificate "client-2027" under the alias "client"
    And a proxy "tls" with base path "/tls" that runs "" on the request
    And this target endpoint XML:
      """
      <TargetEndpoint name="default">
        <HTTPTargetConnection>
          <SSLInfo>
            <Enabled>true</Enabled>
            <ClientAuthEnabled>true</ClientAuthEnabled>
            <KeyStore>ref://client-keystore</KeyStore>
            <KeyAlias>client</KeyAlias>
            <TrustStore>backend-truststore</TrustStore>
          </SSLInfo>
          <URL>https://${tls.backend}/v1</URL>
        </HTTPTargetConnection>
      </TargetEndpoint>
      """
    When I call the management API POST /environments/test/references with body:
      """
      {"name": "client-keystore", "resourceType": "KeyStore", "refers": "keystore-2026"}
      """
    And I deploy the inline bundle to "test"
    And I send GET /tls/charges
    Then the response status is 200
    And the TLS backend saw the client certificate "client-2026"
    When I call the management API PUT /environments/test/references/client-keystore with body:
      """
      {"name": "client-keystore", "resourceType": "KeyStore", "refers": "keystore-2027"}
      """
    And I send GET /tls/charges
    Then the response status is 200
    And the TLS backend saw the client certificate "client-2027"
    And the gateway has parsed 1 bundle archive
