Feature: OAuthV2 RefreshAccessToken, RFC-compliant responses and third-party tokens
  A refresh token buys a new access token. RFCCompliantRequestResponse
  changes the shape of the responses; ExternalAuthorization and
  StoreToken bring tokens made elsewhere into the gateway.

  Background:
    Given this Apigee XML:
      """
      <APIProxy name="oauth" revision="1"/>
      """
    And this proxy endpoint XML:
      """
      <ProxyEndpoint name="default">
        <PreFlow name="PreFlow">
          <Request>
            <Step><Name>AM-External</Name><Condition>request.header.validated-elsewhere = "yes"</Condition></Step>
          </Request>
        </PreFlow>
        <Flows>
          <Flow name="token">
            <Request><Step><Name>OA-Token</Name></Step></Request>
            <Condition>proxy.pathsuffix MatchesPath "/token"</Condition>
          </Flow>
          <Flow name="refresh">
            <Request><Step><Name>OA-Refresh</Name></Step></Request>
            <Response>
              <Step><Name>AM-Vars</Name><Condition>request.queryparam.show = "vars"</Condition></Step>
            </Response>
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
      <AssignMessage name="AM-External">
        <DisplayName>Assign Message - Set Variable</DisplayName>
        <AssignVariable>
          <Name>oauth_external_authorization_status</Name>
          <Value>true</Value>
        </AssignVariable>
        <IgnoreUnresolvedVariables>true</IgnoreUnresolvedVariables>
      </AssignMessage>
      """
    And this policy XML:
      """
      <OAuthV2 name="OA-Token">
        <Operation>GenerateAccessToken</Operation>
        <ExpiresIn>1800000</ExpiresIn>
        <RefreshTokenExpiresIn>28800000</RefreshTokenExpiresIn>
        <SupportedGrantTypes>
          <GrantType>password</GrantType>
          <GrantType>client_credentials</GrantType>
        </SupportedGrantTypes>
        <Attributes>
          <Attribute name="tenant" ref="request.header.tenant" display="false"/>
        </Attributes>
        <GenerateResponse enabled="true"/>
      </OAuthV2>
      """
    And this policy XML:
      """
      <OAuthV2 name="OA-Refresh">
        <Operation>RefreshAccessToken</Operation>
        <GenerateResponse enabled="true"/>
        <ExpiresIn>1800000</ExpiresIn>
        <RefreshTokenExpiresIn>28800000</RefreshTokenExpiresIn>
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
      <AssignMessage name="AM-Vars">
        <Set>
          <Payload contentType="application/json">{"access_token":"{oauthv2accesstoken.OA-Refresh.access_token}","expires_in":"{oauthv2accesstoken.OA-Refresh.expires_in}","refresh_token":"{oauthv2accesstoken.OA-Refresh.refresh_token}","refresh_token_expires_in":"{oauthv2accesstoken.OA-Refresh.refresh_token_expires_in}","refresh_token_issued_at":"{oauthv2accesstoken.OA-Refresh.refresh_token_issued_at}","refresh_token_status":"{oauthv2accesstoken.OA-Refresh.refresh_token_status}"}</Payload>
          <StatusCode>200</StatusCode>
        </Set>
        <IgnoreUnresolvedVariables>true</IgnoreUnresolvedVariables>
        <AssignTo createNew="true" type="response"/>
      </AssignMessage>
      """
    And this policy XML:
      """
      <AssignMessage name="AM-Resource">
        <Set>
          <Payload contentType="application/json">{"client_id":"{client_id}","tenant":"{accesstoken.tenant}"}</Payload>
          <StatusCode>200</StatusCode>
        </Set>
        <IgnoreUnresolvedVariables>true</IgnoreUnresolvedVariables>
        <AssignTo createNew="true" type="response"/>
      </AssignMessage>
      """
    And an API product "read-product" for the proxy "oauth" with the scopes "READ WRITE"
    And a developer "ada@example.com"
    And an app "mobile-app" of developer "ada@example.com" with:
      | apiProducts | read-product |

  Rule: Refreshing an access token

    Background:
      Given the inline bundle is deployed to "test" and kept
      And the request header "Authorization" is "Basic ${basic}"
      And the request header "tenant" is "blue"
      When I send POST /oauth/token with body:
        """
        grant_type=password&username=ada&password=secret
        """
      Then the response JSON at "access_token" is kept as "token"
      And the response JSON at "refresh_token" is kept as "refresh"
      Given the request body is:
        """
        grant_type=refresh_token&refresh_token=${refresh}
        """

    # Apigee: security/oauth/access-tokens#refreshinganaccesstoken-returns
    Scenario: A refresh token is exchanged for a new access token and a new refresh token
      When I send POST /oauth/refresh
      Then the response status is 200
      And the response JSON at "token_type" is "BearerToken"
      And the response JSON at "expires_in" is "1799"
      And the response JSON at "refresh_token_expires_in" is "28799"
      And the response JSON at "refresh_token_status" is "approved"
      And the response JSON at "refresh_count" is "1"
      And the response JSON at "scope" is "READ WRITE"
      And the response JSON at "client_id" is "${key}"
      Given the response JSON at "access_token" is kept as "renewed"
      And the request header "Authorization" is "Bearer ${renewed}"
      When I send GET /oauth/resource
      Then the response status is 200

    # Apigee: security/oauth/access-tokens#refreshinganaccesstoken-returns
    # Apigee: reference/policies/oauth-http-status-code-reference#refreshtoken-invalidrefreshtoken
    Scenario: After a refresh the original refresh token is no longer valid
      When I send POST /oauth/refresh
      Then the response status is 200
      When I send POST /oauth/refresh
      Then the response status is 400
      And the response JSON at "ErrorCode" is "invalid_request"
      And the response JSON at "Error" is "Invalid Refresh Token"

    # Apigee: reference/policies/oauthv2-policy#reuserefreshtoken
    Scenario: With <ReuseRefreshToken> the same refresh token keeps working until it expires
      Given this policy XML:
        """
        <OAuthV2 name="OA-Refresh">
          <Operation>RefreshAccessToken</Operation>
          <GenerateResponse enabled="true"/>
          <ReuseRefreshToken>true</ReuseRefreshToken>
        </OAuthV2>
        """
      And the inline bundle is deployed to "test"
      When I send POST /oauth/refresh
      Then the response status is 200
      And the response JSON at "refresh_token" is "${refresh}"
      And the response JSON at "refresh_count" is "1"
      When I send POST /oauth/refresh
      Then the response status is 200
      And the response JSON at "refresh_token" is "${refresh}"
      And the response JSON at "refresh_count" is "2"
      Given the clock advances 9 hours
      When I send POST /oauth/refresh
      Then the response status is 400

    # Apigee: reference/policies/oauthv2-policy#RFCCompliantRequestResponseElement
    Scenario: An expired refresh token gets the non-compliant error by default
      Given the clock advances 9 hours
      When I send POST /oauth/refresh
      Then the response status is 400
      And the response JSON at "ErrorCode" is "InvalidRequest"
      And the response JSON at "Error" is "Refresh Token expired"
      And the response header "Cache-Control" is absent

    # Apigee: reference/policies/oauthv2-policy#RFCCompliantRequestResponseElement
    Scenario: With RFCCompliantRequestResponse an expired refresh token gets invalid_grant
      Given this policy XML:
        """
        <OAuthV2 name="OA-Refresh">
          <Operation>RefreshAccessToken</Operation>
          <GenerateResponse enabled="true"/>
          <RFCCompliantRequestResponse>true</RFCCompliantRequestResponse>
        </OAuthV2>
        """
      And the inline bundle is deployed to "test"
      And the clock advances 9 hours
      When I send POST /oauth/refresh
      Then the response status is 400
      And the response JSON at "error" is "invalid_grant"
      And the response JSON at "error_description" is "refresh token expired"
      And the response header "Cache-Control" is "no-store"
      And the response header "Pragma" is "no-cache"

    # Apigee: reference/policies/oauthv2-policy#attributesattribute-displayingorhidingcustomattributesintheresponse
    Scenario: An attribute hidden when the token was issued shows up in the refresh response
      When I send POST /oauth/token with body:
        """
        grant_type=password&username=ada&password=secret
        """
      Then the response JSON at "tenant" is "null"
      Given the response JSON at "refresh_token" is kept as "second"
      When I send POST /oauth/refresh with body:
        """
        grant_type=refresh_token&refresh_token=${second}
        """
      Then the response JSON at "tenant" is "blue"
      Given the response JSON at "access_token" is kept as "renewed"
      And the request header "Authorization" is "Bearer ${renewed}"
      When I send GET /oauth/resource
      Then the response JSON at "tenant" is "blue"

    # Apigee: reference/policies/oauthv2-policy#refreshtokenelement
    # Apigee: reference/policies/oauthv2-policy#oauthv2policy-runtimeerrors
    Scenario: <RefreshToken> names another place for the refresh token, and fails when it is not there
      Given this policy XML:
        """
        <OAuthV2 name="OA-Refresh">
          <Operation>RefreshAccessToken</Operation>
          <RefreshToken>request.queryparam.refreshtoken</RefreshToken>
        </OAuthV2>
        """
      And the inline bundle is deployed to "test"
      When I send POST /oauth/refresh?show=vars&refreshtoken=${refresh}
      Then the response status is 200
      When I send POST /oauth/refresh
      Then the response status is 500
      And the fault code is "steps.oauth.v2.FailedToResolveRefreshToken"

    # Apigee: security/oauth/access-tokens#refreshinganaccesstoken-returns
    Scenario: Without <GenerateResponse> the refreshed token is reported in flow variables only
      Given this policy XML:
        """
        <OAuthV2 name="OA-Refresh">
          <Operation>RefreshAccessToken</Operation>
          <ExpiresIn>1800000</ExpiresIn>
          <RefreshTokenExpiresIn>28800000</RefreshTokenExpiresIn>
        </OAuthV2>
        """
      And the inline bundle is deployed to "test"
      When I send POST /oauth/refresh?show=vars
      Then the response status is 200
      And the response JSON at "access_token" is a string
      And the response JSON at "expires_in" is "1799"
      And the response JSON at "refresh_token" is a string
      And the response JSON at "refresh_token_expires_in" is "28799"
      And the response JSON at "refresh_token_issued_at" is a string
      And the response JSON at "refresh_token_status" is "approved"

    # Apigee: reference/policies/oauth-http-status-code-reference#refreshtoken-invalidclientidwhengenerateresponseistrue
    Scenario: A refresh by an unknown client gets invalid_client
      Given the request header "Authorization" is "Basic bm9ib2R5Om5vdGhpbmc="
      When I send POST /oauth/refresh
      Then the response status is 401
      And the response JSON at "ErrorCode" is "invalid_client"
      And the response JSON at "Error" is "ClientId is Invalid"

    # Apigee: security/oauth/working-scopes#howarescopesassignedtoaccesstokens
    # Apigee: security/oauth/access-tokens#refreshinganaccesstoken-optionalparameters
    Scenario: A refresh that asks for a scope the token does not hold gets a token without scopes
      Given this policy XML:
        """
        <OAuthV2 name="OA-Refresh">
          <Operation>RefreshAccessToken</Operation>
          <Scope>request.formparam.scope</Scope>
          <GenerateResponse enabled="true"/>
        </OAuthV2>
        """
      And the inline bundle is deployed to "test"
      When I send POST /oauth/refresh with body:
        """
        grant_type=refresh_token&refresh_token=${refresh}&scope=ADMIN
        """
      Then the response status is 200
      And the response JSON at "scope" is ""

    # Apigee: security/oauth/working-scopes#howarescopesassignedtoaccesstokens
    # Apigee: security/oauth/access-tokens#refreshinganaccesstoken-optionalparameters
    Scenario: A refresh's scope parameter filters the token's scopes
      Given this policy XML:
        """
        <OAuthV2 name="OA-Refresh">
          <Operation>RefreshAccessToken</Operation>
          <Scope>request.formparam.scope</Scope>
          <GenerateResponse enabled="true"/>
        </OAuthV2>
        """
      And the inline bundle is deployed to "test"
      When I send POST /oauth/refresh with body:
        """
        grant_type=refresh_token&refresh_token=${refresh}&scope=WRITE ADMIN
        """
      Then the response status is 200
      And the response JSON at "scope" is "WRITE"

  Rule: RFC-compliant token responses

    # Apigee: reference/policies/oauthv2-policy#RFCCompliantRequestResponseElement
    Scenario: By default the token response is not RFC compliant
      Given the inline bundle is deployed to "test"
      And the request header "Authorization" is "Basic ${basic}"
      When I send POST /oauth/token with body:
        """
        grant_type=password&username=ada&password=secret
        """
      Then the response JSON at "token_type" is "BearerToken"
      And the response JSON at "expires_in" is a string
      And the response JSON at "refresh_token_expires_in" is a string
      And the response header "Cache-Control" is absent
      And the response header "Pragma" is absent

    # Apigee: reference/policies/oauthv2-policy#RFCCompliantRequestResponseElement
    Scenario: With RFCCompliantRequestResponse the token response follows RFC 6749
      Given this policy XML:
        """
        <OAuthV2 name="OA-Token">
          <Operation>GenerateAccessToken</Operation>
          <ExpiresIn>3600000</ExpiresIn>
          <RefreshTokenExpiresIn>345600000</RefreshTokenExpiresIn>
          <SupportedGrantTypes>
            <GrantType>password</GrantType>
          </SupportedGrantTypes>
          <RFCCompliantRequestResponse>true</RFCCompliantRequestResponse>
          <GenerateResponse enabled="true"/>
        </OAuthV2>
        """
      And the inline bundle is deployed to "test"
      And the request header "Authorization" is "Basic ${basic}"
      When I send POST /oauth/token with body:
        """
        grant_type=password&username=ada&password=secret
        """
      Then the response status is 200
      And the response JSON at "token_type" is "Bearer"
      And the response JSON at "expires_in" is a number
      And the response JSON at "refresh_token_expires_in" is a number
      And the response header "Cache-Control" is "no-store"
      And the response header "Pragma" is "no-cache"
      When I send POST /oauth/token with body:
        """
        grant_type=password&username=ada
        """
      Then the response status is 400
      And the response header "Cache-Control" is "no-store"
      And the response header "Pragma" is "no-cache"

  Rule: Third-party tokens

    Background:
      Given this policy XML:
        """
        <OAuthV2 name="OA-Token">
          <DisplayName>OAuth v2.0 1</DisplayName>
          <Attributes/>
          <ExternalAccessToken>request.header.external_access_token</ExternalAccessToken>
          <ExternalAuthorization>true</ExternalAuthorization>
          <Operation>GenerateAccessToken</Operation>
          <GenerateResponse enabled="true"/>
          <ReuseRefreshToken>false</ReuseRefreshToken>
          <StoreToken>true</StoreToken>
          <SupportedGrantTypes>
            <GrantType>client_credentials</GrantType>
          </SupportedGrantTypes>
          <ExpiresIn ref='flow.variable'>2400000</ExpiresIn>
        </OAuthV2>
        """

    # Apigee: security/oauth/use-third-party-oauth-system#exampleoauthv2policy
    # Apigee: security/oauth/use-third-party-oauth-system#notesontheflowandpolicyconfiguration
    Scenario: An external token is stored for a client the proxy validated itself
      Given the inline bundle is deployed to "test"
      And the request header "validated-elsewhere" is "yes"
      And the request header "external_access_token" is "TOKEN-1092837373654221"
      When I send POST /oauth/token with body:
        """
        grant_type=client_credentials&client_id=${key}
        """
      Then the response status is 200
      And the response JSON at "access_token" is "TOKEN-1092837373654221"
      And the response JSON at "client_id" is "${key}"
      And the response JSON at "expires_in" is "2399"
      Given the request header "Authorization" is "Bearer TOKEN-1092837373654221"
      When I send GET /oauth/resource
      Then the response status is 200
      And the response JSON at "client_id" is "${key}"

    # Apigee: security/oauth/use-third-party-oauth-system#notesontheflowandpolicyconfiguration
    Scenario: Without oauth_external_authorization_status the client credentials are still checked
      Given the inline bundle is deployed to "test"
      And the request header "external_access_token" is "TOKEN-1092837373654221"
      When I send POST /oauth/token with body:
        """
        grant_type=client_credentials&client_id=${key}
        """
      Then the response status is 401
      And the response JSON at "ErrorCode" is "invalid_client"

    # Apigee: security/oauth/use-third-party-oauth-system#letstalkaboutvalidatingclientcredentials
    Scenario: With external authorization the client id still has to be known
      Given the inline bundle is deployed to "test"
      And the request header "validated-elsewhere" is "yes"
      And the request header "external_access_token" is "TOKEN-1092837373654221"
      When I send POST /oauth/token with body:
        """
        grant_type=client_credentials&client_id=nobody
        """
      Then the response status is 401
      And the response JSON at "ErrorCode" is "invalid_client"

    # Apigee: reference/policies/oauthv2-policy#storetokenelement
    Scenario: Without <StoreToken> an external token is not kept
      Given this policy XML:
        """
        <OAuthV2 name="OA-Token">
          <ExternalAccessToken>request.header.external_access_token</ExternalAccessToken>
          <ExternalAuthorization>true</ExternalAuthorization>
          <Operation>GenerateAccessToken</Operation>
          <GenerateResponse enabled="true"/>
          <SupportedGrantTypes>
            <GrantType>client_credentials</GrantType>
          </SupportedGrantTypes>
        </OAuthV2>
        """
      And the inline bundle is deployed to "test"
      And the request header "validated-elsewhere" is "yes"
      And the request header "external_access_token" is "TOKEN-1092837373654221"
      When I send POST /oauth/token with body:
        """
        grant_type=client_credentials&client_id=${key}
        """
      Then the response status is 200
      And the response JSON at "access_token" is "TOKEN-1092837373654221"
      Given the request header "Authorization" is "Bearer TOKEN-1092837373654221"
      When I send GET /oauth/resource
      Then the response status is 401
