Feature: MessageLogging sends log messages to syslog
  Every expected value is taken from the MessageLogging policy reference.
  A syslog server of the scenario stands in for the one the bundle names:
  `<Host>` and `<Port>` point at it, everything else is as on the page.

  Rule: The syslog message and its format

    # Apigee: reference/policies/message-logging-policy#samples
    # The Syslog sample: TCP, FormatMessage true, logLevel ALERT and
    # "The format of timestamps will be similar to 230704-13:42:17.376".
    Scenario: The documented Syslog sample logs the organization, proxy, environment and a query parameter
      Given a syslog server listening on TCP
      And this policy XML:
        """
        <MessageLogging name="LogToSyslog">
          <Syslog>
            <Message>[3f509b58 tag="{organization.name}.{apiproxy.name}.{environment.name}"] Weather request for WOEID {request.queryparam.w}.</Message>
            <Host>127.0.0.1</Host>
            <Port>${syslog.port}</Port>
            <Protocol>TCP</Protocol>
            <FormatMessage>true</FormatMessage>
            <DateFormat>yyMMdd-HH:mm:ss.SSS</DateFormat>
          </Syslog>
          <logLevel>ALERT</logLevel>
        </MessageLogging>
        """
      And a proxy "weather" with base path "/weather" that runs "LogToSyslog" on the request
      And the inline bundle is deployed to "test"
      When I send GET /weather?w=12797282
      Then the response status is 200
      And the syslog server receives a line matching:
        """
        ^<\d+>1 \d{6}-\d\d:\d\d:\d\d\.\d{3} \S+ Apigee - - - \[3f509b58 tag="acme\.weather\.test"\] Weather request for WOEID 12797282\.$
        """

    # Apigee: reference/policies/message-logging-policy#syslog
    # Protocol: "TCP or UDP (default)". FormatMessage: "true or false
    # (default)"; with false "the log message still includes the priority
    # score and the date". DateFormat: "By default, Apigee uses
    # yyyy-MM-dd'T'HH:mm:ss.SSSZ". logLevel: "INFO (default)", whose
    # priority score in the page's example is <14>.
    @assumed
    # Assumed: the page does not show the unformatted layout; the priority
    # score is followed directly by the date, a space and the message.
    Scenario: By default the message goes over UDP with the priority score and the date in front
      Given a syslog server listening on UDP
      And this policy XML:
        """
        <MessageLogging continueOnError="false" enabled="true" name="Message-Logging-1">
            <DisplayName>Message Logging-1</DisplayName>
            <Syslog>
                <Message>Some message for syslog</Message>
                <Host>localhost</Host>
                <Port>${syslog.port}</Port>
            </Syslog>
        </MessageLogging>
        """
      And a proxy "weather" with base path "/weather" that runs "Message-Logging-1" on the request
      And the inline bundle is deployed to "test"
      When I send GET /weather
      Then the response status is 200
      And the syslog server receives a line matching:
        """
        ^<14>\d{4}-\d\d-\d\dT\d\d:\d\d:\d\d\.\d{3}\+0000 Some message for syslog$
        """

    # Apigee: reference/policies/message-logging-policy#syslog
    # FormatMessage true, the page's example of the fixed format:
    # "<14>1 2023-03-20T09:24:39.039+0000 e49cd3a9-4cf6-48a7-abb9-7ftfe4d97d00
    # Apigee - - - Message starts here": priority score, syslog version 1,
    # date with a UTC offset, message processor UUID, "Apigee - - - ".
    Scenario: FormatMessage true puts the fixed Apigee prefix in front of the message
      Given a syslog server listening on UDP
      And this policy XML:
        """
        <MessageLogging name="Message-Logging-1">
          <Syslog>
            <Message>Message starts here</Message>
            <Host>127.0.0.1</Host>
            <Port>${syslog.port}</Port>
            <FormatMessage>true</FormatMessage>
          </Syslog>
        </MessageLogging>
        """
      And a proxy "weather" with base path "/weather" that runs "Message-Logging-1" on the request
      And the inline bundle is deployed to "test"
      When I send GET /weather
      Then the syslog server receives a line matching:
        """
        ^<14>1 \d{4}-\d\d-\d\dT\d\d:\d\d:\d\d\.\d{3}\+0000 [0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12} Apigee - - - Message starts here$
        """

    # Apigee: reference/policies/message-logging-policy#syslog
    # PayloadOnly: "contain only the body of the syslog message, without the
    # prepended characters" and "setting <PayloadOnly>true</PayloadOnly>
    # overrides the setting of FormatMessage".
    Scenario: PayloadOnly true sends only the message, even with FormatMessage true
      Given a syslog server listening on TCP
      And this policy XML:
        """
        <MessageLogging name="Message-Logging-1">
          <Syslog>
            <Message>only the body</Message>
            <Host>127.0.0.1</Host>
            <Port>${syslog.port}</Port>
            <Protocol>TCP</Protocol>
            <FormatMessage>true</FormatMessage>
            <PayloadOnly>true</PayloadOnly>
          </Syslog>
        </MessageLogging>
        """
      And a proxy "weather" with base path "/weather" that runs "Message-Logging-1" on the request
      And the inline bundle is deployed to "test"
      When I send GET /weather
      Then the syslog server receives the line:
        """
        only the body
        """

    # Apigee: reference/policies/message-logging-policy#loglevel
    # "Valid values for the <logLevel> element are: INFO (default), ALERT,
    # WARN, ERROR ... your <logLevel> setting affects the calculated priority
    # score (the number inside the angle brackets)".
    @assumed
    # Assumed: the page gives a number only for INFO (<14>). The others use
    # the same facility (user, 1) with the syslog severities alert (1),
    # error (3) and warning (4): 9, 11 and 12.
    Scenario: logLevel changes the priority score
      Given a syslog server listening on TCP
      And this policy XML:
        """
        <MessageLogging name="ML-Alert">
          <Syslog>
            <Message>level alert</Message>
            <Host>127.0.0.1</Host>
            <Port>${syslog.port}</Port>
            <Protocol>TCP</Protocol>
            <FormatMessage>true</FormatMessage>
          </Syslog>
          <logLevel>ALERT</logLevel>
        </MessageLogging>
        """
      And this policy XML:
        """
        <MessageLogging name="ML-Error">
          <Syslog>
            <Message>level error</Message>
            <Host>127.0.0.1</Host>
            <Port>${syslog.port}</Port>
            <Protocol>TCP</Protocol>
            <FormatMessage>true</FormatMessage>
          </Syslog>
          <logLevel>ERROR</logLevel>
        </MessageLogging>
        """
      And this policy XML:
        """
        <MessageLogging name="ML-Warn">
          <Syslog>
            <Message>level warn</Message>
            <Host>127.0.0.1</Host>
            <Port>${syslog.port}</Port>
            <Protocol>TCP</Protocol>
            <FormatMessage>true</FormatMessage>
          </Syslog>
          <logLevel>WARN</logLevel>
        </MessageLogging>
        """
      And a proxy "weather" with base path "/weather" that runs "ML-Alert, ML-Error, ML-Warn" on the request
      And the inline bundle is deployed to "test"
      When I send GET /weather
      Then the syslog server receives a line matching:
        """
        ^<9>1 .* Apigee - - - level alert$
        """
      And the syslog server receives a line matching:
        """
        ^<11>1 .* Apigee - - - level error$
        """
      And the syslog server receives a line matching:
        """
        ^<12>1 .* Apigee - - - level warn$
        """

  Rule: Variables in the message

    # Apigee: reference/policies/message-logging-policy#default-values-for-variables-in-message-template
    Scenario: A variable in the message can carry its own default value
      Given a syslog server listening on UDP
      And this policy XML:
        """
        <MessageLogging name="Message-Logging-1">
          <Syslog>
            <Message>This is a test message. id = {request.header.id:unknown}</Message>
            <Host>127.0.0.1</Host>
            <Port>${syslog.port}</Port>
            <PayloadOnly>true</PayloadOnly>
          </Syslog>
        </MessageLogging>
        """
      And a proxy "weather" with base path "/weather" that runs "Message-Logging-1" on the request
      And the inline bundle is deployed to "test"
      When I send GET /weather
      Then the syslog server receives the line:
        """
        This is a test message. id = unknown
        """

    # Apigee: reference/policies/message-logging-policy#default-values-for-variables-in-message-template
    Scenario: defaultVariableValue stands in for every unresolved variable
      Given a syslog server listening on UDP
      And this policy XML:
        """
        <MessageLogging name="Message-Logging-1">
          <Syslog>
            <Message defaultVariableValue="unknown">This is a test message. id = {request.header.id} w = {request.queryparam.w}</Message>
            <Host>127.0.0.1</Host>
            <Port>${syslog.port}</Port>
            <PayloadOnly>true</PayloadOnly>
          </Syslog>
        </MessageLogging>
        """
      And a proxy "weather" with base path "/weather" that runs "Message-Logging-1" on the request
      And the inline bundle is deployed to "test"
      When I send GET /weather?w=7
      Then the syslog server receives the line:
        """
        This is a test message. id = unknown w = 7
        """

  Rule: Syslog over TLS

    # Apigee: reference/policies/message-logging-policy#samples
    # The "Syslog over TLS/SSL" sample.
    Scenario: The documented TLS sample sends the message over TLS
      Given a syslog server listening on TLS
      And this policy XML:
        """
        <MessageLogging name="LogToSyslog">
          <Syslog>
            <Message>[3f509b58 tag="{organization.name}.{apiproxy.name}.{environment.name}"] Weather request for WOEID {request.queryparam.w}.</Message>
            <Host>localhost</Host>
            <Port>${syslog.port}</Port>
            <Protocol>TCP</Protocol>
            <FormatMessage>true</FormatMessage>
            <SSLInfo>
                <Enabled>true</Enabled>
            </SSLInfo>
          </Syslog>
          <logLevel>WARN</logLevel>
        </MessageLogging>
        """
      And a proxy "weather" with base path "/weather" that runs "LogToSyslog" on the request
      And the inline bundle is deployed to "test"
      When I send GET /weather?w=12797282
      Then the response status is 200
      And the syslog server receives a line matching:
        """
        ^<12>1 \S+ \S+ Apigee - - - \[3f509b58 tag="acme\.weather\.test"\] Weather request for WOEID 12797282\.$
        """

    # Apigee: reference/policies/message-logging-policy#syslog
    # SSLInfo: "If you don't include this element or leave it empty, the
    # default value is false (no TLS/SSL)."
    Scenario: An empty SSLInfo element means no TLS
      Given a syslog server listening on TCP
      And this policy XML:
        """
        <MessageLogging name="Message-Logging-1">
          <Syslog>
            <Message>in the clear</Message>
            <Host>127.0.0.1</Host>
            <Port>${syslog.port}</Port>
            <Protocol>TCP</Protocol>
            <PayloadOnly>true</PayloadOnly>
            <SSLInfo/>
          </Syslog>
        </MessageLogging>
        """
      And a proxy "weather" with base path "/weather" that runs "Message-Logging-1" on the request
      And the inline bundle is deployed to "test"
      When I send GET /weather
      Then the syslog server receives the line:
        """
        in the clear
        """

    # Apigee: reference/policies/message-logging-policy#deployment-errors
    # InvalidProtocol: "For sending syslog messages over TLS/SSL, only TCP is
    # supported."
    Scenario: InvalidProtocol: TLS over UDP is refused
      Given this policy XML:
        """
        <MessageLogging name="Message-Logging-1">
          <Syslog>
            <Message>hello</Message>
            <Host>logs-01.loggly.com</Host>
            <Port>6514</Port>
            <Protocol>UDP</Protocol>
            <SSLInfo>
                <Enabled>true</Enabled>
            </SSLInfo>
          </Syslog>
        </MessageLogging>
        """
      And a proxy "weather" with base path "/weather" that runs "Message-Logging-1" on the request
      When I deploy the inline bundle to "test"
      Then the deployment is refused
      And the deployment error mentions "InvalidProtocol"

  Rule: Logging never fails or delays the call

    # Apigee: reference/policies/message-logging-policy#usage-notes
    # "Proxy calls succeed when logging fails ... the API proxy will continue
    # successful execution even if message logging ultimately fails (for
    # example, if there's a connection failure to the destination)."
    Scenario: A syslog server that cannot be reached does not fail the call
      Given this policy XML:
        """
        <MessageLogging name="Message-Logging-1">
          <Syslog>
            <Message>nobody is listening</Message>
            <Host>127.0.0.1</Host>
            <Port>1</Port>
            <Protocol>TCP</Protocol>
          </Syslog>
        </MessageLogging>
        """
      And a proxy "weather" with base path "/weather" that runs "Message-Logging-1" on the request
      And the inline bundle is deployed to "test"
      When I send GET /weather 3 times
      Then the response statuses were "200, 200, 200"

    # Apigee: reference/policies/message-logging-policy#usage-notes
    # "Apigee logs messages asynchronously: the response is returned while
    # the logs are still being written."
    Scenario: The response does not wait for a syslog server that is slow to take the message
      Given a syslog server listening on TCP that waits 1500 ms before reading
      And this policy XML:
        """
        <MessageLogging name="Message-Logging-1">
          <Syslog>
            <Message>written after the response</Message>
            <Host>127.0.0.1</Host>
            <Port>${syslog.port}</Port>
            <Protocol>TCP</Protocol>
            <PayloadOnly>true</PayloadOnly>
          </Syslog>
        </MessageLogging>
        """
      And a proxy "weather" with base path "/weather" that runs "Message-Logging-1" on the request
      And the inline bundle is deployed to "test"
      When I send GET /weather
      Then the response status is 200
      And the syslog server has received 0 lines
      And the syslog server receives the line:
        """
        written after the response
        """

    # Apigee: reference/policies/message-logging-policy#usage-notes
    # PostClientFlow "executes after the response is sent to the requesting
    # client"; "use the message variable" for response information.
    Scenario: A MessageLogging policy in the PostClientFlow logs the response status
      Given a syslog server listening on UDP
      And this policy XML:
        """
        <MessageLogging name="Message-Logging-1">
          <Syslog>
            <Message>status {message.status.code} for {request.verb}</Message>
            <Host>127.0.0.1</Host>
            <Port>${syslog.port}</Port>
            <PayloadOnly>true</PayloadOnly>
          </Syslog>
        </MessageLogging>
        """
      And this proxy endpoint XML:
        """
        <ProxyEndpoint name="default">
          <PostClientFlow>
            <Response>
              <Step>
                <Name>Message-Logging-1</Name>
              </Step>
            </Response>
          </PostClientFlow>
          <HTTPProxyConnection>
            <BasePath>/weather</BasePath>
          </HTTPProxyConnection>
          <RouteRule name="default">
            <TargetEndpoint>default</TargetEndpoint>
          </RouteRule>
        </ProxyEndpoint>
        """
      And this target endpoint XML:
        """
        <TargetEndpoint name="default">
          <HTTPTargetConnection>
            <URL>http://backend.example.com</URL>
          </HTTPTargetConnection>
        </TargetEndpoint>
        """
      And the inline bundle is deployed to "test"
      And the backend responds with status 201
      When I send GET /weather
      Then the response status is 201
      And the syslog server receives the line:
        """
        status 201 for GET
        """

  Rule: Errors

    # Apigee: reference/policies/message-logging-policy#runtime-errors
    # steps.messagelogging.InvalidJsonMessage, 500: "the contentType
    # attributes value has been chosen as application/json but the actual
    # message value is not a valid JSON string".
    # Apigee: reference/policies/message-logging-policy#fault-variables
    Scenario: A JSON message that is not valid JSON raises InvalidJsonMessage
      Given a syslog server listening on UDP
      And this policy XML:
        """
        <MessageLogging name="ML-LogMessages">
          <Syslog>
            <Message contentType="application/json">{"{message.queryparam.key}": {message.queryparam.value}</Message>
            <Host>127.0.0.1</Host>
            <Port>${syslog.port}</Port>
          </Syslog>
        </MessageLogging>
        """
      And a proxy "weather" with base path "/weather" that runs "ML-LogMessages" on the request
      And the inline bundle is deployed to "test"
      When I send GET /weather?key=fruit&value=apple
      Then the response status is 500
      And the fault code is "steps.messagelogging.InvalidJsonMessage"

    # Apigee: reference/policies/message-logging-policy#samples
    # "when someone calls the proxy with the values message.queryparam.key =
    # "fruit" and message.queryparam.value = "apple", the resulting log entry
    # would be {"fruit": "apple"}" (the sample is CloudLogging's; the message
    # template is the same for Syslog).
    Scenario: A JSON message template is filled in from the query parameters
      Given a syslog server listening on UDP
      And this policy XML:
        """
        <MessageLogging name="ML-LogMessages">
          <Syslog>
            <Message contentType="application/json">{"{message.queryparam.key}": "{message.queryparam.value}"}</Message>
            <Host>127.0.0.1</Host>
            <Port>${syslog.port}</Port>
            <PayloadOnly>true</PayloadOnly>
          </Syslog>
        </MessageLogging>
        """
      And a proxy "weather" with base path "/weather" that runs "ML-LogMessages" on the request
      And the inline bundle is deployed to "test"
      When I send GET /weather?key=fruit&value=apple
      Then the response status is 200
      And the syslog server receives the line:
        """
        {"fruit": "apple"}
        """

    # Apigee: reference/policies/message-logging-policy#fault-variables
    # Apigee: reference/policies/message-logging-policy#flow-variables
    # messagelogging.{policy_name}.failed and messagelogging.failed are set
    # when the policy itself fails; the example fault rule tests the first.
    Scenario: messagelogging.<policy>.failed is true in the fault rules after the policy fails
      Given this policy XML:
        """
        <MessageLogging name="ML-LogMessages">
          <Syslog>
            <Message contentType="application/json">not json</Message>
            <Host>127.0.0.1</Host>
            <Port>1</Port>
          </Syslog>
        </MessageLogging>
        """
      And this policy XML:
        """
        <AssignMessage name="AM-CustomErrorResponse">
          <Set>
            <Payload contentType="text/plain">logging failed: {messagelogging.failed}</Payload>
            <StatusCode>503</StatusCode>
          </Set>
        </AssignMessage>
        """
      And this proxy endpoint XML:
        """
        <ProxyEndpoint name="default">
          <FaultRules>
            <FaultRule name="MessageLogging">
              <Step>
                <Name>AM-CustomErrorResponse</Name>
                <Condition>(fault.name Matches "InvalidJsonMessage") </Condition>
              </Step>
              <Condition>(messagelogging.ML-LogMessages.failed = true) </Condition>
            </FaultRule>
          </FaultRules>
          <PreFlow name="PreFlow">
            <Request>
              <Step>
                <Name>ML-LogMessages</Name>
              </Step>
            </Request>
          </PreFlow>
          <HTTPProxyConnection>
            <BasePath>/weather</BasePath>
          </HTTPProxyConnection>
          <RouteRule name="noroute"/>
        </ProxyEndpoint>
        """
      And the inline bundle is deployed to "test"
      When I send GET /weather
      Then the response status is 503
      And the response body is "logging failed: true"

    # Apigee: reference/policies/message-logging-policy#deployment-errors
    # InvalidProtocol: "The valid protocols are TCP and UDP."
    Scenario: InvalidProtocol: a protocol other than TCP or UDP is refused
      Given this policy XML:
        """
        <MessageLogging name="Message-Logging-1">
          <Syslog>
            <Message>hello</Message>
            <Host>localhost</Host>
            <Port>514</Port>
            <Protocol>HTTP</Protocol>
          </Syslog>
        </MessageLogging>
        """
      And a proxy "weather" with base path "/weather" that runs "Message-Logging-1" on the request
      When I deploy the inline bundle to "test"
      Then the deployment is refused
      And the deployment error mentions "InvalidProtocol"

    # Apigee: reference/policies/message-logging-policy#deployment-errors
    # InvalidPort: "The port number must be an integer greater than zero."
    Scenario: InvalidPort: a port of zero is refused
      Given this policy XML:
        """
        <MessageLogging name="Message-Logging-1">
          <Syslog>
            <Message>hello</Message>
            <Host>localhost</Host>
            <Port>0</Port>
          </Syslog>
        </MessageLogging>
        """
      And a proxy "weather" with base path "/weather" that runs "Message-Logging-1" on the request
      When I deploy the inline bundle to "test"
      Then the deployment is refused
      And the deployment error mentions "InvalidPort"

    # Apigee: reference/policies/message-logging-policy#deployment-errors
    Scenario: InvalidPort: a port that is not a number is refused
      Given this policy XML:
        """
        <MessageLogging name="Message-Logging-1">
          <Syslog>
            <Message>hello</Message>
            <Host>localhost</Host>
            <Port>syslog</Port>
          </Syslog>
        </MessageLogging>
        """
      And a proxy "weather" with base path "/weather" that runs "Message-Logging-1" on the request
      When I deploy the inline bundle to "test"
      Then the deployment is refused
      And the deployment error mentions "InvalidPort"

    # Apigee: reference/policies/message-logging-policy#loglevel
    @assumed
    # Assumed: the page lists the four valid values and no error for any
    # other; a value outside the list is refused at deployment by name.
    Scenario: A logLevel outside INFO, ALERT, WARN and ERROR is refused
      Given this policy XML:
        """
        <MessageLogging name="Message-Logging-1">
          <Syslog>
            <Message>hello</Message>
          </Syslog>
          <logLevel>DEBUG</logLevel>
        </MessageLogging>
        """
      And a proxy "weather" with base path "/weather" that runs "Message-Logging-1" on the request
      When I deploy the inline bundle to "test"
      Then the deployment is refused
      And the deployment error mentions "logLevel"

  Rule: What migrate-check says about a MessageLogging policy

    @gateway-only
    Scenario: CloudLogging is not supported and is reported as such
      Given this policy XML:
        """
        <MessageLogging name="LogToCloudLogging">
            <CloudLogging>
                <LogName>projects/{organization.name}/logs/{log.id}</LogName>
                <Message contentType="application/json">{"{message.queryparam.key}": "{message.queryparam.value}"}</Message>
                <Labels>
                    <Label>
                        <Key>key1</Key>
                        <Value>value1</Value>
                    </Label>
                    <Label>
                        <Key>key2</Key>
                        <Value>value2</Value>
                    </Label>
                </Labels>
                <ResourceType>api</ResourceType>
                <Endpoint>logging.us.rep.googleapis.com:443</Endpoint>
            </CloudLogging>
        </MessageLogging>
        """
      And a proxy "weather" with base path "/weather" that runs "LogToCloudLogging" on the request
      When I run migrate-check on the inline bundle
      Then the migration report lists "LogToCloudLogging" as "unsupported"
      And the migration report mentions "CloudLogging"
      And the migrate-check exit code is 1

    @gateway-only
    Scenario: A bundle that logs to CloudLogging is refused at deployment
      Given this policy XML:
        """
        <MessageLogging name="LogToCloudLogging">
            <CloudLogging>
                <LogName>projects/{organization.name}/logs/{log.id}</LogName>
                <Message>hello</Message>
            </CloudLogging>
        </MessageLogging>
        """
      And a proxy "weather" with base path "/weather" that runs "LogToCloudLogging" on the request
      When I deploy the inline bundle to "test"
      Then the deployment is refused
      And the deployment error mentions "CloudLogging"

    @gateway-only
    Scenario: Both documented Syslog samples are supported in full; key and trust stores are reported
      Given this policy XML:
        """
        <MessageLogging name="LogToSyslog">
          <Syslog>
            <Message>[3f509b58 tag="{organization.name}.{apiproxy.name}.{environment.name}"] Weather request for WOEID {request.queryparam.w}.</Message>
            <Host>logs-01.loggly.com</Host>
            <Port>514</Port>
            <Protocol>TCP</Protocol>
            <FormatMessage>true</FormatMessage>
            <DateFormat>yyMMdd-HH:mm:ss.SSS</DateFormat>
          </Syslog>
          <logLevel>ALERT</logLevel>
        </MessageLogging>
        """
      And this policy XML:
        """
        <MessageLogging name="LogToSyslogTls">
          <Syslog>
            <Message>[3f509b58 tag="{organization.name}.{apiproxy.name}.{environment.name}"] Weather request for WOEID {request.queryparam.w}.</Message>
            <Host>logs-01.loggly.com</Host>
            <Port>6514</Port>
            <Protocol>TCP</Protocol>
            <FormatMessage>true</FormatMessage>
            <SSLInfo>
                <Enabled>true</Enabled>
            </SSLInfo>
          </Syslog>
          <logLevel>WARN</logLevel>
        </MessageLogging>
        """
      And this policy XML:
        """
        <MessageLogging name="LogToSyslogTwoWay">
          <Syslog>
            <Message>hello</Message>
            <Host>logs-01.loggly.com</Host>
            <Port>6514</Port>
            <Protocol>TCP</Protocol>
            <SSLInfo>
                <Enabled>true</Enabled>
                <ClientAuthEnabled>true</ClientAuthEnabled>
                <KeyStore>ref://mykeystoreref</KeyStore>
                <KeyAlias>myKey</KeyAlias>
                <TrustStore>myTruststore</TrustStore>
            </SSLInfo>
          </Syslog>
        </MessageLogging>
        """
      And a proxy "weather" with base path "/weather" that runs "LogToSyslog, LogToSyslogTls, LogToSyslogTwoWay" on the request
      When I run migrate-check on the inline bundle
      Then the migration report lists "LogToSyslog" as "supported"
      And the migration report lists "LogToSyslogTls" as "supported"
      And the migration report lists "LogToSyslogTwoWay" as "partially supported"
      And the migration report mentions "MessageLogging/Syslog/SSLInfo/KeyStore"
      And the migration report mentions "MessageLogging/Syslog/SSLInfo/TrustStore"
