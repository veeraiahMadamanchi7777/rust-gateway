Feature: MessageLogging over TLS with the environment's keystores and truststores

  # Apigee: reference/policies/message-logging-policy#syslog
  # SSLInfo: "You can configure the <SSLInfo> tag the same as you can on a
  # TargetEndpoint".
  Scenario: A truststore of the environment is trusted for syslog over TLS
    Given a syslog server listening on TLS with the certificate "localhost" from the test CA
    And the truststore "syslog-trust" in "test" holds the test CA
    And this policy XML:
      """
      <MessageLogging name="Log-TLS">
        <Syslog>
          <Message>trusted by the truststore</Message>
          <Host>localhost</Host>
          <Port>${syslog.port}</Port>
          <Protocol>TCP</Protocol>
          <PayloadOnly>true</PayloadOnly>
          <SSLInfo>
            <Enabled>true</Enabled>
            <TrustStore>syslog-trust</TrustStore>
          </SSLInfo>
        </Syslog>
      </MessageLogging>
      """
    And a proxy "weather" with base path "/weather" that runs "Log-TLS" on the request
    And the inline bundle is deployed to "test"
    When I send GET /weather
    Then the response status is 200
    And the syslog server receives the line:
      """
      trusted by the truststore
      """

  # Apigee: reference/policies/message-logging-policy#syslog
  # SSLInfo: "... including enabling two-way TLS/SSL".
  Scenario: Two-way TLS sends the client certificate of a keystore
    Given a syslog server listening on TLS with the certificate "localhost" from the test CA that requires a client certificate from the test CA
    And the truststore "syslog-trust" in "test" holds the test CA
    And the keystore "syslog-keys" in "test" holds the certificate "gateway-client" under the alias "client"
    And this policy XML:
      """
      <MessageLogging name="Log-mTLS">
        <Syslog>
          <Message>sent with a client certificate</Message>
          <Host>localhost</Host>
          <Port>${syslog.port}</Port>
          <Protocol>TCP</Protocol>
          <PayloadOnly>true</PayloadOnly>
          <SSLInfo>
            <Enabled>true</Enabled>
            <ClientAuthEnabled>true</ClientAuthEnabled>
            <KeyStore>syslog-keys</KeyStore>
            <KeyAlias>client</KeyAlias>
            <TrustStore>syslog-trust</TrustStore>
          </SSLInfo>
        </Syslog>
      </MessageLogging>
      """
    And a proxy "weather" with base path "/weather" that runs "Log-mTLS" on the request
    And the inline bundle is deployed to "test"
    When I send GET /weather
    Then the response status is 200
    And the syslog server receives the line:
      """
      sent with a client certificate
      """
