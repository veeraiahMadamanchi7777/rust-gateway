Feature: Expired OAuth tokens are purged
  Access tokens, refresh tokens and authorization codes are kept in a
  token store, not with the configuration records. An expired token is
  still reported as expired for a while, then purged: by default three
  days after it expires, as Apigee does.

  Background:
    Given this Apigee XML:
      """
      <APIProxy name="oauth" revision="1"/>
      """
    And this proxy endpoint XML:
      """
      <ProxyEndpoint name="default">
        <Flows>
          <Flow name="token">
            <Request><Step><Name>OA-Token</Name></Step></Request>
            <Condition>proxy.pathsuffix MatchesPath "/token"</Condition>
          </Flow>
          <Flow name="refresh">
            <Request><Step><Name>OA-Refresh</Name></Step></Request>
            <Condition>proxy.pathsuffix MatchesPath "/refresh"</Condition>
          </Flow>
          <Flow name="resource">
            <Request><Step><Name>OA-Verify</Name></Step></Request>
            <Response><Step><Name>AM-Resource</Name></Step></Response>
            <Condition>proxy.pathsuffix MatchesPath "/resource"</Condition>
          </Flow>
        </Flows>
        <HTTPProxyConnection><BasePath>/oauth</BasePath></HTTPProxyConnection>
        <RouteRule name="noroute"/>
      </ProxyEndpoint>
      """
    And this policy XML:
      """
      <OAuthV2 name="OA-Token">
        <Operation>GenerateAccessToken</Operation>
        <ExpiresIn>1800000</ExpiresIn>
        <RefreshTokenExpiresIn>604800000</RefreshTokenExpiresIn>
        <SupportedGrantTypes>
          <GrantType>password</GrantType>
          <GrantType>client_credentials</GrantType>
        </SupportedGrantTypes>
        <GenerateResponse enabled="true"/>
      </OAuthV2>
      """
    And this policy XML:
      """
      <OAuthV2 name="OA-Refresh">
        <Operation>RefreshAccessToken</Operation>
        <GenerateResponse enabled="true"/>
      </OAuthV2>
      """
    And this policy XML:
      """
      <OAuthV2 name="OA-Verify">
        <Operation>VerifyAccessToken</Operation>
      </OAuthV2>
      """
    And this policy XML:
      """
      <AssignMessage name="AM-Resource">
        <Set>
          <Payload contentType="application/json">{"ok":true}</Payload>
          <StatusCode>200</StatusCode>
        </Set>
        <AssignTo createNew="true" type="response"/>
      </AssignMessage>
      """
    And an API product "read-product" for the proxy "oauth" with the scopes "READ"
    And a developer "ada@example.com"
    And an app "mobile-app" of developer "ada@example.com" with:
      | apiProducts | read-product |
    And the inline bundle is deployed to "test" and kept
    And the request header "Authorization" is "Basic ${basic}"
    When I send POST /oauth/token with body:
      """
      grant_type=password&username=ada&password=secret
      """
    Then the response JSON at "access_token" is kept as "token"
    And the response JSON at "refresh_token" is kept as "refresh"

  # Apigee: api-platform/security/oauth/oauth-introduction ("tokens are purged from
  # storage three days after the token expires")
  Scenario: An access token two days past its expiry is still reported as expired
    Given the clock advances 2 days
    And the request header "Authorization" is "Bearer ${token}"
    When I send GET /oauth/resource
    Then the response status is 401
    And the fault code is "steps.oauth.v2.access_token_expired"

  # Apigee: api-platform/security/oauth/oauth-introduction ("tokens are purged from
  # storage three days after the token expires")
  Scenario: An access token purged three days after its expiry is no longer known
    Given the request header "Authorization" is "Basic ${basic}"
    When I send POST /oauth/token with body:
      """
      grant_type=client_credentials
      """
    Then the response JSON at "access_token" is kept as "client"
    Given the clock advances 4 days
    And the request header "Authorization" is "Bearer ${client}"
    When I send GET /oauth/resource
    Then the response status is 401
    And the fault code is "keymanagement.service.invalid_access_token"

  # Apigee: api-platform/security/oauth/oauth-introduction ("tokens are purged from
  # storage three days after the token expires")
  # @assumed: the page says when an access token is purged, not whether a refresh
  # token issued with it keeps it; it is kept while the refresh token lives, so that
  # a refresh still sees whether the access token was revoked.
  @assumed
  Scenario: A refresh token outlives the expired access token issued with it
    Given the clock advances 5 days
    And the request header "Authorization" is "Bearer ${token}"
    When I send GET /oauth/resource
    Then the response status is 401
    And the fault code is "steps.oauth.v2.access_token_expired"
    Given the request header "Authorization" is "Basic ${basic}"
    When I send POST /oauth/refresh with body:
      """
      grant_type=refresh_token&refresh_token=${refresh}
      """
    Then the response status is 200
    And the response JSON at "access_token" is a string

  # Apigee: api-platform/security/oauth/oauth-introduction ("tokens are purged from
  # storage three days after the token expires")
  Scenario: A refresh token purged three days after its expiry is invalid
    Given the clock advances 11 days
    And the request header "Authorization" is "Basic ${basic}"
    When I send POST /oauth/refresh with body:
      """
      grant_type=refresh_token&refresh_token=${refresh}
      """
    Then the response status is 400
    And the response JSON at "ErrorCode" is "invalid_request"
    And the response JSON at "Error" is "Invalid Refresh Token"
