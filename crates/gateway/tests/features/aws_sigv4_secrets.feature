@gateway-only
Feature: AWS credentials do not leak
  The secret access key and the session token a target signs with are read
  from an encrypted key value map into `private.` variables. Neither (nor
  the `Authorization` header sent to AWS) appears in the access log, the
  analytics records, a debug session's transactions or the client's
  response, after a signed call, a call the backend refuses, and a call
  that faults before it is made. The checks never print what they found.

  Scenario: The secret key and the session token appear in no log, trace or response
    Given the gateway writes its access log beside its analytics records
    And the clock is set to "2015-08-30 12:36:00"
    When I call the management API POST /environments/test/keyvaluemaps with body:
      """
      {"name": "aws-credentials", "encrypted": true}
      """
    And I call the management API POST /environments/test/keyvaluemaps/aws-credentials/entries with body:
      """
      {"name": "access_key_id", "value": "AKIDEXAMPLE"}
      """
    And I call the management API POST /environments/test/keyvaluemaps/aws-credentials/entries with body:
      """
      {"name": "secret_access_key", "value": "wJalrXUtnFEMI/K7MDENG+bPxRfiCYEXAMPLEKEY"}
      """
    And I call the management API POST /environments/test/keyvaluemaps/aws-credentials/entries with body:
      """
      {"name": "session_token", "value": "6e86291e8372ff2a2260956d9b8aae1d763fbf315fa00fa31553b73ebf194267"}
      """
    Given this policy XML:
      """
      <KeyValueMapOperations name="KVM-AWS" mapIdentifier="aws-credentials">
        <Scope>environment</Scope>
        <Get assignTo="private.aws.key_id"><Key><Parameter>access_key_id</Parameter></Key></Get>
        <Get assignTo="private.aws.secret"><Key><Parameter>secret_access_key</Parameter></Key></Get>
        <Get assignTo="private.aws.token"><Key><Parameter>session_token</Parameter></Key></Get>
      </KeyValueMapOperations>
      """
    And this policy XML:
      """
      <AssignMessage name="AM-Drop-Key">
        <AssignVariable>
          <Name>private.aws.key_id</Name>
          <Value></Value>
        </AssignVariable>
      </AssignMessage>
      """
    And a proxy "sig" with base path "/sig" that runs "" on the request
    And this proxy endpoint XML:
      """
      <ProxyEndpoint name="default">
        <PreFlow name="PreFlow">
          <Request>
            <Step><Name>KVM-AWS</Name></Step>
            <Step><Name>AM-Drop-Key</Name><Condition>request.header.drop = "key"</Condition></Step>
          </Request>
        </PreFlow>
        <HTTPProxyConnection><BasePath>/sig</BasePath></HTTPProxyConnection>
        <RouteRule name="default"><TargetEndpoint>default</TargetEndpoint></RouteRule>
      </ProxyEndpoint>
      """
    And this target endpoint XML:
      """
      <TargetEndpoint name="default">
        <HTTPTargetConnection>
          <URL>https://lambda.us-east-1.amazonaws.com/2015-03-31/functions/orders/invocations</URL>
          <Authentication>
            <AwsSigV4>
              <Region>us-east-1</Region>
              <Service>lambda</Service>
              <AccessKeyId ref="private.aws.key_id"/>
              <SecretAccessKey ref="private.aws.secret"/>
              <SessionToken ref="private.aws.token"/>
            </AwsSigV4>
          </Authentication>
        </HTTPTargetConnection>
      </TargetEndpoint>
      """
    And the inline bundle is deployed to "test"
    When I call the management API POST /environments/test/apis/sig/revisions/1/debugsessions with body:
      """
      {"name": "leak-check"}
      """
    And I send POST /sig with body:
      """
      {"id": 1}
      """
    Then the response status is 200
    And the backend received a request with header "X-Amz-Security-Token" equal to "6e86291e8372ff2a2260956d9b8aae1d763fbf315fa00fa31553b73ebf194267"
    And the response body does not contain "K7MDENG+bPxRfiCY"
    And the response body does not contain "6e86291e8372ff2a2260956d9b8aae1d763fbf315fa00fa31553b73ebf194267"
    Given the backend responds with status 403 and the body:
      """
      {"message": "The request signature we calculated does not match the signature you provided."}
      """
    When I send POST /sig with body:
      """
      {"id": 2}
      """
    Then the response status is 403
    And the response body does not contain "K7MDENG+bPxRfiCY"
    And the response body does not contain "6e86291e8372ff2a2260956d9b8aae1d763fbf315fa00fa31553b73ebf194267"
    When I send POST /sig with headers:
      | drop | key |
    Then the response status is 500
    And the fault code is "messaging.adaptors.http.flow.AwsSigV4CredentialsMissing"
    And the response body does not contain "K7MDENG+bPxRfiCY"
    And the response body does not contain "6e86291e8372ff2a2260956d9b8aae1d763fbf315fa00fa31553b73ebf194267"
    And the backend received 2 requests
    And the gateway logged 6 lines
    And nothing the gateway logged contains "wJalrXUtnFEMI/K7MDENG+bPxRfiCYEXAMPLEKEY"
    And nothing the gateway logged contains "K7MDENG+bPxRfiCY"
    And nothing the gateway logged contains "6e86291e8372ff2a2260956d9b8aae1d763fbf315fa00fa31553b73ebf194267"
    And nothing the gateway logged contains "AWS4-HMAC-SHA256"
    And the debug session "leak-check" of "sig" recorded 3 transactions, none containing "K7MDENG+bPxRfiCY"
    And the debug session "leak-check" of "sig" recorded 3 transactions, none containing "6e86291e8372ff2a2260956d9b8aae1d763fbf315fa00fa31553b73ebf194267"
    And the debug session "leak-check" of "sig" recorded 3 transactions, none containing "AWS4-HMAC-SHA256"
