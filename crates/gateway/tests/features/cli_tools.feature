# validate, migrate-check and convert are this gateway's own commands
# (docs/design/MIGRATION.md); Apigee has no counterpart.
@gateway-only
Feature: validate, migrate-check and convert agree with what a deployment does

  Rule: validate refuses what a deployment refuses

    Scenario: A policy the gateway cannot honour fails validate, as it fails a deployment
      Given this policy XML:
        """
        <MessageLogging name="ML-Cloud">
          <CloudLogging>
            <LogName>projects/p/logs/l</LogName>
            <Message contentType="text/plain">hello</Message>
          </CloudLogging>
        </MessageLogging>
        """
      And a proxy "cloudlog" with base path "/cloudlog" that runs "ML-Cloud" on the request
      When I run validate on the inline bundle
      Then the validate exit code is 1
      And validate prints the error "CloudLogging"
      When I deploy the inline bundle to "test"
      Then the deployment is refused
      And the deployment error mentions "CloudLogging"

    Scenario: A policy type the gateway does not have fails validate
      Given this policy XML:
        """
        <XSL name="XSL-Transform">
          <Source>response</Source>
          <ResourceURL>xsl://transform.xsl</ResourceURL>
        </XSL>
        """
      And a proxy "legacy" with base path "/legacy" that runs "XSL-Transform" on the request
      When I run validate on the inline bundle
      Then the validate exit code is 1
      And validate prints the error "XSL"

    Scenario: An element the gateway does not act on is a warning in validate and partial in migrate-check
      # PreciseAtSecondsLevel is an Apigee Edge Quota element nothing here reads.
      Given this policy XML:
        """
        <Quota name="Quota-1">
          <Allow count="100"/>
          <Interval>1</Interval>
          <TimeUnit>minute</TimeUnit>
          <PreciseAtSecondsLevel>true</PreciseAtSecondsLevel>
        </Quota>
        """
      And a proxy "orders" with base path "/orders" that runs "Quota-1" on the request
      When I run validate on the inline bundle
      Then the validate exit code is 0
      And validate prints the warning "Quota/PreciseAtSecondsLevel"
      When I run migrate-check on the inline bundle
      Then the migration report lists "Quota-1" as "partially supported"

    Scenario: A file the gateway does not load is a warning in validate and listed by migrate-check
      Given a proxy "plain" with base path "/plain" that runs "" on the request
      And the inline bundle file "integration-endpoints/default.xml":
        """
        <IntegrationEndpoint name="default"/>
        """
      When I run validate on the inline bundle
      Then the validate exit code is 0
      And validate prints the warning "integration-endpoints/default.xml"
      When I run migrate-check on the inline bundle
      Then the migration report lists "integration-endpoints/default.xml" as "unsupported"

    Scenario: A bundle the gateway runs in full passes validate without warnings
      When I run validate on "examples/security-sharedflow"
      Then the validate exit code is 0
      And validate prints no warning

  Rule: convert never leaves files of an earlier conversion behind

    Scenario: A non-empty output bundle directory is refused
      Given an output directory holding the file "apiproxy/policies/Old-Policy.xml"
      When I convert "examples/weatherapi" to yaml into the output directory
      Then the conversion is refused
      And the conversion error mentions "--force"
      And the output directory holds "apiproxy/policies/Old-Policy.xml"

    Scenario: With --force the output bundle directory is cleared first
      Given an output directory holding the file "apiproxy/policies/Old-Policy.xml"
      When I convert "examples/weatherapi" to yaml into the output directory with --force
      Then the output directory holds "apiproxy/policies/VA-VerifyKey.yaml"
      And the output directory does not hold "apiproxy/policies/Old-Policy.xml"

    Scenario: Converting twice into the same directory with --force leaves one format
      Given an output directory holding the file "notes.txt"
      When I convert "examples/weatherapi" to yaml into the output directory
      And I convert "examples/weatherapi" to xml into the output directory with --force
      Then the output directory holds "apiproxy/policies/VA-VerifyKey.xml"
      And the output directory does not hold "apiproxy/policies/VA-VerifyKey.yaml"
      And the output directory holds "notes.txt"

    Scenario: A bundle is never converted over itself
      Given an output directory holding a copy of "examples/weatherapi"
      When I convert the output directory to yaml into the output directory with --force
      Then the conversion is refused
      And the conversion error mentions "itself"
      And the output directory holds "apiproxy/policies/VA-VerifyKey.xml"
