Feature: JavaScript httpClient over TLS with the policy's SSLInfo
  `<SSLInfo>` of the JavaScript policy "Specifies the properties used to
  configure TLS for all HTTP client instances created by the JavaScript
  policy", configured as for a TargetEndpoint. The proxy has no target: the
  only call the TLS backend sees is the script's.

  Background:
    Given the truststore "myTruststore" in "test" holds the test CA
    And this proxy endpoint XML:
      """
      <ProxyEndpoint name="default">
        <PreFlow name="PreFlow">
          <Request>
            <Step>
              <Name>JS-Callout</Name>
            </Step>
          </Request>
          <Response>
            <Step>
              <Name>AM-Reply</Name>
            </Step>
          </Response>
        </PreFlow>
        <HTTPProxyConnection>
          <BasePath>/mashup</BasePath>
        </HTTPProxyConnection>
        <RouteRule name="noroute"/>
      </ProxyEndpoint>
      """
    And this policy XML:
      """
      <AssignMessage name="AM-Reply">
        <Set>
          <Payload contentType="text/plain">{out}</Payload>
          <StatusCode>200</StatusCode>
        </Set>
        <IgnoreUnresolvedVariables>true</IgnoreUnresolvedVariables>
        <AssignTo createNew="true" transport="http" type="response"/>
      </AssignMessage>
      """

  # Apigee: reference/policies/javascript-policy#sslinfo
  # "The process of configuring TLS for an HTTP client is the same process
  # used to configure TLS for a TargetEndpoint/TargetServer."
  Scenario: The TrustStore of SSLInfo is trusted by httpClient
    Given a TLS backend
    And this policy XML:
      """
      <Javascript name="JS-Callout" timeLimit="2000">
        <SSLInfo>
          <Enabled>true</Enabled>
          <TrustStore>myTruststore</TrustStore>
        </SSLInfo>
        <Source>
          var exchange = httpClient.get('https://${tls.backend}/v1/hello');
          exchange.waitForComplete();
          context.setVariable('out', exchange.isSuccess() ? 'status ' + exchange.getResponse().status : 'error');
        </Source>
      </Javascript>
      """
    And the inline bundle is deployed to "test"
    When I send GET /mashup
    Then the response status is 200
    And the response body is "status 200"
    And the TLS backend received a request with path "/v1/hello"
    And the TLS backend saw no client certificate

  # Apigee: reference/policies/javascript-policy#sslinfo
  # The element's sample: ClientAuthEnabled, KeyStore through a reference,
  # KeyAlias and TrustStore.
  Scenario: Two-way TLS presents the KeyAlias's certificate
    Given a TLS backend that requires a client certificate
    And the keystore "gateway-keystore" in "test" holds the certificate "gateway-client" under the alias "myKey"
    And the reference "keystoreRef" in "test" refers to the keystore "gateway-keystore"
    And this policy XML:
      """
      <Javascript name="JS-Callout" timeLimit="2000">
        <SSLInfo>
          <Enabled>true</Enabled>
          <ClientAuthEnabled>true</ClientAuthEnabled>
          <KeyStore>ref://keystoreRef</KeyStore>
          <KeyAlias>myKey</KeyAlias>
          <TrustStore>myTruststore</TrustStore>
        </SSLInfo>
        <Source>
          var exchange = httpClient.get('https://${tls.backend}/v1/hello');
          exchange.waitForComplete();
          context.setVariable('out', exchange.isSuccess() ? 'status ' + exchange.getResponse().status : 'error');
        </Source>
      </Javascript>
      """
    And the inline bundle is deployed to "test"
    When I send GET /mashup
    Then the response status is 200
    And the response body is "status 200"
    And the TLS backend saw the client certificate "gateway-client"
