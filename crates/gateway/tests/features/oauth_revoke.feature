Feature: RevokeOAuthV2
  Revokes the access tokens of a developer app, of an app end user, or
  of both, and with Cascade their refresh tokens too.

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
            <Request><Step><Name>Revoke</Name></Step></Request>
            <Response><Step><Name>AM-Done</Name></Step></Response>
            <Condition>proxy.pathsuffix MatchesPath "/revoke"</Condition>
          </Flow>
          <Flow name="resource">
            <Request><Step><Name>OA-Verify</Name></Step></Request>
            <Response><Step><Name>AM-Done</Name></Step></Response>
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
        <DisplayName>OAuth 2.0.0 1</DisplayName>
        <ExternalAuthorization>false</ExternalAuthorization>
        <Operation>GenerateAccessToken</Operation>
        <SupportedGrantTypes>
          <GrantType>client_credentials</GrantType>
          <GrantType>password</GrantType>
        </SupportedGrantTypes>
        <GenerateResponse enabled="true"/>
        <AppEndUser>request.header.appuserID</AppEndUser>
        <ExpiresIn>960000</ExpiresIn>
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
      <RevokeOAuthV2 continueOnError="false" enabled="true" name="Revoke">
        <DisplayName>Revoke OAuth v2.0-1</DisplayName>
        <AppId ref="request.queryparam.app_id"></AppId>
      </RevokeOAuthV2>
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
    And an API product "read-product" for the proxy "oauth"
    And a developer "ada@example.com"
    And an app "first-app" of developer "ada@example.com" with:
      | apiProducts | read-product |
    And an app "second-app" of developer "ada@example.com" with:
      | apiProducts | read-product |

  Rule: Which tokens are revoked

    Background:
      Given the inline bundle is deployed to "test" and kept
      And the request body is:
        """
        grant_type=password&username=ada&password=secret
        """
      When I send POST /oauth/token with headers:
        | Authorization | Basic ${first-app.basic} |
        | appuserID     | 6ZG094fgnjNf02EK         |
      Then the response JSON at "access_token" is kept as "first-user-a"
      And the response JSON at "refresh_token" is kept as "first-refresh"
      And the response JSON at "issued_at" is kept as "issued"
      When I send POST /oauth/token with headers:
        | Authorization | Basic ${first-app.basic} |
        | appuserID     | other-user               |
      Then the response JSON at "access_token" is kept as "first-user-b"
      When I send POST /oauth/token with headers:
        | Authorization | Basic ${second-app.basic} |
        | appuserID     | 6ZG094fgnjNf02EK          |
      Then the response JSON at "access_token" is kept as "second-user-a"

    # Apigee: reference/policies/revoke-oauth-v2-policy#developer-app-id
    # Apigee: reference/policies/revoke-oauth-v2-policy#revoke-by-developer-app-id
    Scenario: With <AppId> every access token of that app is revoked, and no other
      When I send POST /oauth/revoke?app_id=${first-app.id}
      Then the response status is 200
      When I send GET /oauth/resource with headers:
        | Authorization | Bearer ${first-user-a} |
      Then the response status is 401
      And the fault name is "access_token_not_approved"
      When I send GET /oauth/resource with headers:
        | Authorization | Bearer ${first-user-b} |
      Then the response status is 401
      When I send GET /oauth/resource with headers:
        | Authorization | Bearer ${second-user-a} |
      Then the response status is 200

    # Apigee: reference/policies/revoke-oauth-v2-policy#appidelement
    Scenario: The app id may be written in the policy
      Given this policy XML:
        """
        <RevokeOAuthV2 name="Revoke">
          <AppId>${second-app.id}</AppId>
        </RevokeOAuthV2>
        """
      And the inline bundle is deployed to "test"
      When I send POST /oauth/revoke
      Then the response status is 200
      When I send GET /oauth/resource with headers:
        | Authorization | Bearer ${second-user-a} |
      Then the response status is 401
      When I send GET /oauth/resource with headers:
        | Authorization | Bearer ${first-user-a} |
      Then the response status is 200

    # Apigee: reference/policies/revoke-oauth-v2-policy#revoke-by-app-end-user-id
    # Apigee: security/oauth/enable-retrieval-and-revocation-oauth-20-access-tokens-end-user-id-app-id-or-both
    Scenario: With <EndUserId> every access token issued to that end user is revoked
      Given this policy XML:
        """
        <RevokeOAuthV2 continueOnError="false" enabled="true" name="Revoke">
          <DisplayName>Get OAuth v2.0 Info 1</DisplayName>
          <EndUserId ref="request.header.appuserID"></EndUserId>
          <Cascade>false</Cascade>
        </RevokeOAuthV2>
        """
      And the inline bundle is deployed to "test"
      When I send POST /oauth/revoke with headers:
        | appuserID | 6ZG094fgnjNf02EK |
      Then the response status is 200
      When I send GET /oauth/resource with headers:
        | Authorization | Bearer ${first-user-a} |
      Then the response status is 401
      When I send GET /oauth/resource with headers:
        | Authorization | Bearer ${second-user-a} |
      Then the response status is 401
      When I send GET /oauth/resource with headers:
        | Authorization | Bearer ${first-user-b} |
      Then the response status is 200

    # Apigee: reference/policies/revoke-oauth-v2-policy
    Scenario: With both ids only the tokens of that app and that end user are revoked
      Given this policy XML:
        """
        <RevokeOAuthV2 name="Revoke">
          <AppId ref="request.queryparam.app_id"></AppId>
          <EndUserId ref="request.queryparam.user"></EndUserId>
        </RevokeOAuthV2>
        """
      And the inline bundle is deployed to "test"
      When I send POST /oauth/revoke?app_id=${first-app.id}&user=6ZG094fgnjNf02EK
      Then the response status is 200
      When I send GET /oauth/resource with headers:
        | Authorization | Bearer ${first-user-a} |
      Then the response status is 401
      When I send GET /oauth/resource with headers:
        | Authorization | Bearer ${first-user-b} |
      Then the response status is 200
      When I send GET /oauth/resource with headers:
        | Authorization | Bearer ${second-user-a} |
      Then the response status is 200

    # Apigee: reference/policies/revoke-oauth-v2-policy#appidelement
    # Apigee: reference/policies/revoke-oauth-v2-policy#enduseridelement
    Scenario: Without a variable or a value the ids are read from the form parameters app_id and enduser_id
      Given this policy XML:
        """
        <RevokeOAuthV2 name="Revoke">
          <AppId></AppId>
          <EndUserId></EndUserId>
        </RevokeOAuthV2>
        """
      And the inline bundle is deployed to "test"
      When I send POST /oauth/revoke with body:
        """
        app_id=${first-app.id}&enduser_id=other-user
        """
      Then the response status is 200
      When I send GET /oauth/resource with headers:
        | Authorization | Bearer ${first-user-b} |
      Then the response status is 401
      When I send GET /oauth/resource with headers:
        | Authorization | Bearer ${first-user-a} |
      Then the response status is 200

    # Apigee: reference/policies/revoke-oauth-v2-policy#cascadeelement
    Scenario: Without Cascade the refresh token is unchanged
      When I send POST /oauth/revoke?app_id=${first-app.id}
      Given the request body is:
        """
        grant_type=refresh_token&refresh_token=${first-refresh}
        """
      When I send POST /oauth/refresh with headers:
        | Authorization | Basic ${first-app.basic} |
      Then the response status is 200

    # Apigee: reference/policies/revoke-oauth-v2-policy#cascadeelement
    Scenario: With Cascade the refresh token is revoked with the access token
      Given this policy XML:
        """
        <RevokeOAuthV2 name="Revoke">
          <AppId ref="request.queryparam.app_id"></AppId>
          <Cascade>true</Cascade>
        </RevokeOAuthV2>
        """
      And the inline bundle is deployed to "test"
      When I send POST /oauth/revoke?app_id=${first-app.id}
      Given the request body is:
        """
        grant_type=refresh_token&refresh_token=${first-refresh}
        """
      When I send POST /oauth/refresh with headers:
        | Authorization | Basic ${first-app.basic} |
      Then the response status is 400
      And the response JSON at "Error" is "Invalid Refresh Token"

    # Apigee: reference/policies/revoke-oauth-v2-policy#revoke-before-timestamp
    # Apigee: reference/policies/revoke-oauth-v2-policy#revokebeforetimestampelement
    Scenario: With RevokeBeforeTimestamp only tokens issued before that time are revoked
      Given this policy XML:
        """
        <RevokeOAuthV2 name="Revoke">
          <AppId ref="request.queryparam.app_id"></AppId>
          <RevokeBeforeTimestamp ref="request.queryparam.revoke_since_timestamp"></RevokeBeforeTimestamp>
        </RevokeOAuthV2>
        """
      And the inline bundle is deployed to "test"
      And the clock advances 5 minutes
      When I send POST /oauth/token with headers:
        | Authorization | Basic ${first-app.basic} |
      Then the response JSON at "access_token" is kept as "later"
      When I send POST /oauth/revoke?app_id=${first-app.id}&revoke_since_timestamp=${issued}
      Then the response status is 200
      When I send GET /oauth/resource with headers:
        | Authorization | Bearer ${first-user-a} |
      Then the response status is 401
      When I send GET /oauth/resource with headers:
        | Authorization | Bearer ${later} |
      Then the response status is 200

  Rule: Faults

    # Apigee: reference/policies/revoke-oauth-v2-policy#runtime-errors
    Scenario Outline: A timestamp that is <problem> raises <fault>
      Given a RevokeOAuthV2 policy "Revoke" holding "<config>"
      And the inline bundle is deployed to "test"
      When I send POST /oauth/revoke
      Then the response status is 500
      And the fault code is "steps.oauth.v2.<fault>"

      Examples:
        | problem       | fault                  | config                                                                                     |
        | in the future | InvalidFutureTimestamp | <AppId>some-app</AppId><RevokeBeforeTimestamp>4102444800000</RevokeBeforeTimestamp>        |
        | before 2014   | InvalidEarlyTimestamp  | <AppId>some-app</AppId><RevokeBeforeTimestamp>1356998400000</RevokeBeforeTimestamp>        |
        | not a number  | InvalidTimestamp       | <AppId>some-app</AppId><RevokeBeforeTimestamp>yesterday</RevokeBeforeTimestamp>            |

    # Apigee: reference/policies/revoke-oauth-v2-policy#runtime-errors
    Scenario: Without an app id and an end user id the policy raises EmptyAppAndEndUserId
      Given the inline bundle is deployed to "test"
      When I send POST /oauth/revoke
      Then the response status is 500
      And the fault code is "steps.oauth.v2.EmptyAppAndEndUserId"

    # Apigee: reference/policies/revoke-oauth-v2-policy#example-error-response
    Scenario: A timestamp in the future gets the documented error response
      Given this policy XML:
        """
        <RevokeOAuthV2 name="Revoke">
          <AppId>some-app</AppId>
          <RevokeBeforeTimestamp>4102444800000</RevokeBeforeTimestamp>
        </RevokeOAuthV2>
        """
      And the inline bundle is deployed to "test"
      When I send POST /oauth/revoke
      Then the fault string is "Timestamp is in the future."
