Feature: Health monitors and the target server's TLS settings
  `<UseTargetServerSSLInfo>` in an `<HTTPMonitor>` request makes the
  health check use the target server's `sSLInfo`.

  Background:
    Given a proxy "tls" with base path "/tls" that runs "" on the request
    And the truststore "backend-truststore" in "test" holds the test CA
    And a TLS backend
    And the target server "target1" in "test" points at the TLS backend with sSLInfo:
      """
      {"enabled": true, "trustStore": "backend-truststore"}
      """

  # Apigee: deploy/load-balancing-across-backend-servers (HTTPMonitor/Request configuration elements)
  Scenario: With UseTargetServerSSLInfo the health check reaches a backend with a private CA
    Given this target endpoint XML:
      """
      <TargetEndpoint name="default">
        <HTTPTargetConnection>
          <LoadBalancer><Server name="target1"/></LoadBalancer>
          <HealthMonitor>
            <IsEnabled>true</IsEnabled>
            <IntervalInSec>1</IntervalInSec>
            <HTTPMonitor>
              <Request>
                <UseTargetServerSSLInfo>true</UseTargetServerSSLInfo>
                <ConnectTimeoutInSec>2</ConnectTimeoutInSec>
                <SocketReadTimeoutInSec>2</SocketReadTimeoutInSec>
                <Verb>GET</Verb>
                <Path>/healthz</Path>
              </Request>
              <SuccessResponse><ResponseCode>200</ResponseCode></SuccessResponse>
            </HTTPMonitor>
          </HealthMonitor>
        </HTTPTargetConnection>
      </TargetEndpoint>
      """
    And the inline bundle is deployed to "test"
    Then within 4000 ms the TLS backend received a request with path "/healthz"

  # Apigee: deploy/load-balancing-across-backend-servers (HTTPMonitor/Request configuration elements)
  Scenario: By default health monitors do not use the target server's TLS settings
    Given this target endpoint XML:
      """
      <TargetEndpoint name="default">
        <HTTPTargetConnection>
          <LoadBalancer><Server name="target1"/></LoadBalancer>
          <HealthMonitor>
            <IsEnabled>true</IsEnabled>
            <IntervalInSec>1</IntervalInSec>
            <HTTPMonitor>
              <Request>
                <SocketReadTimeoutInSec>2</SocketReadTimeoutInSec>
                <Verb>GET</Verb>
                <Path>/healthz</Path>
              </Request>
              <SuccessResponse><ResponseCode>200</ResponseCode></SuccessResponse>
            </HTTPMonitor>
          </HealthMonitor>
        </HTTPTargetConnection>
      </TargetEndpoint>
      """
    And the inline bundle is deployed to "test"
    Then after 2500 ms the TLS backend has received no request
