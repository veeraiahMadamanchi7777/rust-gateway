@gateway-only
Feature: A target endpoint signs its call with AWS Signature Version 4
  `<Authentication><AwsSigV4>` in `<HTTPTargetConnection>` is this gateway's
  own addition (Apigee's `<Authentication>` holds Google tokens). The call is
  signed last, as it is sent: the backend receives `Authorization`,
  `X-Amz-Date`, `X-Amz-Content-Sha256` and, with a session token,
  `X-Amz-Security-Token`. The expected signatures were computed apart from
  the gateway, by the algorithm AWS's signing test suite checks, with AWS's
  documented example keys, the clock at 2015-08-30 12:36:00 UTC.

  Background:
    Given the clock is set to "2015-08-30 12:36:00"
    And this policy XML:
      """
      <AssignMessage name="AM-Keys">
        <AssignVariable>
          <Name>private.aws.key_id</Name>
          <Value>AKIDEXAMPLE</Value>
        </AssignVariable>
        <AssignVariable>
          <Name>private.aws.secret</Name>
          <Value>wJalrXUtnFEMI/K7MDENG+bPxRfiCYEXAMPLEKEY</Value>
        </AssignVariable>
      </AssignMessage>
      """
    And a proxy "sig" with base path "/sig" that runs "AM-Keys" on the request
    And the request header "Content-Type" is "application/json"

  Rule: The backend receives a signed request

    Scenario: The signature covers the method, path, host, content type, date and body hash
      Given this target endpoint XML:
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
              </AwsSigV4>
            </Authentication>
          </HTTPTargetConnection>
        </TargetEndpoint>
        """
      And the inline bundle is deployed to "test"
      When I send POST /sig with body:
        """
        {"id": 1}
        """
      Then the response status is 200
      And the backend received a request with header "Host" equal to "lambda.us-east-1.amazonaws.com"
      And the backend received a request with header "X-Amz-Date" equal to "20150830T123600Z"
      And the backend received a request with header "X-Amz-Content-Sha256" equal to "354aaef7a5f6ecbb2faee49fbe47a24e024cb62b3183b853a1ecc01e01920e49"
      And the backend received a request with header "Authorization" equal to "AWS4-HMAC-SHA256 Credential=AKIDEXAMPLE/20150830/us-east-1/lambda/aws4_request, SignedHeaders=content-type;host;x-amz-content-sha256;x-amz-date, Signature=51119ab6c19c4cedc0514df161f1c4ae374a19eb3a43ba8d6817690464add4b3"
      And the backend received a request without the header "X-Amz-Security-Token"

    Scenario: Another body gives another signature
      Given this target endpoint XML:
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
              </AwsSigV4>
            </Authentication>
          </HTTPTargetConnection>
        </TargetEndpoint>
        """
      And the inline bundle is deployed to "test"
      When I send POST /sig with body:
        """
        {"id": 2}
        """
      Then the backend received a request with header "X-Amz-Content-Sha256" equal to "828e18e69c0ec5399d6719841bd80996e1ec981d689fd0388b7eabc8897df836"
      And the backend received a request with header "Authorization" equal to "AWS4-HMAC-SHA256 Credential=AKIDEXAMPLE/20150830/us-east-1/lambda/aws4_request, SignedHeaders=content-type;host;x-amz-content-sha256;x-amz-date, Signature=18c8b283f2972625566b4411afaf6e0819fec322504dee636762047362de9c43"

    Scenario: A session token and a region from a variable are sent and signed
      Given this policy XML:
        """
        <AssignMessage name="AM-Token">
          <AssignVariable>
            <Name>private.aws.token</Name>
            <Value>6e86291e8372ff2a2260956d9b8aae1d763fbf315fa00fa31553b73ebf194267</Value>
          </AssignVariable>
          <AssignVariable>
            <Name>aws.region</Name>
            <Value>us-east-1</Value>
          </AssignVariable>
        </AssignMessage>
        """
      And a proxy "sig" with base path "/sig" that runs "AM-Keys, AM-Token" on the request
      And this target endpoint XML:
        """
        <TargetEndpoint name="default">
          <HTTPTargetConnection>
            <URL>https://lambda.us-east-1.amazonaws.com/2015-03-31/functions/orders/invocations</URL>
            <Authentication>
              <AwsSigV4>
                <Region ref="aws.region"/>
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
      When I send POST /sig with body:
        """
        {"id": 1}
        """
      Then the backend received a request with header "X-Amz-Security-Token" equal to "6e86291e8372ff2a2260956d9b8aae1d763fbf315fa00fa31553b73ebf194267"
      And the backend received a request with header "Authorization" equal to "AWS4-HMAC-SHA256 Credential=AKIDEXAMPLE/20150830/us-east-1/lambda/aws4_request, SignedHeaders=content-type;host;x-amz-content-sha256;x-amz-date;x-amz-security-token, Signature=f5f581e4fde36e7b17e1dd9b6ff29a8ef85dcd19636edbc525ca8816e8ee0fb7"

    # The scenario runner sets AWS's example keys and token as the process's
    # AWS_ACCESS_KEY_ID, AWS_SECRET_ACCESS_KEY and AWS_SESSION_TOKEN.
    Scenario: Credentials from the process environment
      Given this target endpoint XML:
        """
        <TargetEndpoint name="default">
          <HTTPTargetConnection>
            <URL>https://lambda.eu-west-1.amazonaws.com/2015-03-31/functions/orders/invocations</URL>
            <Authentication>
              <AwsSigV4>
                <Region>eu-west-1</Region>
                <Service>lambda</Service>
                <Credentials source="environment"/>
              </AwsSigV4>
            </Authentication>
          </HTTPTargetConnection>
        </TargetEndpoint>
        """
      And the inline bundle is deployed to "test"
      When I send POST /sig with body:
        """
        {"id": 1}
        """
      Then the backend received a request with header "X-Amz-Security-Token" equal to "6e86291e8372ff2a2260956d9b8aae1d763fbf315fa00fa31553b73ebf194267"
      And the backend received a request with header "Authorization" equal to "AWS4-HMAC-SHA256 Credential=AKIDEXAMPLE/20150830/eu-west-1/lambda/aws4_request, SignedHeaders=content-type;host;x-amz-content-sha256;x-amz-date;x-amz-security-token, Signature=32cee031259b6d549dfb8a6e8bfae4421d5a0ee86df46e99cd48c132706ed3f9"

    Scenario: Behind a load balancer each attempt is signed for its own host
      When I call the management API POST /environments/test/targetservers with body:
        """
        {"name": "down", "host": "127.0.0.1", "port": 1, "isEnabled": true}
        """
      And I call the management API POST /environments/test/targetservers with body:
        """
        {"name": "orders", "host": "orders.example.com", "port": 80, "isEnabled": true}
        """
      Given this target endpoint XML:
        """
        <TargetEndpoint name="default">
          <HTTPTargetConnection>
            <LoadBalancer>
              <Server name="down"/>
              <Server name="orders"/>
            </LoadBalancer>
            <Path>/2015-03-31/functions/orders/invocations</Path>
            <Authentication>
              <AwsSigV4>
                <Region>us-east-1</Region>
                <Service>lambda</Service>
                <AccessKeyId ref="private.aws.key_id"/>
                <SecretAccessKey ref="private.aws.secret"/>
              </AwsSigV4>
            </Authentication>
          </HTTPTargetConnection>
        </TargetEndpoint>
        """
      And the inline bundle is deployed to "test"
      When I send POST /sig with body:
        """
        {"id": 1}
        """
      Then the response status is 200
      And the gateway called the URL "http://127.0.0.1:1/2015-03-31/functions/orders/invocations"
      And the backend received a request with header "Host" equal to "orders.example.com"
      And the backend received a request with header "Authorization" equal to "AWS4-HMAC-SHA256 Credential=AKIDEXAMPLE/20150830/us-east-1/lambda/aws4_request, SignedHeaders=content-type;host;x-amz-content-sha256;x-amz-date, Signature=252c02b7ff3f1a9b363e3efbbe5ee66e04bd3dfb945d77ade71c295b3d5df2bf"

    Scenario: Without the element nothing is added
      Given this target endpoint XML:
        """
        <TargetEndpoint name="default">
          <HTTPTargetConnection>
            <URL>https://lambda.us-east-1.amazonaws.com/2015-03-31/functions/orders/invocations</URL>
          </HTTPTargetConnection>
        </TargetEndpoint>
        """
      And the inline bundle is deployed to "test"
      When I send POST /sig with body:
        """
        {"id": 1}
        """
      Then the response status is 200
      And the backend received a request without the header "Authorization"
      And the backend received a request without the header "X-Amz-Date"
      And the backend received a request without the header "X-Amz-Content-Sha256"

  Rule: Missing credentials fail the call before it is made

    Scenario: A credential variable that is not set is a fault and the backend is not called
      Given a proxy "sig" with base path "/sig" that runs "" on the request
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
              </AwsSigV4>
            </Authentication>
          </HTTPTargetConnection>
        </TargetEndpoint>
        """
      And the inline bundle is deployed to "test"
      When I send POST /sig with body:
        """
        {"id": 1}
        """
      Then the response status is 500
      And the fault code is "messaging.adaptors.http.flow.AwsSigV4CredentialsMissing"
      And the response body contains "the variable `private.aws.key_id` for <AccessKeyId> is missing or empty"
      And the backend received 0 requests

  Rule: What deployment and migrate-check say

    Scenario: The element is supported in full
      Given this target endpoint XML:
        """
        <TargetEndpoint name="default">
          <HTTPTargetConnection>
            <URL>https://lambda.us-east-1.amazonaws.com/2015-03-31/functions/orders/invocations</URL>
            <Authentication>
              <AwsSigV4>
                <Region ref="aws.region"/>
                <Service>lambda</Service>
                <AccessKeyId ref="private.aws.key_id"/>
                <SecretAccessKey ref="private.aws.secret"/>
                <SessionToken ref="private.aws.token"/>
              </AwsSigV4>
            </Authentication>
          </HTTPTargetConnection>
        </TargetEndpoint>
        """
      When I run migrate-check on the inline bundle
      Then the migration report lists "targets/default.xml" as "supported"

    Scenario: Credentials from the environment are supported in full
      Given this target endpoint XML:
        """
        <TargetEndpoint name="default">
          <HTTPTargetConnection>
            <URL>https://lambda.us-east-1.amazonaws.com/2015-03-31/functions/orders/invocations</URL>
            <Authentication>
              <AwsSigV4>
                <Region>us-east-1</Region>
                <Service>lambda</Service>
                <Credentials source="environment"/>
              </AwsSigV4>
            </Authentication>
          </HTTPTargetConnection>
        </TargetEndpoint>
        """
      When I run migrate-check on the inline bundle
      Then the migration report lists "targets/default.xml" as "supported"

    Scenario: Google authentication on a target endpoint is refused by name
      Given this target endpoint XML:
        """
        <TargetEndpoint name="default">
          <HTTPTargetConnection>
            <Authentication>
              <GoogleAccessToken>
                <Scopes>
                  <Scope>https://www.googleapis.com/auth/cloud-platform</Scope>
                </Scopes>
              </GoogleAccessToken>
            </Authentication>
            <URL>https://secretmanager.googleapis.com/v1/projects/p/secrets/s</URL>
          </HTTPTargetConnection>
        </TargetEndpoint>
        """
      When I deploy the inline bundle to "test"
      Then the deployment is refused
      And the deployment error mentions "GoogleAccessToken"
      When I run migrate-check on the inline bundle
      Then the migration report lists "targets/default.xml" as "unsupported"
      And the migration report mentions "GoogleAccessToken"

    Scenario: A streamed request body cannot be signed and the deployment is refused
      Given this target endpoint XML:
        """
        <TargetEndpoint name="default">
          <HTTPTargetConnection>
            <URL>https://lambda.us-east-1.amazonaws.com/2015-03-31/functions/orders/invocations</URL>
            <Authentication>
              <AwsSigV4>
                <Region>us-east-1</Region>
                <Service>lambda</Service>
                <Credentials source="environment"/>
              </AwsSigV4>
            </Authentication>
            <Properties>
              <Property name="request.streaming.enabled">true</Property>
            </Properties>
          </HTTPTargetConnection>
        </TargetEndpoint>
        """
      When I deploy the inline bundle to "test"
      Then the deployment is refused
      And the deployment error mentions "request.streaming.enabled"

    Scenario: AwsSigV4 without its region is refused
      Given this target endpoint XML:
        """
        <TargetEndpoint name="default">
          <HTTPTargetConnection>
            <URL>https://lambda.us-east-1.amazonaws.com/2015-03-31/functions/orders/invocations</URL>
            <Authentication>
              <AwsSigV4>
                <Service>lambda</Service>
                <Credentials source="environment"/>
              </AwsSigV4>
            </Authentication>
          </HTTPTargetConnection>
        </TargetEndpoint>
        """
      When I deploy the inline bundle to "test"
      Then the deployment is refused
      And the deployment error mentions "<Region> is required"
