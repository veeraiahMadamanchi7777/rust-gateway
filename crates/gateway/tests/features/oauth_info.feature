Feature: GetOAuthV2Info, SetOAuthV2Info and DeleteOAuthV2Info
  Policies that read the profile of a token, code or client into flow
  variables, change a token's custom attributes, and delete a token or code.

  Background:
    Given this Apigee XML:
      """
      <APIProxy name="oauth" revision="1"/>
      """
    And this proxy endpoint XML:
      """
      <ProxyEndpoint name="default">
        <FaultRules>
          <FaultRule name="show-fault-variables">
            <Step><Name>AM-FaultVars</Name></Step>
            <Condition>request.queryparam.show = "fault"</Condition>
          </FaultRule>
        </FaultRules>
        <Flows>
          <Flow name="token">
            <Request><Step><Name>OA-Token</Name></Step></Request>
            <Condition>proxy.pathsuffix MatchesPath "/token"</Condition>
          </Flow>
          <Flow name="authorize">
            <Request><Step><Name>OA-Code</Name></Step></Request>
            <Condition>proxy.pathsuffix MatchesPath "/authorize"</Condition>
          </Flow>
          <Flow name="revoke">
            <Request><Step><Name>OA-Invalidate</Name></Step></Request>
            <Response><Step><Name>AM-Done</Name></Step></Response>
            <Condition>proxy.pathsuffix MatchesPath "/revoke"</Condition>
          </Flow>
          <Flow name="info">
            <Request><Step><Name>Info</Name></Step></Request>
            <Response><Step><Name>AM-Info</Name></Step></Response>
            <Condition>proxy.pathsuffix MatchesPath "/info"</Condition>
          </Flow>
          <Flow name="set">
            <Request><Step><Name>SetInfo</Name></Step></Request>
            <Response><Step><Name>AM-Set</Name></Step></Response>
            <Condition>proxy.pathsuffix MatchesPath "/set"</Condition>
          </Flow>
          <Flow name="delete">
            <Request><Step><Name>DeleteInfo</Name></Step></Request>
            <Response><Step><Name>AM-Done</Name></Step></Response>
            <Condition>proxy.pathsuffix MatchesPath "/delete"</Condition>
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
          <GrantType>authorization_code</GrantType>
        </SupportedGrantTypes>
        <ExternalAccessToken>request.header.fixed-token</ExternalAccessToken>
        <StoreToken>true</StoreToken>
        <Attributes>
          <Attribute name="tenant" ref="request.header.tenant">default-tenant</Attribute>
        </Attributes>
        <GenerateResponse enabled="true"/>
      </OAuthV2>
      """
    And this policy XML:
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
    And this policy XML:
      """
      <OAuthV2 name="OA-Invalidate">
        <Operation>InvalidateToken</Operation>
        <Tokens>
          <Token type="accesstoken" cascade="false">request.queryparam.token</Token>
        </Tokens>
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
      <GetOAuthV2Info name="Info">
        <AccessToken ref="request.queryparam.access_token"></AccessToken>
      </GetOAuthV2Info>
      """
    And this policy XML:
      """
      <SetOAuthV2Info name="SetInfo">
        <AccessToken ref="request.queryparam.access_token"></AccessToken>
        <Attributes>
          <Attribute name="department.id" ref="request.queryparam.department_id"></Attribute>
          <Attribute name="foo">bar</Attribute>
        </Attributes>
      </SetOAuthV2Info>
      """
    And this policy XML:
      """
      <DeleteOAuthV2Info name="DeleteInfo">
        <AccessToken ref="request.header.access_token"></AccessToken>
      </DeleteOAuthV2Info>
      """
    And this policy XML:
      """
      <AssignMessage name="AM-Info">
        <Set>
          <Payload contentType="application/json">{"token":{"developer_id":"{oauthv2accesstoken.Info.developer.id}","app_name":"{oauthv2accesstoken.Info.developer.app.name}","app_id":"{oauthv2accesstoken.Info.developer.app.id}","email":"{oauthv2accesstoken.Info.developer.email}","org":"{oauthv2accesstoken.Info.organization_name}","products":"{oauthv2accesstoken.Info.api_product_list}","access_token":"{oauthv2accesstoken.Info.access_token}","scope":"{oauthv2accesstoken.Info.scope}","expires_in":"{oauthv2accesstoken.Info.expires_in}","status":"{oauthv2accesstoken.Info.status}","client_id":"{oauthv2accesstoken.Info.client_id}","tenant":"{oauthv2accesstoken.Info.accesstoken.tenant}","refresh_token":"{oauthv2accesstoken.Info.refresh_token}","refresh_token_status":"{oauthv2accesstoken.Info.refresh_token_status}","refresh_token_expires_in":"{oauthv2accesstoken.Info.refresh_token_expires_in}","refresh_count":"{oauthv2accesstoken.Info.refresh_count}","refresh_token_issued_at":"{oauthv2accesstoken.Info.refresh_token_issued_at}","revoke_reason":"{oauthv2accesstoken.Info.revoke_reason}"},"refresh":{"developer_id":"{oauthv2refreshtoken.Info.developer.id}","app_name":"{oauthv2refreshtoken.Info.developer.app.name}","app_id":"{oauthv2refreshtoken.Info.developer.app.id}","email":"{oauthv2refreshtoken.Info.developer.email}","org":"{oauthv2refreshtoken.Info.organization_name}","products":"{oauthv2refreshtoken.Info.api_product_list}","access_token":"{oauthv2refreshtoken.Info.access_token}","scope":"{oauthv2refreshtoken.Info.scope}","expires_in":"{oauthv2refreshtoken.Info.expires_in}","status":"{oauthv2refreshtoken.Info.status}","client_id":"{oauthv2refreshtoken.Info.client_id}","tenant":"{oauthv2refreshtoken.Info.accesstoken.tenant}","refresh_token":"{oauthv2refreshtoken.Info.refresh_token}","refresh_token_status":"{oauthv2refreshtoken.Info.refresh_token_status}","refresh_token_expires_in":"{oauthv2refreshtoken.Info.refresh_token_expires_in}","refresh_count":"{oauthv2refreshtoken.Info.refresh_count}","refresh_token_issued_at":"{oauthv2refreshtoken.Info.refresh_token_issued_at}"},"code":{"code":"{oauthv2authcode.Info.code}","scope":"{oauthv2authcode.Info.scope}","redirect_uri":"{oauthv2authcode.Info.redirect_uri}","client_id":"{oauthv2authcode.Info.client_id}","session":"{oauthv2authcode.Info.session}"},"client":{"client_id":"{oauthv2client.Info.client_id}","client_secret":"{oauthv2client.Info.client_secret}","redirection_uris":"{oauthv2client.Info.redirection_uris}","email":"{oauthv2client.Info.developer.email}","app_name":"{oauthv2client.Info.developer.app.name}","developer_id":"{oauthv2client.Info.developer.id}","tier":"{oauthv2client.Info.tier}"}}</Payload>
          <StatusCode>200</StatusCode>
        </Set>
        <IgnoreUnresolvedVariables>true</IgnoreUnresolvedVariables>
        <AssignTo createNew="true" type="response"/>
      </AssignMessage>
      """
    And this policy XML:
      """
      <AssignMessage name="AM-Set">
        <Set>
          <Payload contentType="application/json">{"access_token":"{oauthv2accesstoken.SetInfo.access_token}","client_id":"{oauthv2accesstoken.SetInfo.client_id}","refresh_count":"{oauthv2accesstoken.SetInfo.refresh_count}","org":"{oauthv2accesstoken.SetInfo.organization_name}","expires_in":"{oauthv2accesstoken.SetInfo.expires_in}","refresh_token_expires_in":"{oauthv2accesstoken.SetInfo.refresh_token_expires_in}","issued_at":"{oauthv2accesstoken.SetInfo.issued_at}","status":"{oauthv2accesstoken.SetInfo.status}","products":"{oauthv2accesstoken.SetInfo.api_product_list}","token_type":"{oauthv2accesstoken.SetInfo.token_type}","department":"{oauthv2accesstoken.SetInfo.department.id}","foo":"{oauthv2accesstoken.SetInfo.foo}"}</Payload>
          <StatusCode>200</StatusCode>
        </Set>
        <IgnoreUnresolvedVariables>true</IgnoreUnresolvedVariables>
        <AssignTo createNew="true" type="response"/>
      </AssignMessage>
      """
    And this policy XML:
      """
      <AssignMessage name="AM-FaultVars">
        <Set>
          <Payload contentType="application/json">{"fault":"{fault.name}","failed":"{oauthV2.Info.failed}","name":"{oauthV2.Info.fault.name}","cause":"{oauthV2.Info.fault.cause}"}</Payload>
          <StatusCode>500</StatusCode>
        </Set>
        <IgnoreUnresolvedVariables>true</IgnoreUnresolvedVariables>
      </AssignMessage>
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
          <Payload contentType="application/json">{"client_id":"{client_id}","tenant":"{accesstoken.tenant}","department":"{accesstoken.department.id}","foo":"{accesstoken.foo}"}</Payload>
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
    And the inline bundle is deployed to "test" and kept
    And the request header "Authorization" is "Basic ${basic}"
    And the request header "tenant" is "blue"
    When I send POST /oauth/token with body:
      """
      grant_type=password&username=ada&password=secret
      """
    Then the response JSON at "access_token" is kept as "token"
    And the response JSON at "refresh_token" is kept as "refresh"
    And the response JSON at "issued_at" is kept as "issued"

  Rule: GetOAuthV2Info with an access token

    # Apigee: reference/policies/get-oauth-v2-info-policy#access-token
    # Apigee: reference/policies/get-oauth-v2-info-policy#flowvariables-accesstokenvariables
    Scenario: The access token's profile is put in oauthv2accesstoken variables
      When I send GET /oauth/info?access_token=${token}
      Then the response status is 200
      And the response JSON at "token.developer_id" is a string
      And the response JSON at "token.app_name" is "web-app"
      And the response JSON at "token.app_id" is "${app_id}"
      And the response JSON at "token.email" is "ada@example.com"
      And the response JSON at "token.org" is "acme"
      And the response JSON at "token.products" is "[read-product]"
      And the response JSON at "token.access_token" is "${token}"
      And the response JSON at "token.scope" is "READ WRITE"
      And the response JSON at "token.expires_in" is "1800"
      And the response JSON at "token.status" is "approved"
      And the response JSON at "token.client_id" is "${key}"
      And the response JSON at "token.tenant" is "blue"
      And the response JSON at "token.refresh_token" is "${refresh}"
      And the response JSON at "token.refresh_token_status" is "approved"
      And the response JSON at "token.refresh_token_expires_in" is "28800"
      And the response JSON at "token.refresh_count" is "0"
      And the response JSON at "token.refresh_token_issued_at" is "${issued}"

    # Apigee: reference/policies/get-oauth-v2-info-policy#static
    Scenario: A token written in the policy is looked up as it is
      Given the request header "fixed-token" is "shTUmeI1geSKin0TODcGLXBNe9vp"
      When I send POST /oauth/token with body:
        """
        grant_type=password&username=ada&password=secret
        """
      Then the response JSON at "access_token" is "shTUmeI1geSKin0TODcGLXBNe9vp"
      Given this policy XML:
        """
        <GetOAuthV2Info name="Info">
          <AccessToken>shTUmeI1geSKin0TODcGLXBNe9vp</AccessToken>
        </GetOAuthV2Info>
        """
      And the inline bundle is deployed to "test"
      When I send GET /oauth/info
      Then the response status is 200
      And the response JSON at "token.access_token" is "shTUmeI1geSKin0TODcGLXBNe9vp"

    # Apigee: reference/policies/get-oauth-v2-info-policy#accesstokenelement
    Scenario: Without a variable or a value the token is read from the form parameter access_token
      Given this policy XML:
        """
        <GetOAuthV2Info name="Info">
          <AccessToken></AccessToken>
        </GetOAuthV2Info>
        """
      And the inline bundle is deployed to "test"
      When I send POST /oauth/info with body:
        """
        access_token=${token}
        """
      Then the response status is 200
      And the response JSON at "token.client_id" is "${key}"

    # Apigee: reference/policies/get-oauth-v2-info-policy#runtime-errors
    # Apigee: reference/policies/get-oauth-v2-info-policy#fault-variables
    Scenario: An unknown access token raises invalid_access_token with status 500
      When I send GET /oauth/info?access_token=never-issued
      Then the response status is 500
      And the fault name is "invalid_access_token"
      And the fault string is "Invalid Access Token"
      When I send GET /oauth/info?access_token=never-issued&show=fault
      Then the response JSON at "fault" is "invalid_access_token"
      And the response JSON at "failed" is "true"
      And the response JSON at "name" is "invalid_access_token"
      And the response JSON at "cause" is "Invalid Access Token"

    # Apigee: reference/policies/get-oauth-v2-info-policy#runtime-errors
    Scenario: An expired access token raises access_token_expired with status 500
      Given the clock advances 31 minutes
      When I send GET /oauth/info?access_token=${token}
      Then the response status is 500
      And the fault name is "access_token_expired"

    # Apigee: reference/policies/get-oauth-v2-info-policy#ignoreaccesstokenstatuselement
    Scenario: With IgnoreAccessTokenStatus an expired or revoked token is still described
      Given this policy XML:
        """
        <GetOAuthV2Info name="Info">
          <AccessToken ref="request.queryparam.access_token"></AccessToken>
          <IgnoreAccessTokenStatus>true</IgnoreAccessTokenStatus>
        </GetOAuthV2Info>
        """
      And the inline bundle is deployed to "test"
      When I send POST /oauth/revoke?token=${token}
      And I send GET /oauth/info?access_token=${token}
      Then the response status is 200
      And the response JSON at "token.status" is "revoked"
      And the response JSON at "token.revoke_reason" is "TOKEN_REVOKED"
      Given the clock advances 31 minutes
      When I send GET /oauth/info?access_token=${token}
      Then the response status is 200
      And the response JSON at "token.client_id" is "${key}"

    # Apigee: reference/policies/get-oauth-v2-info-policy
    @assumed
    # Assumed: "an access token must be valid or the policy will throw an invalid_access_token error"; a revoked token is taken as not valid.
    Scenario: A revoked access token raises invalid_access_token
      When I send POST /oauth/revoke?token=${token}
      And I send GET /oauth/info?access_token=${token}
      Then the response status is 500
      And the fault name is "invalid_access_token"

    # Apigee: reference/policies/get-oauth-v2-info-policy#runtime-errors
    Scenario: A token of an app whose product does not cover the proxy path raises InvalidAPICallAsNoApiProductMatchFound
      Given an API product "elsewhere-product" for the proxy "another-proxy"
      And an app "stranger" of developer "ada@example.com" with the API product "elsewhere-product"
      And the request header "Authorization" is "Basic ${stranger.basic}"
      When I send POST /oauth/token with body:
        """
        grant_type=password&username=ada&password=secret
        """
      Then the response JSON at "access_token" is kept as "strange"
      When I send GET /oauth/info?access_token=${strange}
      Then the response status is 401
      And the fault name is "InvalidAPICallAsNoApiProductMatchFound"

  Rule: GetOAuthV2Info with a refresh token, an authorization code or a client id

    # Apigee: reference/policies/get-oauth-v2-info-policy#refresh-token
    # Apigee: reference/policies/get-oauth-v2-info-policy#flowvariables-refreshtokenvariables
    Scenario: The refresh token's profile is put in oauthv2refreshtoken variables
      Given this policy XML:
        """
        <GetOAuthV2Info name="Info">
          <RefreshToken ref="request.queryparam.refresh_token"/>
        </GetOAuthV2Info>
        """
      And the inline bundle is deployed to "test"
      When I send GET /oauth/info?refresh_token=${refresh}
      Then the response status is 200
      And the response JSON at "refresh.developer_id" is a string
      And the response JSON at "refresh.app_name" is "web-app"
      And the response JSON at "refresh.app_id" is "${app_id}"
      And the response JSON at "refresh.email" is "ada@example.com"
      And the response JSON at "refresh.org" is "acme"
      And the response JSON at "refresh.products" is "[read-product]"
      And the response JSON at "refresh.access_token" is "${token}"
      And the response JSON at "refresh.scope" is "READ WRITE"
      And the response JSON at "refresh.expires_in" is "1800"
      And the response JSON at "refresh.status" is "approved"
      And the response JSON at "refresh.client_id" is "${key}"
      And the response JSON at "refresh.tenant" is "blue"
      And the response JSON at "refresh.refresh_token" is "${refresh}"
      And the response JSON at "refresh.refresh_token_status" is "approved"
      And the response JSON at "refresh.refresh_token_expires_in" is "28800"
      And the response JSON at "refresh.refresh_count" is "0"
      And the response JSON at "refresh.refresh_token_issued_at" is "${issued}"

    # Apigee: reference/policies/get-oauth-v2-info-policy#runtime-errors
    Scenario: An unknown or expired refresh token raises its fault with status 500
      Given this policy XML:
        """
        <GetOAuthV2Info name="Info">
          <RefreshToken ref="request.queryparam.refresh_token"/>
        </GetOAuthV2Info>
        """
      And the inline bundle is deployed to "test"
      When I send GET /oauth/info?refresh_token=never-issued
      Then the response status is 500
      And the fault name is "invalid_refresh_token"
      Given the clock advances 9 hours
      When I send GET /oauth/info?refresh_token=${refresh}
      Then the response status is 500
      And the fault name is "refresh_token_expired"

    # Apigee: reference/policies/get-oauth-v2-info-policy#auth-code
    # Apigee: reference/policies/get-oauth-v2-info-policy#flowvariables-authorizationcodevariables
    Scenario: The authorization code's profile is put in oauthv2authcode variables
      Given this policy XML:
        """
        <GetOAuthV2Info name="Info">
          <AuthorizationCode ref="request.formparam.code"></AuthorizationCode>
        </GetOAuthV2Info>
        """
      And the inline bundle is deployed to "test"
      When I send GET /oauth/authorize?response_type=code&client_id=${key}&scope=READ&session=s-77 without following redirects
      Then the redirect query parameter "code" is kept as "code"
      When I send POST /oauth/info with body:
        """
        code=${code}
        """
      Then the response status is 200
      And the response JSON at "code.code" is "${code}"
      And the response JSON at "code.scope" is "READ"
      And the response JSON at "code.redirect_uri" is "https://app.example.com/callback"
      And the response JSON at "code.client_id" is "${key}"
      And the response JSON at "code.session" is "s-77"

    # Apigee: reference/policies/get-oauth-v2-info-policy#runtime-errors
    Scenario: An unknown or expired authorization code raises its fault with status 500
      Given this policy XML:
        """
        <GetOAuthV2Info name="Info">
          <AuthorizationCode ref="request.queryparam.code"></AuthorizationCode>
        </GetOAuthV2Info>
        """
      And the inline bundle is deployed to "test"
      When I send GET /oauth/info?code=never-issued
      Then the response status is 500
      And the fault name is "invalid_request-authorization_code_invalid"
      When I send GET /oauth/authorize?response_type=code&client_id=${key} without following redirects
      Then the redirect query parameter "code" is kept as "code"
      Given the clock advances 11 minutes
      When I send GET /oauth/info?code=${code}
      Then the response status is 500
      And the fault name is "authorization_code_expired"

    # Apigee: reference/policies/get-oauth-v2-info-policy#client-id
    # Apigee: reference/policies/get-oauth-v2-info-policy#flowvariables-clientidvariables
    Scenario: The client's profile is put in oauthv2client variables
      Given this policy XML:
        """
        <GetOAuthV2Info name="Info">
          <ClientId ref="request.queryparam.client_id"></ClientId>
        </GetOAuthV2Info>
        """
      And the inline bundle is deployed to "test"
      When I call the management API PUT /developers/ada@example.com/apps/web-app with body:
        """
        {"name": "web-app", "attributes": [{"name": "tier", "value": "gold"}]}
        """
      And I send GET /oauth/info?client_id=${key}
      Then the response status is 200
      And the response JSON at "client.client_id" is "${key}"
      And the response JSON at "client.client_secret" is "${secret}"
      And the response JSON at "client.redirection_uris" is "https://app.example.com/callback"
      And the response JSON at "client.email" is "ada@example.com"
      And the response JSON at "client.app_name" is "web-app"
      And the response JSON at "client.developer_id" is a string
      And the response JSON at "client.tier" is "gold"

    # Apigee: reference/policies/get-oauth-v2-info-policy#runtime-errors
    # Apigee: reference/policies/get-oauth-v2-info-policy#example-error-response
    Scenario: An unknown client id raises invalid_client-invalid_client_id with status 500
      Given this policy XML:
        """
        <GetOAuthV2Info name="Info">
          <ClientId ref="request.queryparam.client_id"></ClientId>
        </GetOAuthV2Info>
        """
      And the inline bundle is deployed to "test"
      When I send GET /oauth/info?client_id=nobody
      Then the response status is 500
      And the fault name is "invalid_client-invalid_client_id"
      And the fault string is "ClientId is Invalid"

  Rule: SetOAuthV2Info

    # Apigee: reference/policies/set-oauth-v2-info-policy#basic-example
    # Apigee: reference/policies/set-oauth-v2-info-policy#attributesattributeelement
    # Apigee: reference/policies/set-oauth-v2-info-policy#flowvariables
    Scenario: Attributes are added to the token's profile and the token variables are set
      When I send POST /oauth/set?access_token=${token}&department_id=d-12
      Then the response status is 200
      And the response JSON at "access_token" is "${token}"
      And the response JSON at "client_id" is "${key}"
      And the response JSON at "refresh_count" is "0"
      And the response JSON at "org" is "acme"
      And the response JSON at "expires_in" is "1800"
      And the response JSON at "refresh_token_expires_in" is "28800"
      And the response JSON at "issued_at" is "${issued}"
      And the response JSON at "status" is "approved"
      And the response JSON at "products" is "[read-product]"
      And the response JSON at "token_type" is "BearerToken"
      And the response JSON at "department" is "d-12"
      And the response JSON at "foo" is "bar"
      Given the request header "Authorization" is "Bearer ${token}"
      When I send GET /oauth/resource
      Then the response JSON at "department" is "d-12"
      And the response JSON at "foo" is "bar"
      And the response JSON at "tenant" is "blue"

    # Apigee: reference/policies/set-oauth-v2-info-policy#basic-example
    Scenario: An attribute the token already has is updated
      Given this policy XML:
        """
        <SetOAuthV2Info name="SetInfo">
          <AccessToken ref="request.queryparam.access_token"></AccessToken>
          <Attributes>
            <Attribute name="tenant">green</Attribute>
          </Attributes>
        </SetOAuthV2Info>
        """
      And the inline bundle is deployed to "test"
      When I send POST /oauth/set?access_token=${token}
      Then the response status is 200
      Given the request header "Authorization" is "Bearer ${token}"
      When I send GET /oauth/resource
      Then the response JSON at "tenant" is "green"

    # Apigee: reference/policies/set-oauth-v2-info-policy#runtime-errors
    Scenario: An unknown or expired token raises its fault with status 500
      When I send POST /oauth/set?access_token=never-issued
      Then the response status is 500
      And the fault name is "invalid_access_token"
      And the fault string is "Invalid Access Token"
      Given the clock advances 31 minutes
      When I send POST /oauth/set?access_token=${token}
      Then the response status is 500
      And the fault name is "access_token_expired"

    # Apigee: reference/policies/set-oauth-v2-info-policy
    @assumed
    # Assumed: "the access token referenced must be valid and in an approved state"; a revoked one gets the invalid-token fault.
    Scenario: A revoked token cannot be changed
      When I send POST /oauth/revoke?token=${token}
      And I send POST /oauth/set?access_token=${token}
      Then the response status is 500
      And the fault name is "invalid_access_token"

    # Apigee: reference/policies/set-oauth-v2-info-policy#accesstokenelement
    # Apigee: reference/policies/set-oauth-v2-info-policy#attributeselement
    Scenario Outline: SetOAuthV2Info without its required <missing> is refused at deployment
      Given a SetOAuthV2Info policy "SetInfo" holding "<config>"
      When I deploy the inline bundle to "test"
      Then the deployment is refused
      And the deployment error mentions "<missing>"

      Examples:
        | missing     | config                                                      |
        | AccessToken | <Attributes><Attribute name='a'>b</Attribute></Attributes>  |
        | Attributes  | <AccessToken ref='request.queryparam.access_token'/>        |

  Rule: DeleteOAuthV2Info

    # Apigee: reference/policies/delete-oauth-v2-info#delete-access-token
    Scenario: A deleted access token no longer exists
      Given the request header "access_token" is "${token}"
      When I send POST /oauth/delete
      Then the response status is 200
      Given the request header "Authorization" is "Bearer ${token}"
      When I send GET /oauth/resource
      Then the response status is 401
      And the fault name is "invalid_access_token"

    # Apigee: reference/policies/delete-oauth-v2-info#delete-auth-code
    Scenario: A deleted authorization code can no longer be exchanged
      Given this policy XML:
        """
        <DeleteOAuthV2Info name="DeleteInfo">
          <AuthorizationCode ref="request.queryparam.code"></AuthorizationCode>
        </DeleteOAuthV2Info>
        """
      And the inline bundle is deployed to "test"
      When I send GET /oauth/authorize?response_type=code&client_id=${key} without following redirects
      Then the redirect query parameter "code" is kept as "code"
      When I send POST /oauth/delete?code=${code}
      Then the response status is 200
      When I send POST /oauth/token with body:
        """
        grant_type=authorization_code&code=${code}
        """
      Then the response status is 400
      And the response JSON at "Error" is "Invalid Authorization Code"

    # Apigee: reference/policies/delete-oauth-v2-info#runtime-errors
    Scenario: Deleting an unknown access token raises invalid_access_token with status 401
      Given the request header "access_token" is "never-issued"
      When I send POST /oauth/delete
      Then the response status is 401
      And the fault name is "invalid_access_token"

    # Apigee: reference/policies/delete-oauth-v2-info#runtime-errors
    Scenario: Deleting an unknown authorization code raises its fault with status 401
      Given this policy XML:
        """
        <DeleteOAuthV2Info name="DeleteInfo">
          <AuthorizationCode ref="request.queryparam.code"></AuthorizationCode>
        </DeleteOAuthV2Info>
        """
      And the inline bundle is deployed to "test"
      When I send POST /oauth/delete?code=never-issued
      Then the response status is 401
      And the fault name is "invalid_request-authorization_code_invalid"

    # Apigee: reference/policies/delete-oauth-v2-info#accesstokenelement
    Scenario: DeleteOAuthV2Info with neither element is refused at deployment
      Given a DeleteOAuthV2Info policy "DeleteInfo" holding "<Attributes/>"
      When I deploy the inline bundle to "test"
      Then the deployment is refused
      And the deployment error mentions "AccessToken"
