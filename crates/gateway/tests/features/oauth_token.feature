Feature: OAuthV2 GenerateAccessToken (client credentials and password grants)
  The token endpoint of an Apigee proxy: an OAuthV2 policy with the
  GenerateAccessToken operation issues opaque bearer tokens to registered apps.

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
            <Response>
              <Step><Name>AM-Vars</Name><Condition>request.queryparam.show = "vars"</Condition></Step>
            </Response>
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
      <OAuthV2 name="OA-Token">
        <Operation>GenerateAccessToken</Operation>
        <ExpiresIn>1800000</ExpiresIn>
        <SupportedGrantTypes>
          <GrantType>client_credentials</GrantType>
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
      <AssignMessage name="AM-Vars">
        <Set>
          <Payload contentType="application/json">{"access_token":"{oauthv2accesstoken.OA-Token.access_token}","expires_in":"{oauthv2accesstoken.OA-Token.expires_in}","token_type":"{oauthv2accesstoken.OA-Token.token_type}","client_id":"{oauthv2accesstoken.OA-Token.client_id}","status":"{oauthv2accesstoken.OA-Token.status}","scope":"{oauthv2accesstoken.OA-Token.scope}","email":"{oauthv2accesstoken.OA-Token.developer.email}","org":"{oauthv2accesstoken.OA-Token.organization_name}","products":"{oauthv2accesstoken.OA-Token.api_product_list}","refresh_count":"{oauthv2accesstoken.OA-Token.refresh_count}","refresh_token":"{oauthv2accesstoken.OA-Token.refresh_token}","refresh_token_expires_in":"{oauthv2accesstoken.OA-Token.refresh_token_expires_in}","refresh_token_issued_at":"{oauthv2accesstoken.OA-Token.refresh_token_issued_at}","refresh_token_status":"{oauthv2accesstoken.OA-Token.refresh_token_status}"}</Payload>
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
          <Payload contentType="application/json">{"fault":"{fault.name}","failed":"{oauthV2.OA-Token.failed}","name":"{oauthV2.OA-Token.fault.name}","cause":"{oauthV2.OA-Token.fault.cause}"}</Payload>
          <StatusCode>400</StatusCode>
        </Set>
        <IgnoreUnresolvedVariables>true</IgnoreUnresolvedVariables>
      </AssignMessage>
      """
    And this policy XML:
      """
      <AssignMessage name="AM-Resource">
        <Set>
          <Payload contentType="application/json">{"client_id":"{client_id}","scope":"{scope}","employee_id":"{accesstoken.employee_id}","tenant":"{accesstoken.tenant}"}</Payload>
          <StatusCode>200</StatusCode>
        </Set>
        <IgnoreUnresolvedVariables>true</IgnoreUnresolvedVariables>
        <AssignTo createNew="true" type="response"/>
      </AssignMessage>
      """
    And an API product "read-product" for the proxy "oauth" with the scopes "A B"
    And an API product "write-product" for the proxy "oauth" with the scopes "C X"
    And a developer "ada@example.com"
    And an app "batch-job" of developer "ada@example.com" with:
      | apiProducts | read-product, write-product |

  Rule: The client credentials grant

    # Apigee: security/oauth/access-tokens#requestinganaccesstokenclientcredentialsgranttype-returns
    # Apigee: reference/policies/oauthv2-policy#generateresponseelement
    # The response reports the expiry one second short of the configured one:
    # Apigee: security/oauth/access-tokens#refreshinganaccesstoken-returns
    Scenario: The token response has the documented fields, all as strings
      Given the inline bundle is deployed to "test"
      And the request header "Authorization" is "Basic ${basic}"
      When I send POST /oauth/token with body:
        """
        grant_type=client_credentials
        """
      Then the response status is 200
      And the response JSON at "token_type" is "BearerToken"
      And the response JSON at "status" is "approved"
      And the response JSON at "client_id" is "${key}"
      And the response JSON at "expires_in" is "1799"
      And the response JSON at "expires_in" is a string
      And the response JSON at "issued_at" is a string
      And the response JSON at "application_name" is "${app_id}"
      And the response JSON at "api_product_list" is "[read-product, write-product]"
      And the response JSON at "api_product_list_json[1]" is "write-product"
      And the response body contains '"developer.email":"ada@example.com"'
      And the response JSON at "organization_name" is "acme"
      And the response JSON at "refresh_token_expires_in" is "0"
      And the response JSON at "refresh_count" is "0"
      And the response JSON at "access_token" is a string

    # Apigee: security/oauth/access-tokens#requestinganaccesstokenclientcredentialsgranttype-returns
    Scenario: The client credentials grant issues no refresh token
      Given the inline bundle is deployed to "test"
      And the request header "Authorization" is "Basic ${basic}"
      When I send POST /oauth/token with body:
        """
        grant_type=client_credentials
        """
      Then the response JSON at "refresh_token" is "null"
      And the response JSON at "refresh_token_status" is "null"

    # Apigee: security/oauth/access-tokens#requestinganaccesstokenclientcredentialsgranttype-authentication
    Scenario: The client id and secret may be sent as form parameters
      Given the inline bundle is deployed to "test"
      When I send POST /oauth/token with body:
        """
        grant_type=client_credentials&client_id=${key}&client_secret=${secret}
        """
      Then the response status is 200
      And the response JSON at "client_id" is "${key}"

    # Apigee: reference/policies/oauthv2-policy#granttype
    Scenario: <GrantType> names another place for the grant type
      Given this policy XML:
        """
        <OAuthV2 name="OA-Token">
          <Operation>GenerateAccessToken</Operation>
          <SupportedGrantTypes>
            <GrantType>client_credentials</GrantType>
          </SupportedGrantTypes>
          <GrantType>request.queryparam.grant_type</GrantType>
          <GenerateResponse/>
        </OAuthV2>
        """
      And the inline bundle is deployed to "test"
      And the request header "Authorization" is "Basic ${basic}"
      When I send POST /oauth/token?grant_type=client_credentials
      Then the response status is 200

    # Apigee: reference/policies/oauth-http-status-code-reference#generateaccesstoken-nogranttypecustompolicy
    Scenario: A request without a grant type is refused
      Given the inline bundle is deployed to "test"
      And the request header "Authorization" is "Basic ${basic}"
      When I send POST /oauth/token
      Then the response status is 400
      And the response JSON at "ErrorCode" is "invalid_request"
      And the response JSON at "Error" is "Required param : grant_type"

    # Apigee: reference/policies/oauth-http-status-code-reference#generateaccesstoken-invalidgranttype
    Scenario: A grant type the policy does not list is refused
      Given the inline bundle is deployed to "test"
      And the request header "Authorization" is "Basic ${basic}"
      When I send POST /oauth/token with body:
        """
        grant_type=client_credentials_invalid
        """
      Then the response status is 400
      And the response JSON at "ErrorCode" is "invalid_request"
      And the response JSON at "Error" is "Unsupported grant type : client_credentials_invalid"

    # Apigee: reference/policies/oauthv2-policy#oauthv2policy-runtimeerrors
    Scenario: Without <GenerateResponse> an unlisted grant type raises UnSupportedGrantType
      Given this policy XML:
        """
        <OAuthV2 name="OA-Token">
          <Operation>GenerateAccessToken</Operation>
          <SupportedGrantTypes>
            <GrantType>client_credentials</GrantType>
          </SupportedGrantTypes>
        </OAuthV2>
        """
      And the inline bundle is deployed to "test"
      And the request header "Authorization" is "Basic ${basic}"
      When I send POST /oauth/token with body:
        """
        grant_type=password
        """
      Then the response status is 500
      And the fault code is "steps.oauth.v2.UnSupportedGrantType"

    # Apigee: reference/policies/oauthv2-policy#example-error-response
    # Apigee: reference/policies/oauthv2-policy#oauthv2policy-runtimeerrors
    Scenario: With <GenerateResponse> an unknown client gets invalid_client and 401
      Given the inline bundle is deployed to "test"
      When I send POST /oauth/token with body:
        """
        grant_type=client_credentials&client_id=nobody&client_secret=nothing
        """
      Then the response status is 401
      And the response JSON at "ErrorCode" is "invalid_client"
      And the response JSON at "Error" is "ClientId is Invalid"

    # Apigee: reference/policies/oauthv2-policy#oauthv2policy-runtimeerrors
    Scenario: Without <GenerateResponse> an unknown client raises InvalidClientIdentifier and 500
      Given this policy XML:
        """
        <OAuthV2 name="OA-Token">
          <Operation>GenerateAccessToken</Operation>
          <SupportedGrantTypes>
            <GrantType>client_credentials</GrantType>
          </SupportedGrantTypes>
        </OAuthV2>
        """
      And the inline bundle is deployed to "test"
      When I send POST /oauth/token with body:
        """
        grant_type=client_credentials&client_id=nobody&client_secret=nothing
        """
      Then the response status is 500
      And the fault name is "InvalidClientIdentifier"

    # Apigee: reference/policies/oauthv2-policy#fault-variables
    Scenario: Without <GenerateResponse> a failure sets the fault variables for fault rules
      Given this policy XML:
        """
        <OAuthV2 name="OA-Token">
          <Operation>GenerateAccessToken</Operation>
          <SupportedGrantTypes>
            <GrantType>client_credentials</GrantType>
          </SupportedGrantTypes>
        </OAuthV2>
        """
      And the inline bundle is deployed to "test"
      And the request header "Authorization" is "Basic ${basic}"
      When I send POST /oauth/token?show=fault
      Then the response status is 400
      And the response JSON at "fault" is "InvalidRequest"
      And the response JSON at "failed" is "true"
      And the response JSON at "name" is "InvalidRequest"
      And the response JSON at "cause" is "Required param : grant_type"

    # Apigee: reference/policies/oauthv2-policy#generateresponseelement
    # Apigee: reference/policies/oauthv2-policy#flowvariables-generateaccesstokenandrefreshaccesstokenoperations
    Scenario: Without <GenerateResponse> the token is reported in flow variables only
      Given this policy XML:
        """
        <OAuthV2 name="OA-Token">
          <Operation>GenerateAccessToken</Operation>
          <ExpiresIn>1800000</ExpiresIn>
          <SupportedGrantTypes>
            <GrantType>client_credentials</GrantType>
          </SupportedGrantTypes>
        </OAuthV2>
        """
      And the inline bundle is deployed to "test"
      And the request header "Authorization" is "Basic ${basic}"
      When I send POST /oauth/token?show=vars with body:
        """
        grant_type=client_credentials
        """
      Then the response status is 200
      And the response JSON at "access_token" is a string
      And the response JSON at "expires_in" is "1799"
      And the response JSON at "token_type" is "BearerToken"
      And the response JSON at "client_id" is "${key}"
      And the response JSON at "status" is "approved"
      And the response JSON at "scope" is "A B C X"
      And the response JSON at "email" is "ada@example.com"
      And the response JSON at "org" is "acme"
      And the response JSON at "products" is "[read-product, write-product]"
      And the response JSON at "refresh_count" is "0"
      And the response JSON at "refresh_token" is ""

    # Apigee: reference/policies/oauthv2-policy#oauthv2policy-runtimeerrors
    Scenario: A <ClientId> variable that does not resolve raises FailedToResolveClientId
      Given this policy XML:
        """
        <OAuthV2 name="OA-Token">
          <Operation>GenerateAccessToken</Operation>
          <SupportedGrantTypes>
            <GrantType>client_credentials</GrantType>
          </SupportedGrantTypes>
          <ClientId>request.header.client_id</ClientId>
        </OAuthV2>
        """
      And the inline bundle is deployed to "test"
      When I send POST /oauth/token with body:
        """
        grant_type=client_credentials
        """
      Then the response status is 500
      And the fault code is "steps.oauth.v2.FailedToResolveClientId"

  Rule: Expiry

    # Apigee: reference/policies/oauthv2-policy#expiresinelement
    Scenario: The <ExpiresIn> variable wins over the literal value
      Given this policy XML:
        """
        <OAuthV2 name="OA-Token">
          <Operation>GenerateAccessToken</Operation>
          <ExpiresIn ref="request.header.ttl">3600000</ExpiresIn>
          <SupportedGrantTypes>
            <GrantType>client_credentials</GrantType>
          </SupportedGrantTypes>
          <GenerateResponse enabled="true"/>
        </OAuthV2>
        """
      And the inline bundle is deployed to "test"
      And the request header "Authorization" is "Basic ${basic}"
      And the request body is:
        """
        grant_type=client_credentials
        """
      When I send POST /oauth/token with headers:
        | ttl | 60000 |
      Then the response JSON at "expires_in" is "59"
      When I send POST /oauth/token
      Then the response JSON at "expires_in" is "3599"

    # Apigee: reference/policies/oauthv2-policy#expiresinelement
    # Apigee: reference/policies/oauthv2-policy#oauthv2policy-runtimeerrors
    Scenario: A token stops working when <ExpiresIn> has passed
      Given the inline bundle is deployed to "test"
      And the request header "Authorization" is "Basic ${basic}"
      And the request body is:
        """
        grant_type=client_credentials
        """
      When I send POST /oauth/token
      Given the response JSON at "access_token" is kept as "token"
      And the request header "Authorization" is "Bearer ${token}"
      When I send GET /oauth/resource
      Then the response status is 200
      Given the clock advances 31 minutes
      When I send GET /oauth/resource
      Then the response status is 401
      And the fault name is "access_token_expired"

  Rule: Custom attributes

    # Apigee: reference/policies/oauthv2-policy#attributesattribute
    # Apigee: security/oauth/customizing-access-tokens#gettingcustomattributesatruntime
    Scenario: An attribute takes the variable's value, or the text when the variable is unset
      Given this policy XML:
        """
        <OAuthV2 name="OA-Token">
          <Operation>GenerateAccessToken</Operation>
          <SupportedGrantTypes>
            <GrantType>client_credentials</GrantType>
          </SupportedGrantTypes>
          <GenerateResponse enabled="true"/>
          <Attributes>
            <Attribute name="employee_id" ref="request.header.employee" display="true">unknown</Attribute>
            <Attribute name="tenant" ref="request.header.tenant">default-tenant</Attribute>
          </Attributes>
        </OAuthV2>
        """
      And the inline bundle is deployed to "test"
      And the request header "Authorization" is "Basic ${basic}"
      And the request header "employee" is "e-42"
      And the request body is:
        """
        grant_type=client_credentials
        """
      When I send POST /oauth/token
      Then the response JSON at "employee_id" is "e-42"
      And the response JSON at "tenant" is "default-tenant"
      Given the response JSON at "access_token" is kept as "token"
      And the request header "Authorization" is "Bearer ${token}"
      When I send GET /oauth/resource
      Then the response JSON at "employee_id" is "e-42"
      And the response JSON at "tenant" is "default-tenant"

    # Apigee: reference/policies/oauthv2-policy#attributesattribute-displayingorhidingcustomattributesintheresponse
    Scenario: An attribute with display="false" is stored but left out of the response
      Given this policy XML:
        """
        <OAuthV2 name="OA-Token">
          <Operation>GenerateAccessToken</Operation>
          <SupportedGrantTypes>
            <GrantType>client_credentials</GrantType>
          </SupportedGrantTypes>
          <GenerateResponse enabled="true"/>
          <Attributes>
            <Attribute name="employee_id" ref="request.header.employee" display="false"/>
          </Attributes>
        </OAuthV2>
        """
      And the inline bundle is deployed to "test"
      And the request header "Authorization" is "Basic ${basic}"
      And the request header "employee" is "e-42"
      And the request body is:
        """
        grant_type=client_credentials
        """
      When I send POST /oauth/token
      Then the response JSON at "employee_id" is "null"
      Given the response JSON at "access_token" is kept as "token"
      And the request header "Authorization" is "Bearer ${token}"
      When I send GET /oauth/resource
      Then the response JSON at "employee_id" is "e-42"

    # Apigee: reference/policies/revoke-oauth-v2-policy
    # Apigee: reference/policies/oauthv2-policy#appenduserelement
    Scenario: <AppEndUser> puts the end user id in the token as app_enduser
      Given this policy XML:
        """
        <OAuthV2 name="OA-Token">
          <Operation>GenerateAccessToken</Operation>
          <SupportedGrantTypes>
            <GrantType>client_credentials</GrantType>
          </SupportedGrantTypes>
          <GenerateResponse enabled="true"/>
          <AppEndUser>request.queryparam.app_enduser</AppEndUser>
        </OAuthV2>
        """
      And the inline bundle is deployed to "test"
      And the request header "Authorization" is "Basic ${basic}"
      When I send POST /oauth/token?app_enduser=6ZG094fgnjNf02EK with body:
        """
        grant_type=client_credentials
        """
      Then the response JSON at "app_enduser" is "6ZG094fgnjNf02EK"
      When I send POST /oauth/token with body:
        """
        grant_type=client_credentials
        """
      Then the response JSON at "app_enduser" is "null"

  Rule: Without a <Scope> element

    # Apigee: security/oauth/working-scopes#codeexamples-defaultcase
    Scenario: Without a <Scope> element the token gets every scope of the app's products
      Given the inline bundle is deployed to "test"
      And the request header "Authorization" is "Basic ${basic}"
      When I send POST /oauth/token?scope=A with body:
        """
        grant_type=client_credentials
        """
      Then the response JSON at "scope" is "A B C X"

  Rule: Scopes come from the app's API products

    Background:
      Given this policy XML:
        """
        <OAuthV2 name="OA-Token">
          <Operation>GenerateAccessToken</Operation>
          <SupportedGrantTypes>
            <GrantType>client_credentials</GrantType>
          </SupportedGrantTypes>
          <Scope>request.queryparam.scope</Scope>
          <GenerateResponse enabled="true"/>
        </OAuthV2>
        """

    # Apigee: security/oauth/working-scopes#howarescopesassignedtoaccesstokens
    # Apigee: security/oauth/working-scopes#codeexamples-filteringcase
    Scenario Outline: The requested scopes are filtered by the scopes the app recognizes
      Given the inline bundle is deployed to "test"
      And the request header "Authorization" is "Basic ${basic}"
      When I send POST /oauth/token?<query> with body:
        """
        grant_type=client_credentials
        """
      Then the response status is 200
      And the response JSON at "scope" is "<granted>"

      Examples:
        | query           | granted |
        | scope=A%20X     | A X     |
        | scope=X%20Y%20Z | X       |
        | scope=Y%20Z     |         |
        | scope=          | A B C X |
        | other=1         | A B C X |

    # Apigee: security/oauth/working-scopes#howarescopesassignedtoaccesstokens
    Scenario: Scopes set on the app itself replace the scopes of its products
      Given an app "scoped-app" of developer "ada@example.com" with:
        | apiProducts | read-product |
        | scopes      | P Q          |
      And the inline bundle is deployed to "test"
      And the request header "Authorization" is "Basic ${scoped-app.basic}"
      When I send POST /oauth/token with body:
        """
        grant_type=client_credentials
        """
      Then the response JSON at "scope" is "P Q"

  Rule: The password grant

    Background:
      Given this policy XML:
        """
        <OAuthV2 name="OA-Token">
          <Operation>GenerateAccessToken</Operation>
          <ExpiresIn>1800000</ExpiresIn>
          <RefreshTokenExpiresIn>28800000</RefreshTokenExpiresIn>
          <SupportedGrantTypes>
            <GrantType>password</GrantType>
          </SupportedGrantTypes>
          <GenerateResponse enabled="true"/>
        </OAuthV2>
        """

    # Apigee: security/oauth/access-tokens#requestinganaccesstokenpasswordgranttype-returns
    Scenario: The password grant issues an access token and a refresh token
      Given the inline bundle is deployed to "test"
      And the request header "Authorization" is "Basic ${basic}"
      When I send POST /oauth/token with body:
        """
        grant_type=password&username=a_username&password=a_password
        """
      Then the response status is 200
      And the response JSON at "expires_in" is "1799"
      And the response JSON at "refresh_token" is a string
      And the response JSON at "refresh_token_status" is "approved"
      And the response JSON at "refresh_token_expires_in" is "28799"
      And the response JSON at "refresh_token_issued_at" is a string
      And the response JSON at "refresh_count" is "0"

    # Apigee: reference/policies/oauthv2-policy#refreshtokenexpiresinelement
    Scenario: A refresh token lasts 30 days when <RefreshTokenExpiresIn> is not given
      Given this policy XML:
        """
        <OAuthV2 name="OA-Token">
          <Operation>GenerateAccessToken</Operation>
          <SupportedGrantTypes>
            <GrantType>password</GrantType>
          </SupportedGrantTypes>
          <GenerateResponse enabled="true"/>
        </OAuthV2>
        """
      And the inline bundle is deployed to "test"
      And the request header "Authorization" is "Basic ${basic}"
      When I send POST /oauth/token with body:
        """
        grant_type=password&username=a_username&password=a_password
        """
      Then the response JSON at "refresh_token_expires_in" is "2591999"

    # Apigee: reference/policies/oauthv2-policy#refreshtokenexpiresinelement
    Scenario: The <RefreshTokenExpiresIn> variable wins over the literal value
      Given this policy XML:
        """
        <OAuthV2 name="OA-Token">
          <Operation>GenerateAccessToken</Operation>
          <RefreshTokenExpiresIn ref="request.header.refresh-ttl">86400000</RefreshTokenExpiresIn>
          <SupportedGrantTypes>
            <GrantType>password</GrantType>
          </SupportedGrantTypes>
          <GenerateResponse enabled="true"/>
        </OAuthV2>
        """
      And the inline bundle is deployed to "test"
      And the request header "Authorization" is "Basic ${basic}"
      And the request header "refresh-ttl" is "120000"
      When I send POST /oauth/token with body:
        """
        grant_type=password&username=a_username&password=a_password
        """
      Then the response JSON at "refresh_token_expires_in" is "119"

    # Apigee: reference/policies/oauth-http-status-code-reference#generateaccesstoken-nousername
    # Apigee: reference/policies/oauth-http-status-code-reference#generateaccesstoken-nopassword
    Scenario Outline: The password grant needs the user name and the password
      Given the inline bundle is deployed to "test"
      And the request header "Authorization" is "Basic ${basic}"
      When I send POST /oauth/token with body:
        """
        grant_type=password&<sent>
        """
      Then the response status is 400
      And the response JSON at "ErrorCode" is "invalid_request"
      And the response JSON at "Error" is "Required param : <missing>"

      Examples:
        | sent                | missing  |
        | password=a_password | username |
        | username=a_username | password |

    # Apigee: reference/policies/oauthv2-policy#usernameelement
    # Apigee: reference/policies/oauthv2-policy#passwordelement
    Scenario: <UserName> and <PassWord> name other places for the credentials
      Given this policy XML:
        """
        <OAuthV2 name="OA-Token">
          <Operation>GenerateAccessToken</Operation>
          <SupportedGrantTypes>
            <GrantType>password</GrantType>
          </SupportedGrantTypes>
          <UserName>request.queryparam.user_name</UserName>
          <PassWord>request.header.password</PassWord>
          <GenerateResponse enabled="true"/>
        </OAuthV2>
        """
      And the inline bundle is deployed to "test"
      And the request header "Authorization" is "Basic ${basic}"
      And the request header "password" is "a_password"
      When I send POST /oauth/token?user_name=a_username with body:
        """
        grant_type=password
        """
      Then the response status is 200
      When I send POST /oauth/token with body:
        """
        grant_type=password&username=a_username
        """
      Then the response status is 400
      And the response JSON at "Error" is "Required param : username"

  Rule: Configuration the policy cannot run with is refused at deployment

    # Apigee: reference/policies/oauthv2-policy#deployment-errors
    Scenario Outline: <error> stops the deployment
      Given an OAuthV2 policy "OA-Token" holding "<config>"
      When I deploy the inline bundle to "test"
      Then the deployment is refused
      And the deployment error mentions "<error>"

      Examples:
        | error                                          | config                                                                                           |
        | InvalidValueForExpiresIn                       | <Operation>GenerateAccessToken</Operation><ExpiresIn>0</ExpiresIn>                               |
        | InvalidValueForExpiresIn                       | <Operation>GenerateAccessToken</Operation><ExpiresIn>-5</ExpiresIn>                              |
        | InvalidValueForRefreshTokenExpiresIn           | <Operation>GenerateAccessToken</Operation><RefreshTokenExpiresIn>0</RefreshTokenExpiresIn>       |
        | InvalidGrantType                               | <SupportedGrantTypes><GrantType>device_code</GrantType></SupportedGrantTypes>                    |
        | ExpiresInNotApplicableForOperation             | <Operation>VerifyAccessToken</Operation><ExpiresIn>1000</ExpiresIn>                              |
        | RefreshTokenExpiresInNotApplicableForOperation | <Operation>VerifyAccessToken</Operation><RefreshTokenExpiresIn>1000</RefreshTokenExpiresIn>      |
        | GrantTypesNotApplicableForOperation            | <Operation>VerifyAccessToken</Operation><SupportedGrantTypes><GrantType>password</GrantType></SupportedGrantTypes> |
        | InvalidOperation                               | <Operation>GenerateSomething</Operation>                                                         |
        | TokenValueRequired                             | <Operation>InvalidateToken</Operation><Tokens/>                                                  |
