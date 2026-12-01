Feature: Keystores uploaded through the management API serve a target's TLS
  A truststore and a client keystore are created and filled through the
  management API; a proxy whose target names them calls a backend that
  requires a client certificate.

  # Apigee: reference/apis/apigee/rest/v1/organizations.environments.keystores.aliases/create
  # Apigee: reference/api-proxy-configuration-reference#advancedtargetendpoint
  Scenario: A truststore and a keystore uploaded as PEM files are used for two-way TLS
    Given the test CA certificate is kept as "ca"
    And the certificate "gateway-client" from the test CA is kept as "client"
    And a TLS backend that requires a client certificate
    And a proxy "tls" with base path "/tls" that runs "" on the request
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
    When I call the management API POST /environments/test/keystores with body:
      """
      {"name": "backend-truststore"}
      """
    And I call the management API POST /environments/test/keystores/backend-truststore/aliases?alias=ca&format=keycertfile with the form:
      | field    | value      |
      | certFile | ${ca.cert} |
    And I call the management API POST /environments/test/keystores with body:
      """
      {"name": "gateway-keystore"}
      """
    And I call the management API POST /environments/test/keystores/gateway-keystore/aliases?alias=gateway-client&format=keycertfile with the form:
      | field    | value          |
      | keyFile  | ${client.key}  |
      | certFile | ${client.cert} |
    And I deploy the inline bundle to "test"
    Then the deployment succeeds
    When I send GET /tls/charges
    Then the response status is 200
    And the TLS backend saw the client certificate "gateway-client"
