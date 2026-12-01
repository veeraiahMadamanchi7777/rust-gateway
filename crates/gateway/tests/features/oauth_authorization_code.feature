Feature: OAuthV2 authorization code and implicit grants
  GenerateAuthorizationCode sends a code to the app's redirect URI;
  GenerateAccessToken exchanges it for tokens. The implicit grant sends
  the access token to the redirect URI directly.

  Background:
    Given this Apigee XML:
      """
      <APIProxy name="oauth" revision="1"/>
      """
    And this proxy endpoint XML:
      """
      <ProxyEndpoint name="default">
        <Flows>
          <Flow name="authorize">
            <Request><Step><Name>OA-Code</Name></Step></Request>
            <Response>
              <Step><Name>AM-CodeVars</Name><Condition>request.queryparam.show = "vars"</Condition></Step>
            </Response>
            <Condition>proxy.pathsuffix MatchesPath "/authorize"</Condition>
          </Flow>
          <Flow name="implicit">
            <Request><Step><Name>OA-Implicit</Name></Step></Request>
            <Response>
              <Step><Name>AM-ImplicitVars</Name><Condition>request.queryparam.show = "vars"</Condition></Step>
            </Response>
            <Condition>proxy.pathsuffix MatchesPath "/implicit"</Condition>
          </Flow>
          <Flow name="token">
            <Request><Step><Name>OA-Token</Name></Step></Request>
            <Condition>proxy.pathsuffix MatchesPath "/token"</Condition>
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
      <OAuthV2 name="OA-Code">
        <Operation>GenerateAuthorizationCode</Operation>
        <GenerateResponse enabled="true"/>
      </OAuthV2>
      """
    And this policy XML:
      """
      <OAuthV2 name="OA-Implicit">
        <DisplayName>GenerateAccessTokenImplicit</DisplayName>
        <Operation>GenerateAccessTokenImplicitGrant</Operation>
        <ExpiresIn>1800000</ExpiresIn>
        <GenerateResponse enabled="true"/>
      </OAuthV2>
      """
    And this policy XML:
      """
      <OAuthV2 name="OA-Token">
        <Operation>GenerateAccessToken</Operation>
        <ExpiresIn>1800000</ExpiresIn>
        <RefreshTokenExpiresIn>86400000</RefreshTokenExpiresIn>
        <SupportedGrantTypes>
          <GrantType>authorization_code</GrantType>
        </SupportedGrantTypes>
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
      <AssignMessage name="AM-CodeVars">
        <Set>
          <Payload contentType="application/json">{"code":"{oauthv2authcode.OA-Code.code}","redirect_uri":"{oauthv2authcode.OA-Code.redirect_uri}","scope":"{oauthv2authcode.OA-Code.scope}","client_id":"{oauthv2authcode.OA-Code.client_id}","status":"{response.status.code}"}</Payload>
          <StatusCode>200</StatusCode>
        </Set>
        <IgnoreUnresolvedVariables>true</IgnoreUnresolvedVariables>
        <AssignTo createNew="true" type="response"/>
      </AssignMessage>
      """
    And this policy XML:
      """
      <AssignMessage name="AM-ImplicitVars">
        <Set>
          <Payload contentType="application/json">{"access_token":"{oauthv2accesstoken.OA-Implicit.access_token}","expires_in":"{oauthv2accesstoken.OA-Implicit.expires_in}"}</Payload>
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
          <Payload contentType="application/json">{"client_id":"{client_id}","scope":"{scope}","grant_type":"{grant_type}","session":"{accesstoken.session}"}</Payload>
          <StatusCode>200</StatusCode>
        </Set>
        <IgnoreUnresolvedVariables>true</IgnoreUnresolvedVariables>
        <AssignTo createNew="true" type="response"/>
      </AssignMessage>
      """
    And an API product "read-product" for the proxy "oauth" with the scopes "READ WRITE"
    And a developer "ada@example.com"
    And an app "web-app" of developer "ada@example.com" with:
      | apiProducts | read-product                     |
      | callbackUrl | https://app.example.com/callback |
    And an app "no-callback" of developer "ada@example.com" with:
      | apiProducts | read-product |

  Rule: Getting an authorization code

    # Apigee: security/oauth/access-tokens#requestinganauthorizationcode-returns
    Scenario: The code is sent to the registered callback URL with a 302
      Given the inline bundle is deployed to "test"
      When I send POST /oauth/authorize?response_type=code&client_id=${web-app.key} without following redirects
      Then the response status is 302
      And the response redirects to "https://app.example.com/callback"
      And the redirect query parameter "code" is kept as "code"

    # Apigee: reference/policies/oauthv2-policy#redirecturielement-aboutredirectionuris
    Scenario: A redirect_uri that starts with the registered callback URL is used
      Given the inline bundle is deployed to "test"
      When I send GET /oauth/authorize?response_type=code&client_id=${web-app.key}&redirect_uri=https://app.example.com/callback/login without following redirects
      Then the response status is 302
      And the response redirects to "https://app.example.com/callback/login"

    # Apigee: reference/policies/oauth-http-status-code-reference#authorizationcode-invalidredirecturi
    Scenario: A redirect_uri that does not match the callback URL is refused
      Given the inline bundle is deployed to "test"
      When I send GET /oauth/authorize?response_type=code&client_id=${web-app.key}&redirect_uri=http://www.invalid_example.com without following redirects
      Then the response status is 400
      And the response JSON at "ErrorCode" is "invalid_request"
      And the response JSON at "Error" is "Invalid redirection uri http://www.invalid_example.com"

    # Apigee: reference/policies/oauth-http-status-code-reference#authorizationcode-noredirecturi
    # Apigee: reference/policies/oauthv2-policy#redirecturielement-aboutredirectionuris
    Scenario: Without a callback URL the request has to name the redirect URI, and any is taken
      Given the inline bundle is deployed to "test"
      When I send GET /oauth/authorize?response_type=code&client_id=${no-callback.key} without following redirects
      Then the response status is 400
      And the response JSON at "Error" is "Redirection URI is required"
      When I send GET /oauth/authorize?response_type=code&client_id=${no-callback.key}&redirect_uri=http://my-callback.com without following redirects
      Then the response status is 302
      And the response redirects to "http://my-callback.com"

    # Apigee: reference/policies/oauth-http-status-code-reference#authorizationcode-invalidkey
    Scenario: An unknown client id is refused with 401
      Given the inline bundle is deployed to "test"
      When I send GET /oauth/authorize?response_type=code&client_id=AVD7ztXReEYyjpLFkkPiZpLEjeF2aYAz without following redirects
      Then the response status is 401
      And the response JSON at "ErrorCode" is "invalid_request"
      And the response JSON at "Error" is "Invalid client id : AVD7ztXReEYyjpLFkkPiZpLEjeF2aYAz. ClientId is Invalid"

    # Apigee: reference/policies/oauth-http-status-code-reference#authorizationcode-missingkey
    Scenario: A request without a client id is refused
      Given the inline bundle is deployed to "test"
      When I send GET /oauth/authorize?response_type=code without following redirects
      Then the response status is 400
      And the response JSON at "ErrorCode" is "invalid_request"
      And the response JSON at "Error" is "The request is missing a required parameter : client_id"

    # Apigee: reference/policies/oauth-http-status-code-reference#authorizationcode-invalidresponsetype
    # Apigee: reference/policies/oauth-http-status-code-reference#authorizationcode-missingresponsetype
    Scenario: The response type has to be "code"
      Given the inline bundle is deployed to "test"
      When I send GET /oauth/authorize?response_type=token&client_id=${web-app.key} without following redirects
      Then the response status is 400
      And the response JSON at "Error" is "Response type must be code"
      When I send GET /oauth/authorize?client_id=${web-app.key} without following redirects
      Then the response status is 400
      And the response JSON at "Error" is "The request is missing a required parameter : response_type"

    # Apigee: reference/policies/oauthv2-policy#flowvariables-generateauthorizationcodeoperation
    # Apigee: reference/policies/oauthv2-policy#generateresponseelement
    Scenario: Without <GenerateResponse> the code is reported in flow variables only
      Given this policy XML:
        """
        <OAuthV2 name="OA-Code">
          <Operation>GenerateAuthorizationCode</Operation>
          <Scope>request.queryparam.scope</Scope>
        </OAuthV2>
        """
      And the inline bundle is deployed to "test"
      When I send GET /oauth/authorize?show=vars&response_type=code&client_id=${web-app.key}&scope=READ without following redirects
      Then the response status is 200
      And the response JSON at "code" is a string
      And the response JSON at "redirect_uri" is "https://app.example.com/callback"
      And the response JSON at "scope" is "READ"
      And the response JSON at "client_id" is "${web-app.key}"

    # Apigee: reference/policies/oauthv2-policy#stateelement
    # Apigee: security/oauth/access-tokens#requestinganauthorizationcode-optionalparameters
    @assumed
    # Assumed: the pages say the state "will be sent back with the response" but not where; the redirect's state query parameter (RFC 6749 4.1.2) is assumed.
    Scenario: The state named by <State> is sent back on the redirect
      Given this policy XML:
        """
        <OAuthV2 name="OA-Code">
          <Operation>GenerateAuthorizationCode</Operation>
          <State>request.queryparam.state</State>
          <GenerateResponse enabled="true"/>
        </OAuthV2>
        """
      And the inline bundle is deployed to "test"
      When I send GET /oauth/authorize?response_type=code&client_id=${web-app.key}&state=HjoiuKJH32 without following redirects
      Then the redirect has the query parameter "state" equal to "HjoiuKJH32"

    # Apigee: reference/policies/oauthv2-policy#specifyingrequestvariablelocations
    Scenario: The parameters of the code request may be read from headers
      Given this policy XML:
        """
        <OAuthV2 name="OA-Code">
          <Operation>GenerateAuthorizationCode</Operation>
          <ResponseType>request.header.response_type</ResponseType>
          <ClientId>request.header.client_id</ClientId>
          <RedirectUri>request.header.redirect_uri</RedirectUri>
          <GenerateResponse enabled="true"/>
        </OAuthV2>
        """
      And the inline bundle is deployed to "test"
      When I send GET /oauth/authorize without following redirects
      Then the response status is 400
      Given the request header "response_type" is "code"
      And the request header "client_id" is "${web-app.key}"
      And the request header "redirect_uri" is "https://app.example.com/callback/h"
      When I send GET /oauth/authorize without following redirects
      Then the response status is 302
      And the response redirects to "https://app.example.com/callback/h"

  Rule: Exchanging the code for tokens

    Background:
      Given the inline bundle is deployed to "test"
      When I send GET /oauth/authorize?response_type=code&client_id=${web-app.key} without following redirects
      Then the redirect query parameter "code" is kept as "code"
      Given the request header "Authorization" is "Basic ${web-app.basic}"

    # Apigee: security/oauth/access-tokens#requestinganaccesstokenauthorizationcodegranttype-returns
    Scenario: The code is exchanged for an access token and a refresh token
      When I send POST /oauth/token with body:
        """
        grant_type=authorization_code&code=${code}
        """
      Then the response status is 200
      And the response JSON at "token_type" is "BearerToken"
      And the response JSON at "expires_in" is "1799"
      And the response JSON at "refresh_token" is a string
      And the response JSON at "refresh_token_expires_in" is "86399"
      And the response JSON at "refresh_token_status" is "approved"
      And the response JSON at "scope" is "READ WRITE"
      Given the response JSON at "access_token" is kept as "token"
      And the request header "Authorization" is "Bearer ${token}"
      When I send GET /oauth/resource
      Then the response status is 200
      And the response JSON at "grant_type" is "authorization_code"

    @assumed
    # Assumed: no page says a code is single-use (RFC 6749 4.1.2 does); a second use gets the documented invalid-code error.
    Scenario: A code cannot be used twice
      Given the request body is:
        """
        grant_type=authorization_code&code=${code}
        """
      When I send POST /oauth/token
      Then the response status is 200
      When I send POST /oauth/token
      Then the response status is 400
      And the response JSON at "Error" is "Invalid Authorization Code"

    # Apigee: reference/policies/oauth-http-status-code-reference#generateaccesstoken-invalidauthcode
    Scenario: A code that was never issued is refused
      When I send POST /oauth/token with body:
        """
        grant_type=authorization_code&code=I9dMGHAN
        """
      Then the response status is 400
      And the response JSON at "ErrorCode" is "invalid_request"
      And the response JSON at "Error" is "Invalid Authorization Code"

    # Apigee: reference/policies/oauth-http-status-code-reference#generateaccesstoken-noauthcode
    Scenario: The token request needs the code
      When I send POST /oauth/token with body:
        """
        grant_type=authorization_code
        """
      Then the response status is 400
      And the response JSON at "Error" is "Required param : code"

    # Apigee: reference/policies/oauth-http-status-code-reference#generateaccesstoken-invalidredirecturi
    Scenario: A redirect_uri other than the one the code went to is refused
      When I send POST /oauth/token with body:
        """
        grant_type=authorization_code&code=${code}&redirect_uri=oob
        """
      Then the response status is 400
      And the response JSON at "Error" is "Invalid redirect_uri : oob"

    # Apigee: reference/policies/oauthv2-policy#expiresinelement
    @assumed
    # Assumed: the default code lifetime is "configured at the system level" and not published (ten minutes here); the error for an expired code is not named.
    Scenario: A code stops working when it has expired
      Given the clock advances 11 minutes
      When I send POST /oauth/token with body:
        """
        grant_type=authorization_code&code=${code}
        """
      Then the response status is 400
      And the response JSON at "Error" is "Invalid Authorization Code"

    @assumed
    # Assumed: no page says a code is bound to the app it was issued to (RFC 6749 4.1.3); another app gets the documented invalid-code error.
    Scenario: Another app cannot use the code
      Given the request header "Authorization" is "Basic ${no-callback.basic}"
      When I send POST /oauth/token with body:
        """
        grant_type=authorization_code&code=${code}
        """
      Then the response status is 400
      And the response JSON at "Error" is "Invalid Authorization Code"

  Rule: What the code carries over to the token

    # Apigee: security/oauth/access-tokens#requestinganaccesstokenauthorizationcodegranttype-requiredparameters
    # Apigee: reference/policies/oauth-http-status-code-reference#generateaccesstoken-noredirecturi
    Scenario: The token request repeats a redirect_uri that the code request carried
      Given the inline bundle is deployed to "test"
      When I send GET /oauth/authorize?response_type=code&client_id=${web-app.key}&redirect_uri=https://app.example.com/callback/login without following redirects
      Then the redirect query parameter "code" is kept as "code"
      Given the request header "Authorization" is "Basic ${web-app.basic}"
      When I send POST /oauth/token with body:
        """
        grant_type=authorization_code&code=${code}
        """
      Then the response status is 400
      And the response JSON at "Error" is "Required param : redirect_uri"
      When I send GET /oauth/authorize?response_type=code&client_id=${web-app.key}&redirect_uri=https://app.example.com/callback/login without following redirects
      Then the redirect query parameter "code" is kept as "code"
      When I send POST /oauth/token with body:
        """
        grant_type=authorization_code&code=${code}&redirect_uri=https://app.example.com/callback/login
        """
      Then the response status is 200

    # Apigee: reference/policies/oauthv2-policy#attributesattribute
    # Apigee: reference/policies/oauthv2-policy#scopeelement
    Scenario: Custom attributes and the scope of a code are inherited by the token
      Given this policy XML:
        """
        <OAuthV2 name="OA-Code">
          <Operation>GenerateAuthorizationCode</Operation>
          <Scope>request.queryparam.scope</Scope>
          <Attributes>
            <Attribute name="session" ref="request.queryparam.session"/>
          </Attributes>
          <GenerateResponse enabled="true"/>
        </OAuthV2>
        """
      And the inline bundle is deployed to "test"
      When I send GET /oauth/authorize?response_type=code&client_id=${web-app.key}&scope=WRITE&session=s-77 without following redirects
      Then the redirect query parameter "code" is kept as "code"
      Given the request header "Authorization" is "Basic ${web-app.basic}"
      When I send POST /oauth/token with body:
        """
        grant_type=authorization_code&code=${code}
        """
      Then the response JSON at "scope" is "WRITE"
      And the response JSON at "session" is "s-77"
      Given the response JSON at "access_token" is kept as "token"
      And the request header "Authorization" is "Bearer ${token}"
      When I send GET /oauth/resource
      Then the response JSON at "session" is "s-77"

    # Apigee: reference/policies/oauthv2-policy#codeelement
    # Apigee: reference/policies/oauthv2-policy#oauthv2policy-runtimeerrors
    Scenario: <Code> names another place for the code, and fails when it is not there
      Given this policy XML:
        """
        <OAuthV2 name="OA-Token">
          <Operation>GenerateAccessToken</Operation>
          <SupportedGrantTypes>
            <GrantType>authorization_code</GrantType>
          </SupportedGrantTypes>
          <Code>request.queryparam.auth_code</Code>
        </OAuthV2>
        """
      And the inline bundle is deployed to "test"
      And the request header "Authorization" is "Basic ${web-app.basic}"
      When I send POST /oauth/token with body:
        """
        grant_type=authorization_code
        """
      Then the response status is 500
      And the fault code is "steps.oauth.v2.FailedToResolveAuthorizationCode"

    # Apigee: reference/policies/oauthv2-policy#supportedgranttypesgranttypeelement
    Scenario: Without <SupportedGrantTypes> only the authorization code and implicit grants are allowed
      Given this policy XML:
        """
        <OAuthV2 name="OA-Token">
          <Operation>GenerateAccessToken</Operation>
          <GenerateResponse enabled="true"/>
        </OAuthV2>
        """
      And the inline bundle is deployed to "test"
      When I send GET /oauth/authorize?response_type=code&client_id=${web-app.key} without following redirects
      Then the redirect query parameter "code" is kept as "code"
      Given the request header "Authorization" is "Basic ${web-app.basic}"
      When I send POST /oauth/token with body:
        """
        grant_type=client_credentials
        """
      Then the response status is 400
      And the response JSON at "Error" is "Unsupported grant type : client_credentials"
      When I send POST /oauth/token with body:
        """
        grant_type=authorization_code&code=${code}
        """
      Then the response status is 200

  Rule: The implicit grant

    # Apigee: security/oauth/access-tokens#requestinganaccesstokenimplicitgranttype-returns
    Scenario: The access token is sent to the redirect URI in the fragment, with no refresh token
      Given the inline bundle is deployed to "test"
      When I send POST /oauth/implicit?response_type=token&client_id=${web-app.key}&redirect_uri=https://app.example.com/callback without following redirects
      Then the response status is 302
      And the response redirects to "https://app.example.com/callback"
      And the redirect has the fragment parameter "expires_in" equal to "1799"
      And the redirect has no fragment parameter "refresh_token"
      And the redirect fragment parameter "access_token" is kept as "token"
      Given the request header "Authorization" is "Bearer ${token}"
      When I send GET /oauth/resource
      Then the response status is 200
      And the response JSON at "client_id" is "${web-app.key}"

    # Apigee: reference/policies/oauth-http-status-code-reference#implicit-invalidresponsetype
    # Apigee: reference/policies/oauth-http-status-code-reference#implicit-noresponsetype
    Scenario: The response type has to be "token"
      Given the inline bundle is deployed to "test"
      When I send POST /oauth/implicit?response_type=code&client_id=${web-app.key} without following redirects
      Then the response status is 400
      And the response JSON at "Error" is "Response type must be token"
      When I send POST /oauth/implicit?client_id=${web-app.key} without following redirects
      Then the response status is 400
      And the response JSON at "Error" is "The request is missing a required parameter : response_type"

    # Apigee: reference/policies/oauth-http-status-code-reference#implicit-invalidclientid
    # Apigee: reference/policies/oauth-http-status-code-reference#implicit-noclientid
    Scenario: The implicit grant needs a known client id
      Given the inline bundle is deployed to "test"
      When I send POST /oauth/implicit?response_type=token&client_id=AVD7ztXReEYyjpLFkkPiZpLEjeF2aYAz without following redirects
      Then the response status is 401
      And the response JSON at "ErrorCode" is "invalid_request"
      And the response JSON at "Error" is "Invalid client id : AVD7ztXReEYyjpLFkkPiZpLEjeF2aYAz. ClientId is Invalid"
      When I send POST /oauth/implicit?response_type=token without following redirects
      Then the response status is 400
      And the response JSON at "Error" is "The request is missing a required parameter : client_id"

    # Apigee: reference/policies/oauth-http-status-code-reference#implicit-invalidredirecturi
    # Apigee: reference/policies/oauth-http-status-code-reference#implicit-noredirecturi
    Scenario: The implicit grant applies the redirect URI rules
      Given the inline bundle is deployed to "test"
      When I send POST /oauth/implicit?response_type=token&client_id=${web-app.key}&redirect_uri=http://www.invalid_example.com without following redirects
      Then the response status is 400
      And the response JSON at "Error" is "Invalid redirection uri http://www.invalid_example.com"
      When I send POST /oauth/implicit?response_type=token&client_id=${no-callback.key} without following redirects
      Then the response status is 400
      And the response JSON at "Error" is "Redirection URI is required"

    # Apigee: reference/policies/oauthv2-policy#flowvariables-generateaccesstokenimplicitgrant
    Scenario: Without <GenerateResponse> the implicit token is reported in flow variables only
      Given this policy XML:
        """
        <OAuthV2 name="OA-Implicit">
          <Operation>GenerateAccessTokenImplicitGrant</Operation>
          <ExpiresIn>1800000</ExpiresIn>
        </OAuthV2>
        """
      And the inline bundle is deployed to "test"
      When I send POST /oauth/implicit?show=vars&response_type=token&client_id=${web-app.key} without following redirects
      Then the response status is 200
      And the response JSON at "access_token" is a string
      And the response JSON at "expires_in" is "1799"
