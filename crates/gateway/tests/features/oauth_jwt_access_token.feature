Feature: OAuthV2 JWT access tokens
  The JWT operations of OAuthV2 issue, verify and refresh access tokens
  in JWT format (RFC 9068) instead of opaque strings.

  Background:
    Given this Apigee XML:
      """
      <APIProxy name="oauth" revision="1"/>
      """
    And the file "crates/gw-policies/tests/fixtures/jwt/private.pem" is kept as "private_pem"
    And the file "crates/gw-policies/tests/fixtures/jwt/public.pem" is kept as "public_pem"
    And this proxy endpoint XML:
      """
      <ProxyEndpoint name="default">
        <PreFlow name="PreFlow">
          <Request><Step><Name>AM-Keys</Name></Step></Request>
        </PreFlow>
        <Flows>
          <Flow name="token">
            <Request><Step><Name>OA-Token</Name></Step></Request>
            <Condition>proxy.pathsuffix MatchesPath "/token"</Condition>
          </Flow>
          <Flow name="implicit">
            <Request><Step><Name>OA-Implicit</Name></Step></Request>
            <Condition>proxy.pathsuffix MatchesPath "/implicit"</Condition>
          </Flow>
          <Flow name="refresh">
            <Request><Step><Name>OA-Refresh</Name></Step></Request>
            <Condition>proxy.pathsuffix MatchesPath "/refresh"</Condition>
          </Flow>
          <Flow name="revoke">
            <Request><Step><Name>OA-Invalidate</Name></Step></Request>
            <Condition>proxy.pathsuffix MatchesPath "/revoke"</Condition>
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
      <AssignMessage name="AM-Keys">
        <AssignVariable>
          <Name>private.mysecretkey</Name>
          <Value>0123456789abcdef0123456789abcdef</Value>
        </AssignVariable>
        <AssignVariable>
          <Name>private.othersecret</Name>
          <Value>fedcba9876543210fedcba9876543210</Value>
        </AssignVariable>
        <AssignVariable>
          <Name>private.shortsecret</Name>
          <Value>too-short</Value>
        </AssignVariable>
        <AssignVariable>
          <Name>private.rsa-privatekey-1</Name>
          <Value>${private_pem}</Value>
        </AssignVariable>
        <AssignVariable>
          <Name>rsa-publickey-1</Name>
          <Value>${public_pem}</Value>
        </AssignVariable>
      </AssignMessage>
      """
    And this policy XML:
      """
      <OAuthV2 name="OA-Token">
        <Operation>GenerateJWTAccessToken</Operation>
        <SupportedGrantTypes>
          <GrantType>client_credentials</GrantType>
          <GrantType>password</GrantType>
        </SupportedGrantTypes>
        <GenerateResponse enabled="true"/>
        <Algorithm>HS256</Algorithm>
        <SecretKey>
          <Value ref="private.mysecretkey"/>
        </SecretKey>
        <AppEndUser>request.header.app-user</AppEndUser>
        <ExpiresIn ref="kvm.oauth.expires_in">1800000</ExpiresIn>
      </OAuthV2>
      """
    And this policy XML:
      """
      <OAuthV2 name="OA-Implicit">
        <Operation>GenerateJWTAccessTokenImplicitGrant</Operation>
        <GenerateResponse enabled="true"/>
        <Algorithm>HS256</Algorithm>
        <SecretKey>
          <Value ref="private.mysecretkey"/>
        </SecretKey>
      </OAuthV2>
      """
    And this policy XML:
      """
      <OAuthV2 name="OA-Refresh">
        <Operation>RefreshJWTAccessToken</Operation>
        <GenerateResponse enabled="true"/>
        <Algorithm>HS256</Algorithm>
        <SecretKey>
          <Value ref="private.mysecretkey"/>
        </SecretKey>
        <RefreshTokenExpiresIn ref="kvm.oauth.expires_in">3600000</RefreshTokenExpiresIn>
      </OAuthV2>
      """
    And this policy XML:
      """
      <OAuthV2 name="OA-Verify">
        <Operation>VerifyJWTAccessToken</Operation>
        <Algorithm>HS256</Algorithm>
        <SecretKey>
          <Value ref="private.mysecretkey"/>
        </SecretKey>
      </OAuthV2>
      """
    And this policy XML:
      """
      <OAuthV2 name="OA-Invalidate">
        <Operation>InvalidateToken</Operation>
        <Tokens>
          <Token type="accesstoken" cascade="true">request.queryparam.token</Token>
        </Tokens>
      </OAuthV2>
      """
    And this policy XML:
      """
      <AssignMessage name="AM-Resource">
        <Set>
          <Payload contentType="application/json">{"client_id":"{client_id}","app":"{developer.app.name}","scope":"{scope}","product":"{apiproduct.name}"}</Payload>
          <StatusCode>200</StatusCode>
        </Set>
        <IgnoreUnresolvedVariables>true</IgnoreUnresolvedVariables>
        <AssignTo createNew="true" type="response"/>
      </AssignMessage>
      """
    And an API product "read-product" for the proxy "oauth" with the scopes "READ"
    And a developer "ada@example.com"
    And an app "mobile-app" of developer "ada@example.com" with:
      | apiProducts | read-product                     |
      | callbackUrl | https://app.example.com/callback |
    And the request header "Authorization" is "Basic ${basic}"

  Rule: Generating

    # Apigee: security/oauth/using-jwt-oauth#generating-a-jwt-format-token-signed-with-an-hmac-algorithm
    # Apigee: security/oauth/using-jwt-oauth#header
    # Apigee: security/oauth/using-jwt-oauth#payload
    Scenario: GenerateJWTAccessToken returns a signed JWT with the documented header and claims
      Given the inline bundle is deployed to "test"
      When I send POST /oauth/token with body:
        """
        grant_type=client_credentials
        """
      Then the response status is 200
      Given the response JSON at "access_token" is kept as "jwt"
      Then the access token JWT "jwt" has the header "alg" equal to "HS256"
      And the access token JWT "jwt" has the header "typ" equal to "at+JWT"
      And the access token JWT "jwt" has the claim "sub" equal to "${key}"
      And the access token JWT "jwt" has the claim "client_id" equal to "${key}"
      And the access token JWT "jwt" has the claim "scope" equal to "READ"
      And the access token JWT "jwt" has the claim "iss"
      And the access token JWT "jwt" has the claim "jti"
      And the access token JWT "jwt" has the claim "exp"
      And the access token JWT "jwt" has the claim "iat"

    # Apigee: security/oauth/using-jwt-oauth#sample-token-response
    # Apigee: security/oauth/using-jwt-oauth#unsupported-policy-elements
    Scenario: The JWT token response is RFC compliant
      Given the inline bundle is deployed to "test"
      When I send POST /oauth/token with body:
        """
        grant_type=client_credentials
        """
      Then the response JSON at "token_type" is "Bearer"
      And the response JSON at "expires_in" is "1799"
      And the response JSON at "expires_in" is a number
      And the response JSON at "api_product_list_json" is a array
      And the response JSON at "organization_name" is "acme"
      And the response JSON at "refresh_count" is "0"

    # Apigee: security/oauth/using-jwt-oauth#payload
    Scenario: The subject is the app end user when one is given
      Given the inline bundle is deployed to "test"
      And the request header "app-user" is "ABC1234567"
      When I send POST /oauth/token with body:
        """
        grant_type=client_credentials
        """
      Given the response JSON at "access_token" is kept as "jwt"
      Then the access token JWT "jwt" has the claim "sub" equal to "ABC1234567"

    # Apigee: security/oauth/using-jwt-oauth#usage-notes
    # Apigee: security/oauth/using-jwt-oauth#sample-token-response
    Scenario: The password grant returns a JWT access token and an opaque refresh token
      Given the inline bundle is deployed to "test"
      When I send POST /oauth/token with body:
        """
        grant_type=password&username=ada&password=secret
        """
      Then the response status is 200
      And the response JSON at "refresh_token" is a string
      And the response JSON at "refresh_token_expires_in" is a number
      And the response JSON at "refresh_token_issued_at" is a string
      Given the response JSON at "access_token" is kept as "jwt"
      Then the access token JWT "jwt" has the header "typ" equal to "at+JWT"

    # Apigee: security/oauth/using-jwt-oauth#generating-a-jwt-format-token-with-the-implicit-grant-type
    Scenario: GenerateJWTAccessTokenImplicitGrant sends a JWT to the redirect URI
      Given the inline bundle is deployed to "test"
      When I send POST /oauth/implicit?response_type=token&client_id=${key} without following redirects
      Then the response status is 302
      And the redirect fragment parameter "access_token" is kept as "jwt"
      And the access token JWT "jwt" has the header "typ" equal to "at+JWT"
      And the access token JWT "jwt" has the claim "client_id" equal to "${key}"

    # Apigee: reference/policies/oauthv2-policy#secretkeyvalue
    # Apigee: reference/policies/oauthv2-policy#jwt-token-specific-runtime-errors
    Scenario: A secret shorter than the algorithm's minimum raises InsufficientKeyLength
      Given this policy XML:
        """
        <OAuthV2 name="OA-Token">
          <Operation>GenerateJWTAccessToken</Operation>
          <SupportedGrantTypes>
            <GrantType>client_credentials</GrantType>
          </SupportedGrantTypes>
          <Algorithm>HS256</Algorithm>
          <SecretKey>
            <Value ref="private.shortsecret"/>
          </SecretKey>
        </OAuthV2>
        """
      And the inline bundle is deployed to "test"
      When I send POST /oauth/token with body:
        """
        grant_type=client_credentials
        """
      Then the response status is 401
      And the fault code is "oauth.v2.InsufficientKeyLength"

  Rule: Verifying

    Background:
      Given the inline bundle is deployed to "test" and kept
      When I send POST /oauth/token with body:
        """
        grant_type=password&username=ada&password=secret
        """
      Then the response JSON at "access_token" is kept as "jwt"
      And the response JSON at "refresh_token" is kept as "refresh"
      Given the request header "Authorization" is "Bearer ${jwt}"

    # Apigee: security/oauth/using-jwt-oauth#verifying-a-jwt-access-token-signed-with-an-hmac-algorithm
    Scenario: VerifyJWTAccessToken accepts the token and identifies the app and product
      When I send GET /oauth/resource
      Then the response status is 200
      And the response JSON at "client_id" is "${key}"
      And the response JSON at "app" is "mobile-app"
      And the response JSON at "scope" is "READ"
      And the response JSON at "product" is "read-product"

    # Apigee: security/oauth/working-scopes#summary
    @assumed
    # Assumed: the page says the call fails but names no fault; InvalidAPICallAsNoApiProductMatchFound (401), checked after the product match, is assumed.
    Scenario: A JWT access token none of whose scopes the app still recognizes is refused
      When I call the management API PUT /apiproducts/read-product with body:
        """
        {"name":"read-product","displayName":"read-product","approvalType":"auto","environments":["test"],"proxies":["oauth"],"apiResources":["/","/**"],"scopes":["OTHER"]}
        """
      Then the management API status is 200
      When I send GET /oauth/resource
      Then the response status is 401
      And the fault name is "InvalidAPICallAsNoApiProductMatchFound"

    # Apigee: reference/policies/oauthv2-policy#verificationerrors
    Scenario: A token signed with another secret raises InvalidJWTSignature
      Given this policy XML:
        """
        <OAuthV2 name="OA-Verify">
          <Operation>VerifyJWTAccessToken</Operation>
          <Algorithm>HS256</Algorithm>
          <SecretKey>
            <Value ref="private.othersecret"/>
          </SecretKey>
        </OAuthV2>
        """
      And the inline bundle is deployed to "test"
      When I send GET /oauth/resource
      Then the response status is 401
      And the fault code is "oauth.v2.InvalidJWTSignature"

    # Apigee: reference/policies/oauthv2-policy#verificationerrors
    Scenario: A token signed with another algorithm than the policy's raises JWTAlgorithmMismatch
      Given this policy XML:
        """
        <OAuthV2 name="OA-Verify">
          <Operation>VerifyJWTAccessToken</Operation>
          <Algorithm>RS256</Algorithm>
          <PublicKey>
            <Value ref="rsa-publickey-1"/>
          </PublicKey>
        </OAuthV2>
        """
      And the inline bundle is deployed to "test"
      When I send GET /oauth/resource
      Then the response status is 401
      And the fault code is "oauth.v2.JWTAlgorithmMismatch"

    # Apigee: reference/policies/oauthv2-policy#verificationerrors
    Scenario: Something that is not a JWT raises JWTDecodingFailed
      Given the request header "Authorization" is "Bearer not-a-jwt"
      When I send GET /oauth/resource
      Then the response status is 401
      And the fault code is "oauth.v2.JWTDecodingFailed"

    # Apigee: reference/policies/oauthv2-policy#verificationerrors
    Scenario: A JWT whose type is not at+JWT raises InvalidTypeInJWTHeader
      Given the request header "Authorization" is "Bearer eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJpc3MiOiJodHRwczovL2FwaS5leGFtcGxlLmNvbS9vYXV0aCIsInN1YiI6ImFiYyIsImp0aSI6ImotMSIsImV4cCI6NDEwMjQ0NDgwMCwiaWF0IjoxNzAwMDAwMDAwLCJjbGllbnRfaWQiOiJhYmMiLCJzY29wZSI6IiJ9.1I7uIVm6p5LMOoM-62ywT1LN5oL9EBO8eOoZ8jvjOyM"
      When I send GET /oauth/resource
      Then the response status is 401
      And the fault code is "oauth.v2.InvalidTypeInJWTHeader"

    # Apigee: reference/policies/oauthv2-policy#verificationerrors
    Scenario: A JWT without a mandatory claim raises MissingMandatoryClaimsInJWT
      Given the request header "Authorization" is "Bearer eyJhbGciOiJIUzI1NiIsInR5cCI6ImF0K0pXVCJ9.eyJpc3MiOiJodHRwczovL2FwaS5leGFtcGxlLmNvbS9vYXV0aCIsInN1YiI6ImFiYyIsImV4cCI6NDEwMjQ0NDgwMCwiaWF0IjoxNzAwMDAwMDAwLCJjbGllbnRfaWQiOiJhYmMiLCJzY29wZSI6IiJ9.LnsrtMpnYQ3k6U9YFj410hX9IW3RF3HaEZb3sSziDXk"
      When I send GET /oauth/resource
      Then the response status is 401
      And the fault code is "oauth.v2.MissingMandatoryClaimsInJWT"

    # Apigee: security/oauth/using-jwt-oauth#payload
    @assumed
    # Assumed: the exp claim makes the token "considered invalid" but the JWT verification errors name no expiry fault; access_token_expired (401) of VerifyAccessToken is assumed.
    Scenario: A JWT access token stops working after its expiry
      Given the clock advances 31 minutes
      When I send GET /oauth/resource
      Then the response status is 401
      And the fault name is "access_token_expired"

    # Apigee: security/oauth/using-jwt-oauth#usage-notes
    # Apigee: security/oauth/validating-and-invalidating-access-tokens#revokingaccessandrefreshtokens-tokenstokenelement
    @assumed
    # Assumed: "A runtime error will occur" for InvalidateToken on a JWT, but its fault and status are not named (401 here); that the JWT stays valid is documented.
    Scenario: A JWT access token cannot be revoked
      When I send POST /oauth/revoke?token=${jwt}
      Then the response status is 401
      When I send GET /oauth/resource
      Then the response status is 200

    # Apigee: security/oauth/using-jwt-oauth#refreshing-an-hmac-signed-access-token
    Scenario: RefreshJWTAccessToken returns a new JWT with a later expiry and the same claims
      Given the request header "Authorization" is "Basic ${basic}"
      And the clock advances 10 minutes
      When I send POST /oauth/refresh with body:
        """
        grant_type=refresh_token&refresh_token=${refresh}
        """
      Then the response status is 200
      And the response JSON at "token_type" is "Bearer"
      And the response JSON at "refresh_token" is a string
      Given the response JSON at "access_token" is kept as "renewed"
      Then the access token JWT "renewed" has the claim "client_id" equal to "${key}"
      And the access token JWT "renewed" has the claim "scope" equal to "READ"
      And the access token JWT "renewed" has the header "typ" equal to "at+JWT"
      Given the clock advances 25 minutes
      And the request header "Authorization" is "Bearer ${renewed}"
      When I send GET /oauth/resource
      Then the response status is 200

  Rule: RSA keys

    # Apigee: security/oauth/using-jwt-oauth#generating-a-jwt-format-token-signed-with-an-rsa-algorithm
    # Apigee: security/oauth/using-jwt-oauth#verifying-a-jwt-access-token-signed-with-an-rsa-algorithm
    Scenario: A token signed with the RSA private key is verified with the public key
      Given this policy XML:
        """
        <OAuthV2 name="OA-Token">
          <Operation>GenerateJWTAccessToken</Operation>
          <SupportedGrantTypes>
            <GrantType>client_credentials</GrantType>
          </SupportedGrantTypes>
          <GenerateResponse enabled="true"/>
          <Algorithm>RS256</Algorithm>
          <PrivateKey>
            <Value ref="private.rsa-privatekey-1"/>
          </PrivateKey>
          <ExpiresIn ref="kvm.oauth.expires_in">3600000</ExpiresIn>
        </OAuthV2>
        """
      And this policy XML:
        """
        <OAuthV2 name="OA-Verify">
          <Operation>VerifyJWTAccessToken</Operation>
          <Algorithm>RS256</Algorithm>
          <PublicKey>
            <Value ref="rsa-publickey-1"/>
          </PublicKey>
        </OAuthV2>
        """
      And the inline bundle is deployed to "test"
      When I send POST /oauth/token with body:
        """
        grant_type=client_credentials
        """
      Then the response status is 200
      Given the response JSON at "access_token" is kept as "jwt"
      Then the access token JWT "jwt" has the header "alg" equal to "RS256"
      Given the request header "Authorization" is "Bearer ${jwt}"
      When I send GET /oauth/resource
      Then the response status is 200
      And the response JSON at "client_id" is "${key}"

  Rule: Configuration that cannot work is refused at deployment

    # Apigee: reference/policies/oauthv2-policy#jwt-token-specific-deployment-errors
    Scenario Outline: <error> stops the deployment
      Given an OAuthV2 policy "OA-Token" holding "<config>"
      When I deploy the inline bundle to "test"
      Then the deployment is refused
      And the deployment error mentions "<error>"

      Examples:
        | error | config |
        | InvalidValueForAlgorithm | <Operation>GenerateJWTAccessToken</Operation><Algorithm>ES256</Algorithm><SecretKey><Value ref='private.k'/></SecretKey> |
        | InvalidValueForAlgorithm | <Operation>GenerateJWTAccessToken</Operation><SecretKey><Value ref='private.k'/></SecretKey> |
        | MissingKeyConfiguration | <Operation>GenerateJWTAccessToken</Operation><Algorithm>HS256</Algorithm> |
        | MissingKeyConfiguration | <Operation>GenerateJWTAccessToken</Operation><Algorithm>RS256</Algorithm> |
        | EmptyValueElementForKeyConfiguration | <Operation>GenerateJWTAccessToken</Operation><Algorithm>HS256</Algorithm><SecretKey/> |
        | InvalidKeyConfiguration | <Operation>GenerateJWTAccessToken</Operation><Algorithm>RS256</Algorithm><SecretKey><Value ref='private.k'/></SecretKey> |
        | InvalidKeyConfiguration | <Operation>GenerateJWTAccessToken</Operation><Algorithm>HS256</Algorithm><PrivateKey><Value ref='private.k'/></PrivateKey> |
        | EmptyRefAttributeForKeyconfiguration | <Operation>GenerateJWTAccessToken</Operation><Algorithm>HS256</Algorithm><SecretKey><Value ref=''/></SecretKey> |
        | InvalidVariableNameForKey | <Operation>GenerateJWTAccessToken</Operation><Algorithm>HS256</Algorithm><SecretKey><Value ref='mysecretkey'/></SecretKey> |
