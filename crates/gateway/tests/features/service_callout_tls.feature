Feature: ServiceCallout over TLS
  `<HTTPTargetConnection>/<SSLInfo>` of the ServiceCallout reference, with
  key stores, trust stores and references as the TargetEndpoint reads them
  (the page points to "Options for configuring TLS" for the elements).
  The proxy has no target: the only call the TLS backend sees is the
  callout.

  Background:
    Given the truststore "myTruststore" in "test" holds the test CA
    And this proxy endpoint XML:
      """
      <ProxyEndpoint name="default">
        <PreFlow name="PreFlow">
          <Request>
            <Step>
              <Name>Service-Callout-1</Name>
            </Step>
          </Request>
          <Response>
            <Step>
              <Name>AM-Reply</Name>
            </Step>
          </Response>
        </PreFlow>
        <HTTPProxyConnection>
          <BasePath>/callout</BasePath>
        </HTTPProxyConnection>
        <RouteRule name="noroute"/>
      </ProxyEndpoint>
      """
    And this policy XML:
      """
      <AssignMessage name="AM-Reply">
        <Set>
          <Headers>
            <Header name="X-Callout-Status">{calloutResponse.status.code}</Header>
            <Header name="X-Expected-CN">{servicecallout.Service-Callout-1.expectedcn}</Header>
          </Headers>
          <StatusCode>200</StatusCode>
        </Set>
        <IgnoreUnresolvedVariables>true</IgnoreUnresolvedVariables>
        <AssignTo createNew="true" transport="http" type="response"/>
      </AssignMessage>
      """

  # Apigee: reference/policies/service-callout-policy#httptargetconnection-sslinfo-element
  # "The policy supports requests over HTTP and HTTPS."
  Scenario: One-way TLS: the service's certificate is checked against the TrustStore
    Given a TLS backend
    And this policy XML:
      """
      <ServiceCallout name="Service-Callout-1">
        <Response>calloutResponse</Response>
        <HTTPTargetConnection>
          <URL>https://${tls.backend}/v1/charges</URL>
          <SSLInfo>
            <Enabled>true</Enabled>
            <TrustStore>myTruststore</TrustStore>
          </SSLInfo>
        </HTTPTargetConnection>
      </ServiceCallout>
      """
    And the inline bundle is deployed to "test"
    When I send GET /callout
    Then the response status is 200
    And the response header "X-Callout-Status" is "200"
    And the TLS backend received a request with path "/v1/charges"
    And the TLS backend saw no client certificate

  # Apigee: reference/policies/service-callout-policy#httptargetconnection-sslinfo-element
  # The page's SSLInfo example: ClientAuthEnabled with the KeyStore named
  # through a reference, a KeyAlias and a TrustStore.
  Scenario: The documented two-way TLS example presents the KeyAlias's certificate
    Given a TLS backend that requires a client certificate
    And the keystore "gateway-keystore" in "test" holds the certificate "gateway-client" under the alias "myKey"
    And the reference "mykeystoreref" in "test" refers to the keystore "gateway-keystore"
    And this policy XML:
      """
      <ServiceCallout name="Service-Callout-1">
        <Response>calloutResponse</Response>
        <HTTPTargetConnection>
            <URL>https://${tls.backend}</URL>
            <SSLInfo>
                <Enabled>true</Enabled>
                <ClientAuthEnabled>true</ClientAuthEnabled>
                <KeyStore>ref://mykeystoreref</KeyStore>
                <KeyAlias>myKey</KeyAlias>
                <TrustStore>myTruststore</TrustStore>
                <Ciphers/>
                <Protocols/>
            </SSLInfo>
        </HTTPTargetConnection>
      </ServiceCallout>
      """
    And the inline bundle is deployed to "test"
    When I send GET /callout
    Then the response status is 200
    And the response header "X-Callout-Status" is "200"
    And the TLS backend saw the client certificate "gateway-client"

  # Apigee: reference/policies/service-callout-policy#response-element
  # "If the remote call fails for any reason, the policy returns an error."
  # Apigee: reference/policies/service-callout-policy#runtime-errors
  Scenario: A service whose certificate is not trusted fails the call with ExecutionFailed
    Given a TLS backend whose certificate is from an unknown CA
    And this policy XML:
      """
      <ServiceCallout name="Service-Callout-1">
        <Response>calloutResponse</Response>
        <HTTPTargetConnection>
          <URL>https://${tls.backend}</URL>
          <SSLInfo>
            <Enabled>true</Enabled>
            <TrustStore>myTruststore</TrustStore>
          </SSLInfo>
        </HTTPTargetConnection>
      </ServiceCallout>
      """
    And the inline bundle is deployed to "test"
    When I send GET /callout
    Then the response status is 500
    And the fault code is "steps.servicecallout.ExecutionFailed"
    And the TLS backend received 0 requests

  # Apigee: reference/policies/service-callout-policy#response-element
  Scenario: A service that requires a client certificate refuses a callout without one
    Given a TLS backend that requires a client certificate
    And this policy XML:
      """
      <ServiceCallout name="Service-Callout-1">
        <Response>calloutResponse</Response>
        <HTTPTargetConnection>
          <URL>https://${tls.backend}</URL>
          <SSLInfo>
            <Enabled>true</Enabled>
            <TrustStore>myTruststore</TrustStore>
          </SSLInfo>
        </HTTPTargetConnection>
      </ServiceCallout>
      """
    And the inline bundle is deployed to "test"
    When I send GET /callout
    Then the response status is 500
    And the fault code is "steps.servicecallout.ExecutionFailed"
    And the TLS backend received 0 requests

  # Apigee: reference/policies/service-callout-policy#httptargetconnection-loadbalancer-element
  # Target servers bring their own TLS settings (sSLInfo), as for a
  # TargetEndpoint.
  Scenario: A load balanced callout uses the TLS settings of the target server
    Given a TLS backend
    And the target server "payments" in "test" points at the TLS backend with sSLInfo:
      """
      {"enabled": true, "trustStore": "myTruststore"}
      """
    And this policy XML:
      """
      <ServiceCallout name="Service-Callout-1">
        <Response>calloutResponse</Response>
        <HTTPTargetConnection>
          <LoadBalancer>
            <Server name="payments"/>
          </LoadBalancer>
          <Path>/v1/charges</Path>
        </HTTPTargetConnection>
      </ServiceCallout>
      """
    And the inline bundle is deployed to "test"
    When I send GET /callout
    Then the response status is 200
    And the response header "X-Callout-Status" is "200"
    And the TLS backend received a request with path "/v1/charges"

  # Apigee: reference/policies/service-callout-policy#flow-variables
  # servicecallout.{policy-name}.expectedcn: "The expected Common Name of
  # the TargetEndpoint ... meaningful only when the TargetEndpoint refers
  # to a TLS/SSL endpoint."
  @assumed
  # Assumed: the expected common name is the SSLInfo <CommonName> when one
  # is given, else the host of the URL.
  Scenario: servicecallout.<policy>.expectedcn holds the name the certificate is checked against
    Given a TLS backend whose certificate is for "payments.internal"
    And this policy XML:
      """
      <ServiceCallout name="Service-Callout-1">
        <Response>calloutResponse</Response>
        <HTTPTargetConnection>
          <URL>https://${tls.backend}</URL>
          <SSLInfo>
            <Enabled>true</Enabled>
            <TrustStore>myTruststore</TrustStore>
            <CommonName>payments.internal</CommonName>
          </SSLInfo>
        </HTTPTargetConnection>
      </ServiceCallout>
      """
    And the inline bundle is deployed to "test"
    When I send GET /callout
    Then the response status is 200
    And the response header "X-Expected-CN" is "payments.internal"
