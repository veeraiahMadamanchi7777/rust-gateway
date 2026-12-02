Feature: OAuthV2 VerifyAccessToken, InvalidateToken and ValidateToken
  A proxy protects a resource with VerifyAccessToken. Tokens can be
  revoked one at a time and approved again.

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
          <Flow name="revoke">
            <Request><Step><Name>OA-Invalidate</Name></Step></Request>
            <Response><Step><Name>AM-Done</Name></Step></Response>
            <Condition>proxy.pathsuffix MatchesPath "/revoke"</Condition>
          </Flow>
          <Flow name="approve">
            <Request><Step><Name>OA-Validate</Name></Step></Request>
            <Response><Step><Name>AM-Done</Name></Step></Response>
            <Condition>proxy.pathsuffix MatchesPath "/approve"</Condition>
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
        <RefreshTokenExpiresIn>28800000</RefreshTokenExpiresIn>
        <SupportedGrantTypes>
          <GrantType>password</GrantType>
        </SupportedGrantTypes>
        <Scope>request.formparam.scope</Scope>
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
      <OAuthV2 name="OA-Invalidate">
        <Operation>InvalidateToken</Operation>
        <Tokens>
          <Token type="accesstoken" cascade="true">request.queryparam.token</Token>
        </Tokens>
      </OAuthV2>
      """
    And this policy XML:
      """
      <OAuthV2 name="OA-Validate">
        <Operation>ValidateToken</Operation>
        <Tokens>
          <Token type="accesstoken" cascade="true">request.queryparam.token</Token>
        </Tokens>
      </OAuthV2>
      """
    And this policy XML:
      """
      <AssignMessage name="AM-Done">
        <Set>
          <Payload contentType="application/json">{"done":true}</Payload>
          <StatusCode>200</StatusCode>
        </Set>
        <AssignTo createNew="true" type="response"/>
      </AssignMessage>
      """
    And this policy XML:
      """
      <AssignMessage name="AM-Resource">
        <Set>
          <Payload contentType="application/json">{"organization_name":"{organization_name}","developer_id":"{developer.id}","app_name":"{developer.app.name}","client_id":"{client_id}","grant_type":"{grant_type}","token_type":"{token_type}","access_token":"{access_token}","issued_at":"{issued_at}","expires_in":"{expires_in}","status":"{status}","scope":"{scope}","product":"{apiproduct.name}","app":"{app.name}","email":"{developer.email}"}</Payload>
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

  Rule: Verifying an access token

    Background:
      Given the inline bundle is deployed to "test" and kept
      And the request header "Authorization" is "Basic ${basic}"
      When I send POST /oauth/token with body:
        """
        grant_type=password&username=ada&password=secret
        """
      Then the response JSON at "access_token" is kept as "token"
      And the response JSON at "refresh_token" is kept as "refresh"
      And the response JSON at "issued_at" is kept as "issued"

    # Apigee: reference/policies/oauthv2-policy#verifyaccesstoken
    # Apigee: reference/policies/oauthv2-policy#flowvariables-verifyaccesstokenoperation
    Scenario: A bearer token in the Authorization header is accepted and sets the token variables
      Given the request header "Authorization" is "Bearer ${token}"
      When I send GET /oauth/resource
      Then the response status is 200
      And the response JSON at "organization_name" is "acme"
      And the response JSON at "developer_id" is a string
      And the response JSON at "app_name" is "mobile-app"
      And the response JSON at "client_id" is "${key}"
      And the response JSON at "grant_type" is "password"
      And the response JSON at "token_type" is "BearerToken"
      And the response JSON at "access_token" is "${token}"
      And the response JSON at "issued_at" is "${issued}"
      And the response JSON at "expires_in" is "1800"
      And the response JSON at "status" is "approved"
      And the response JSON at "scope" is "READ WRITE"
      And the response JSON at "product" is "read-product"
      And the response JSON at "app" is "mobile-app"
      And the response JSON at "email" is "ada@example.com"

    # Apigee: reference/policies/oauthv2-policy#oauthv2policy-runtimeerrors
    Scenario: A request without a bearer token is refused with InvalidAccessToken
      Given the request header "Authorization" is "${token}"
      When I send GET /oauth/resource
      Then the response status is 401
      And the fault name is "InvalidAccessToken"

    # Apigee: reference/policies/oauthv2-policy#example-error-response
    Scenario: A token that was never issued is refused
      Given the request header "Authorization" is "Bearer ylSkZIjbdWybfsUQe9BqP0LH5Z"
      When I send GET /oauth/resource
      Then the response status is 401
      And the fault code is "keymanagement.service.invalid_access_token"
      And the fault string is "Invalid Access Token"

    # Apigee: reference/policies/oauthv2-policy#accesstokenelement
    Scenario Outline: The AccessToken element names where the token is, without a prefix
      Given an OAuthV2 policy "OA-Verify" holding "<config>"
      And the inline bundle is deployed to "test"
      And the request header "Authorization" is "none"
      And the request header "access_token" is "${token}"
      When I send GET /oauth/resource?token=${token}
      Then the response status is 200

      Examples:
        | config                                                                                                  |
        | <Operation>VerifyAccessToken</Operation><AccessToken>request.header.access_token</AccessToken>          |
        | <Operation>VerifyAccessToken</Operation><AccessToken>request.queryparam.token</AccessToken>             |

    # Apigee: reference/policies/oauthv2-policy#accesstokenprefixelement
    Scenario: <AccessTokenPrefix> names the prefix to strip from the <AccessToken> variable
      Given this policy XML:
        """
        <OAuthV2 name="OA-Verify">
          <Operation>VerifyAccessToken</Operation>
          <AccessToken>request.header.token</AccessToken>
          <AccessTokenPrefix>KEY</AccessTokenPrefix>
        </OAuthV2>
        """
      And the inline bundle is deployed to "test"
      And the request header "Authorization" is "none"
      And the request header "token" is "KEY ${token}"
      When I send GET /oauth/resource
      Then the response status is 200
      Given the request header "token" is "${token}"
      When I send GET /oauth/resource
      Then the response status is 401

    # Apigee: reference/policies/oauthv2-policy#oauthv2policy-runtimeerrors
    Scenario: An <AccessToken> variable that does not resolve raises FailedToResolveAccessToken
      Given this policy XML:
        """
        <OAuthV2 name="OA-Verify">
          <Operation>VerifyAccessToken</Operation>
          <AccessToken>request.header.access_token</AccessToken>
        </OAuthV2>
        """
      And the inline bundle is deployed to "test"
      When I send GET /oauth/resource
      Then the response status is 500
      And the fault code is "steps.oauth.v2.FailedToResolveAccessToken"

    # Apigee: reference/policies/oauthv2-policy#verifyingaccesstokens
    # Apigee: security/oauth/working-scopes#howarescopesenforced
    Scenario: <Scope> is satisfied by any one of the listed scopes
      Given this policy XML:
        """
        <OAuthV2 name="OA-Verify">
          <Operation>VerifyAccessToken</Operation>
          <Scope>ADMIN WRITE</Scope>
        </OAuthV2>
        """
      And the inline bundle is deployed to "test"
      And the request header "Authorization" is "Bearer ${token}"
      When I send GET /oauth/resource
      Then the response status is 200

    # Apigee: reference/policies/oauthv2-policy#oauthv2policy-runtimeerrors
    # Apigee: reference/policies/oauth-http-status-code-reference#verifyaccesstoken-invalidscope
    Scenario: A token without any of the scopes in <Scope> is refused with 403
      Given this policy XML:
        """
        <OAuthV2 name="OA-Verify">
          <Operation>VerifyAccessToken</Operation>
          <Scope>WRITE</Scope>
        </OAuthV2>
        """
      And the inline bundle is deployed to "test"
      And the request header "Authorization" is "Basic ${basic}"
      When I send POST /oauth/token with body:
        """
        grant_type=password&username=ada&password=secret&scope=READ
        """
      Then the response JSON at "scope" is "READ"
      Given the response JSON at "access_token" is kept as "read-only"
      And the request header "Authorization" is "Bearer ${read-only}"
      When I send GET /oauth/resource
      Then the response status is 403
      And the fault code is "steps.oauth.v2.InsufficientScope"

    # Apigee: reference/policies/oauthv2-policy#oauthv2policy-runtimeerrors
    Scenario: A token of an app whose product does not cover the proxy is refused
      Given an API product "elsewhere-product" for the proxy "another-proxy"
      And an app "stranger" of developer "ada@example.com" with the API product "elsewhere-product"
      And the request header "Authorization" is "Basic ${stranger.basic}"
      When I send POST /oauth/token with body:
        """
        grant_type=password&username=ada&password=secret
        """
      Then the response status is 200
      Given the response JSON at "access_token" is kept as "strange"
      And the request header "Authorization" is "Bearer ${strange}"
      When I send GET /oauth/resource
      Then the response status is 401
      And the fault name is "InvalidAPICallAsNoApiProductMatchFound"

    # Apigee: security/oauth/working-scopes#summary
    Scenario: A token is accepted while one of its scopes is still recognized by the app
      When I call the management API PUT /apiproducts/read-product with body:
        """
        {"name":"read-product","displayName":"read-product","approvalType":"auto","environments":["test"],"proxies":["oauth"],"apiResources":["/","/**"],"scopes":["READ","OTHER"]}
        """
      Then the management API status is 200
      Given the request header "Authorization" is "Bearer ${token}"
      When I send GET /oauth/resource
      Then the response status is 200
      And the response JSON at "scope" is "READ WRITE"

    # Apigee: security/oauth/working-scopes#summary
    @assumed
    # Assumed: the page says the call fails but names no fault; InvalidAPICallAsNoApiProductMatchFound (401), checked after <Scope> and the product match, is assumed.
    Scenario: A token none of whose scopes the app still recognizes is refused
      When I call the management API PUT /apiproducts/read-product with body:
        """
        {"name":"read-product","displayName":"read-product","approvalType":"auto","environments":["test"],"proxies":["oauth"],"apiResources":["/","/**"],"scopes":["OTHER"]}
        """
      Then the management API status is 200
      Given the request header "Authorization" is "Bearer ${token}"
      When I send GET /oauth/resource
      Then the response status is 401
      And the fault name is "InvalidAPICallAsNoApiProductMatchFound"

    # Apigee: security/oauth/working-scopes#howarescopesassignedtoaccesstokens
    @assumed
    # Assumed: "calls made with that token will fail" but no fault is named; InvalidAPICallAsNoApiProductMatchFound (401), checked after <Scope> and the product match, is assumed.
    Scenario: A token with scopes is refused when none of the app's products specify scopes
      When I call the management API PUT /apiproducts/read-product with body:
        """
        {"name":"read-product","displayName":"read-product","approvalType":"auto","environments":["test"],"proxies":["oauth"],"apiResources":["/","/**"],"scopes":[]}
        """
      Then the management API status is 200
      Given the request header "Authorization" is "Bearer ${token}"
      When I send GET /oauth/resource
      Then the response status is 401
      And the fault name is "InvalidAPICallAsNoApiProductMatchFound"

    # Apigee: security/oauth/working-scopes#summary
    Scenario: A token without scopes is accepted when VerifyAccessToken has no <Scope>
      Given an API product "plain-product" for the proxy "oauth"
      And an app "plain-app" of developer "ada@example.com" with:
        | apiProducts | plain-product |
      And the request header "Authorization" is "Basic ${plain-app.basic}"
      When I send POST /oauth/token with body:
        """
        grant_type=password&username=ada&password=secret
        """
      Then the response JSON at "scope" is ""
      Given the response JSON at "access_token" is kept as "bare"
      And the request header "Authorization" is "Bearer ${bare}"
      When I send GET /oauth/resource
      Then the response status is 200
      And the response JSON at "product" is "plain-product"

    # Apigee: security/oauth/working-scopes#howarescopesassignedtoaccesstokens
    # Apigee: security/oauth/working-scopes#summary
    Scenario: Scopes set on the app count as recognized at verification
      Given an API product "plain-product" for the proxy "oauth"
      And an app "scoped-app" of developer "ada@example.com" with:
        | apiProducts | plain-product |
        | scopes      | P Q           |
      And the request header "Authorization" is "Basic ${scoped-app.basic}"
      When I send POST /oauth/token with body:
        """
        grant_type=password&username=ada&password=secret&scope=P
        """
      Then the response JSON at "scope" is "P"
      Given the response JSON at "access_token" is kept as "app-scoped"
      And the request header "Authorization" is "Bearer ${app-scoped}"
      When I send GET /oauth/resource
      Then the response status is 200
      And the response JSON at "scope" is "P"

    # Apigee: security/oauth/validating-and-invalidating-access-tokens#understandingtokenrevocation
    Scenario: Revoking the app's key makes its tokens useless
      Given the key of app "mobile-app" of developer "ada@example.com" is revoked
      And the request header "Authorization" is "Bearer ${token}"
      When I send GET /oauth/resource
      Then the response status is 401

    # Apigee: security/oauth/validating-and-invalidating-access-tokens#understandingtokenrevocation
    # Apigee: reference/policies/oauthv2-policy#cache_expiry
    Scenario: A key revoked after its token was verified stops the token on the next call
      Given the request header "Authorization" is "Bearer ${token}"
      When I send GET /oauth/resource
      Then the response status is 200
      Given the key of app "mobile-app" of developer "ada@example.com" is revoked
      When I send GET /oauth/resource
      Then the response status is 401

    # Apigee: reference/policies/oauthv2-policy#cache_expiry
    Scenario: CacheExpiryInSeconds is read by VerifyAccessToken, as a value and from a variable
      Given this policy XML:
        """
        <OAuthV2 name="OA-Verify">
          <Operation>VerifyAccessToken</Operation>
          <CacheExpiryInSeconds ref="request.header.ttl">60</CacheExpiryInSeconds>
        </OAuthV2>
        """
      When I run migrate-check on the inline bundle
      Then the migration report lists "OA-Verify" as "supported"
      Given the inline bundle is deployed to "test"
      And the request header "Authorization" is "Bearer ${token}"
      When I send GET /oauth/resource with headers:
        | ttl | 5 |
      Then the response status is 200

    # Apigee: reference/policies/oauthv2-policy#cache_expiry
    @assumed
    # Assumed: the page allows only positive integers (1 to 180) but lists no deployment error for others; 0 is refused at deployment.
    Scenario: A CacheExpiryInSeconds of 0 refuses the deployment
      Given an OAuthV2 policy "OA-Verify" holding "<Operation>VerifyAccessToken</Operation><CacheExpiryInSeconds>0</CacheExpiryInSeconds>"
      When I deploy the inline bundle to "test"
      Then the deployment is refused
      And the deployment error mentions "CacheExpiryInSeconds"

    # Apigee: reference/policies/oauthv2-policy#cache_expiry
    @assumed
    # Assumed: the page gives 1 to 180 as the supported range but no error for a larger value; it deploys and is used as 180.
    Scenario: A CacheExpiryInSeconds over 180 deploys and is used as 180
      Given an OAuthV2 policy "OA-Verify" holding "<Operation>VerifyAccessToken</Operation><CacheExpiryInSeconds>300</CacheExpiryInSeconds>"
      And the inline bundle is deployed to "test"
      And the request header "Authorization" is "Bearer ${token}"
      When I send GET /oauth/resource
      Then the response status is 200

  Rule: Revoking and approving single tokens

    Background:
      Given the inline bundle is deployed to "test" and kept
      And the request header "Authorization" is "Basic ${basic}"
      When I send POST /oauth/token with body:
        """
        grant_type=password&username=ada&password=secret
        """
      Then the response JSON at "access_token" is kept as "token"
      And the response JSON at "refresh_token" is kept as "refresh"

    # Apigee: security/oauth/validating-and-invalidating-access-tokens#revokingaccessandrefreshtokens
    # Apigee: reference/policies/oauthv2-policy#oauthv2policy-runtimeerrors
    Scenario: A revoked access token is refused with access_token_not_approved
      When I send POST /oauth/revoke?token=${token}
      Then the response status is 200
      Given the request header "Authorization" is "Bearer ${token}"
      When I send GET /oauth/resource
      Then the response status is 401
      And the fault name is "access_token_not_approved"

    # Apigee: security/oauth/validating-and-invalidating-access-tokens#revokingaccessandrefreshtokens
    Scenario: Revoking an access token with cascade also revokes its refresh token
      When I send POST /oauth/revoke?token=${token}
      And I send POST /oauth/refresh with body:
        """
        grant_type=refresh_token&refresh_token=${refresh}
        """
      Then the response status is 400
      And the response JSON at "Error" is "Invalid Refresh Token"

    # Apigee: security/oauth/validating-and-invalidating-access-tokens#approvingaccessandrefreshtokens
    Scenario: ValidateToken approves a revoked token again, with its refresh token
      When I send POST /oauth/revoke?token=${token}
      And I send POST /oauth/approve?token=${token}
      Then the response status is 200
      When I send POST /oauth/refresh with body:
        """
        grant_type=refresh_token&refresh_token=${refresh}
        """
      Then the response status is 200
      Given the response JSON at "access_token" is kept as "renewed"
      And the request header "Authorization" is "Bearer ${renewed}"
      When I send GET /oauth/resource
      Then the response status is 200

    # Apigee: security/oauth/validating-and-invalidating-access-tokens#approvingaccessandrefreshtokens
    Scenario: An approved-again access token works
      When I send POST /oauth/revoke?token=${token}
      And I send POST /oauth/approve?token=${token}
      Given the request header "Authorization" is "Bearer ${token}"
      When I send GET /oauth/resource
      Then the response status is 200

    # Apigee: security/oauth/validating-and-invalidating-access-tokens#revokingaccessandrefreshtokens-attributes
    Scenario: Revoking an access token without cascade still leaves its refresh token unusable
      Given this policy XML:
        """
        <OAuthV2 name="OA-Invalidate">
          <Operation>InvalidateToken</Operation>
          <Tokens>
            <Token type="accesstoken" cascade="false">request.queryparam.token</Token>
          </Tokens>
        </OAuthV2>
        """
      And the inline bundle is deployed to "test"
      When I send POST /oauth/revoke?token=${token}
      And I send POST /oauth/refresh with body:
        """
        grant_type=refresh_token&refresh_token=${refresh}
        """
      Then the response status is 400

    # Apigee: security/oauth/validating-and-invalidating-access-tokens#revokingaccessandrefreshtokens-attributes
    Scenario: A refresh token revoked without cascade leaves its access token valid
      Given this policy XML:
        """
        <OAuthV2 name="OA-Invalidate">
          <Operation>InvalidateToken</Operation>
          <Tokens>
            <Token type="refreshtoken" cascade="false">request.queryparam.token</Token>
          </Tokens>
        </OAuthV2>
        """
      And the inline bundle is deployed to "test"
      When I send POST /oauth/revoke?token=${refresh}
      Then the response status is 200
      When I send POST /oauth/refresh with body:
        """
        grant_type=refresh_token&refresh_token=${refresh}
        """
      Then the response status is 400
      Given the request header "Authorization" is "Bearer ${token}"
      When I send GET /oauth/resource
      Then the response status is 200

    # Apigee: security/oauth/validating-and-invalidating-access-tokens#revokingaccessandrefreshtokens-attributes
    Scenario: With type refreshtoken a value that is an access token revokes that access token
      Given this policy XML:
        """
        <OAuthV2 name="OA-Invalidate">
          <Operation>InvalidateToken</Operation>
          <Tokens>
            <Token type="refreshtoken">request.queryparam.token</Token>
          </Tokens>
        </OAuthV2>
        """
      And the inline bundle is deployed to "test"
      When I send POST /oauth/revoke?token=${token}
      Then the response status is 200
      Given the request header "Authorization" is "Bearer ${token}"
      When I send GET /oauth/resource
      Then the response status is 401

    # Apigee: security/oauth/validating-and-invalidating-access-tokens#revokingaccessandrefreshtokens-attributes
    Scenario: With type refreshtoken and the default cascade both tokens are revoked
      Given this policy XML:
        """
        <OAuthV2 name="OA-Invalidate">
          <Operation>InvalidateToken</Operation>
          <Tokens>
            <Token type="refreshtoken">request.queryparam.token</Token>
          </Tokens>
        </OAuthV2>
        """
      And the inline bundle is deployed to "test"
      When I send POST /oauth/revoke?token=${refresh}
      Given the request header "Authorization" is "Bearer ${token}"
      When I send GET /oauth/resource
      Then the response status is 401
      And the fault name is "access_token_not_approved"

    # Apigee: security/oauth/validating-and-invalidating-access-tokens#revokingaccessandrefreshtokens-attributes
    Scenario: Revoking an already revoked token is not an error
      When I send POST /oauth/revoke?token=${token}
      And I send POST /oauth/revoke?token=${token}
      Then the response status is 200

    # Apigee: reference/policies/oauthv2-policy#oauthv2policy-runtimeerrors
    Scenario: A <Token> variable that does not resolve raises FailedToResolveToken
      When I send POST /oauth/revoke
      Then the response status is 500
      And the fault code is "steps.oauth.v2.FailedToResolveToken"

    # Apigee: reference/policies/oauthv2-policy#oauthv2policy-runtimeerrors
    Scenario: A <Token> type that is neither accesstoken nor refreshtoken raises InvalidTokenType
      Given this policy XML:
        """
        <OAuthV2 name="OA-Invalidate">
          <Operation>InvalidateToken</Operation>
          <Tokens>
            <Token type="authcode">request.queryparam.token</Token>
          </Tokens>
        </OAuthV2>
        """
      And the inline bundle is deployed to "test"
      When I send POST /oauth/revoke?token=${token}
      Then the response status is 500
      And the fault code is "steps.oauth.v2.InvalidTokenType"

    # Apigee: reference/policies/oauthv2-policy#oauthv2policy-runtimeerrors
    Scenario: Revoking an expired access token raises access_token_expired
      Given the clock advances 31 minutes
      When I send POST /oauth/revoke?token=${token}
      Then the response status is 401
      And the fault name is "access_token_expired"
