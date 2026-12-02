@gateway-only
Feature: A ServiceCallout signs its call with AWS Signature Version 4
  The same gateway-only `<Authentication><AwsSigV4>` as a target endpoint's,
  in the ServiceCallout's `<HTTPTargetConnection>`: the request message is
  built first, then signed as it is sent. The expected signature was
  computed apart from the gateway with AWS's documented example keys, the
  clock at 2015-08-30 12:36:00 UTC.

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
    And this policy XML:
      """
      <ServiceCallout name="SC-Events">
        <Request>
          <Set>
            <Verb>POST</Verb>
            <Headers>
              <Header name="X-Amz-Target">AWSEvents.PutEvents</Header>
            </Headers>
            <Payload contentType="application/x-amz-json-1.1">{"Entries":[]}</Payload>
          </Set>
        </Request>
        <Response>eventsResponse</Response>
        <HTTPTargetConnection>
          <URL>https://events.us-east-1.amazonaws.com/</URL>
          <Authentication>
            <AwsSigV4>
              <Region>us-east-1</Region>
              <Service>events</Service>
              <AccessKeyId ref="private.aws.key_id"/>
              <SecretAccessKey ref="private.aws.secret"/>
            </AwsSigV4>
          </Authentication>
        </HTTPTargetConnection>
      </ServiceCallout>
      """
    And this proxy endpoint XML:
      """
      <ProxyEndpoint name="default">
        <PreFlow name="PreFlow">
          <Request>
            <Step><Name>AM-Keys</Name><Condition>request.header.keys != "none"</Condition></Step>
            <Step><Name>SC-Events</Name></Step>
          </Request>
        </PreFlow>
        <HTTPProxyConnection><BasePath>/events</BasePath></HTTPProxyConnection>
        <RouteRule name="none"/>
      </ProxyEndpoint>
      """

  Scenario: The callout reaches the service signed, its own headers and body included
    Given the inline bundle is deployed to "test"
    When I send GET /events
    Then the response status is 200
    And the backend received 1 request
    And the backend received a request with header "Host" equal to "events.us-east-1.amazonaws.com"
    And the backend received a request with header "X-Amz-Content-Sha256" equal to "158f4f0cd891e57861672b82c4f199ec56260656b558ad15626be8e29a32e753"
    And the backend received a request with header "Authorization" equal to "AWS4-HMAC-SHA256 Credential=AKIDEXAMPLE/20150830/us-east-1/events/aws4_request, SignedHeaders=content-type;host;x-amz-content-sha256;x-amz-date;x-amz-target, Signature=39423e18263c0492421311019316594c918b8277fc988772063a8b939fa2e02f"

  Scenario: A missing credential is a fault and the service is not called
    Given the inline bundle is deployed to "test"
    When I send GET /events with headers:
      | keys | none |
    Then the response status is 500
    And the fault code is "steps.servicecallout.AwsSigV4CredentialsMissing"
    And the response body contains "the variable `private.aws.key_id` for <AccessKeyId> is missing or empty"
    And the backend received 0 requests

  Scenario: migrate-check lists the element as supported
    When I run migrate-check on the inline bundle
    Then the migration report lists "SC-Events" as "supported"
