Feature: LocalTargetConnection chains one proxy to another
  A target endpoint with `<LocalTargetConnection>` sends the request to
  another proxy of the same environment without the network.

  Background:
    Given this policy XML:
      """
      <AssignMessage name="AM-Inner">
        <Set><Headers><Header name="X-Inner-Proxy">{apiproxy.name}/{proxy.name}</Header></Headers></Set>
        <AssignTo createNew="false" type="response"/>
      </AssignMessage>
      """
    And this proxy endpoint XML:
      """
      <ProxyEndpoint name="default">
        <PreFlow name="PreFlow"><Response><Step><Name>AM-Inner</Name></Step></Response></PreFlow>
        <HTTPProxyConnection><BasePath>/v1/data-manager</BasePath></HTTPProxyConnection>
        <RouteRule name="default"><TargetEndpoint>default</TargetEndpoint></RouteRule>
      </ProxyEndpoint>
      """
    And this proxy endpoint XML:
      """
      <ProxyEndpoint name="admin">
        <PreFlow name="PreFlow"><Response><Step><Name>AM-Inner</Name></Step></Response></PreFlow>
        <HTTPProxyConnection><BasePath>/v1/data-admin</BasePath></HTTPProxyConnection>
        <RouteRule name="default"><TargetEndpoint>default</TargetEndpoint></RouteRule>
      </ProxyEndpoint>
      """
    And this target endpoint XML:
      """
      <TargetEndpoint name="default">
        <HTTPTargetConnection><URL>https://data.internal.example.com/store</URL></HTTPTargetConnection>
      </TargetEndpoint>
      """
    And this Apigee XML:
      """
      <APIProxy name="data-manager" revision="1"/>
      """
    And the inline bundle is deployed to "test"
    And this proxy endpoint XML:
      """
      <ProxyEndpoint name="default">
        <HTTPProxyConnection><BasePath>/v1/foodcarts</BasePath></HTTPProxyConnection>
        <RouteRule name="default"><TargetEndpoint>datamanager</TargetEndpoint></RouteRule>
      </ProxyEndpoint>
      """
    And this Apigee XML:
      """
      <APIProxy name="foodcarts" revision="1"/>
      """

  # Apigee: fundamentals/connecting-proxies-other-proxies (Connecting proxies by proxy name)
  # Apigee: reference/api-proxy-configuration-reference#targetendpoint
  Scenario: APIProxy and ProxyEndpoint name the proxy endpoint that receives the request
    Given this target endpoint XML:
      """
      <TargetEndpoint name="datamanager">
        <PreFlow name="PreFlow"/>
        <PostFlow name="PostFlow"/>
        <LocalTargetConnection>
          <APIProxy>data-manager</APIProxy>
          <ProxyEndpoint>default</ProxyEndpoint>
        </LocalTargetConnection>
      </TargetEndpoint>
      """
    And the inline bundle is deployed to "test"
    When I send GET /v1/foodcarts
    Then the response status is 200
    And the response header "X-Inner-Proxy" is "data-manager/default"
    And the backend received 1 request

  # Apigee: reference/api-proxy-configuration-reference#targetendpoint
  Scenario: ProxyEndpoint chooses among the target proxy's endpoints
    Given this target endpoint XML:
      """
      <TargetEndpoint name="datamanager">
        <LocalTargetConnection>
          <APIProxy>data-manager</APIProxy>
          <ProxyEndpoint>admin</ProxyEndpoint>
        </LocalTargetConnection>
      </TargetEndpoint>
      """
    And the inline bundle is deployed to "test"
    When I send GET /v1/foodcarts
    Then the response header "X-Inner-Proxy" is "data-manager/admin"

  # Apigee: fundamentals/connecting-proxies-other-proxies#connectingproxiesbypath
  Scenario: Path names the proxy by its base path
    Given this target endpoint XML:
      """
      <TargetEndpoint name="datamanager">
        <LocalTargetConnection>
          <Path>/v1/data-admin</Path>
        </LocalTargetConnection>
      </TargetEndpoint>
      """
    And the inline bundle is deployed to "test"
    When I send GET /v1/foodcarts
    Then the response status is 200
    And the response header "X-Inner-Proxy" is "data-manager/admin"

  # Apigee: fundamentals/connecting-proxies-other-proxies#connectingproxiesbypath
  Scenario: Path may be a message template
    Given this policy XML:
      """
      <AssignMessage name="AM-ChoosePath">
        <AssignVariable><Name>chain.path</Name><Value>/v1/data-manager</Value></AssignVariable>
      </AssignMessage>
      """
    And this target endpoint XML:
      """
      <TargetEndpoint name="datamanager">
        <PreFlow name="PreFlow"><Request><Step><Name>AM-ChoosePath</Name></Step></Request></PreFlow>
        <LocalTargetConnection>
          <Path>{chain.path}</Path>
        </LocalTargetConnection>
      </TargetEndpoint>
      """
    And the inline bundle is deployed to "test"
    When I send GET /v1/foodcarts
    Then the response header "X-Inner-Proxy" is "data-manager/default"

  # Apigee: fundamentals/connecting-proxies-other-proxies (Connecting proxies by proxy name)
  Scenario: APIProxy and ProxyEndpoint may be message templates
    Given this policy XML:
      """
      <AssignMessage name="AM-ChooseProxy">
        <AssignVariable><Name>chain.proxy</Name><Value>data-manager</Value></AssignVariable>
        <AssignVariable><Name>chain.endpoint</Name><Value>admin</Value></AssignVariable>
      </AssignMessage>
      """
    And this target endpoint XML:
      """
      <TargetEndpoint name="datamanager">
        <PreFlow name="PreFlow"><Request><Step><Name>AM-ChooseProxy</Name></Step></Request></PreFlow>
        <LocalTargetConnection>
          <APIProxy>{chain.proxy}</APIProxy>
          <ProxyEndpoint>{chain.endpoint}</ProxyEndpoint>
        </LocalTargetConnection>
      </TargetEndpoint>
      """
    And the inline bundle is deployed to "test"
    When I send GET /v1/foodcarts
    Then the response header "X-Inner-Proxy" is "data-manager/admin"

  # Apigee: fundamentals/connecting-proxies-other-proxies (How proxy chaining works)
  Scenario: The verb, headers and body of the request reach the chained proxy's backend
    Given this target endpoint XML:
      """
      <TargetEndpoint name="datamanager">
        <LocalTargetConnection>
          <APIProxy>data-manager</APIProxy>
          <ProxyEndpoint>default</ProxyEndpoint>
        </LocalTargetConnection>
      </TargetEndpoint>
      """
    And the inline bundle is deployed to "test"
    And the request header "X-Cart" is "42"
    When I send POST /v1/foodcarts with body:
      """
      {"item": "taco"}
      """
    Then the response status is 200
    And the backend received a POST request
    And the backend received a request with header "X-Cart" equal to "42"
    And the backend received a request with the body:
      """
      {"item": "taco"}
      """

  @assumed
  # Assumed: the chaining pages do not say what is added to the chained proxy's path; the calling proxy's path suffix and query are passed on, as for an HTTP target
  Scenario: The path suffix and query string are passed on to the chained proxy
    Given this target endpoint XML:
      """
      <TargetEndpoint name="datamanager">
        <LocalTargetConnection>
          <Path>/v1/data-manager</Path>
        </LocalTargetConnection>
      </TargetEndpoint>
      """
    And the inline bundle is deployed to "test"
    When I send GET /v1/foodcarts/carts/7?fields=name
    Then the gateway called the URL "https://data.internal.example.com/store/carts/7?fields=name"

  @assumed
  # Assumed: the chaining pages do not say what a missing proxy gives; the gateway answers as for an unknown path, 404 ApplicationNotFound
  Scenario: A chained proxy that is not deployed gives 404
    Given this target endpoint XML:
      """
      <TargetEndpoint name="datamanager">
        <LocalTargetConnection>
          <APIProxy>not-deployed</APIProxy>
          <ProxyEndpoint>default</ProxyEndpoint>
        </LocalTargetConnection>
      </TargetEndpoint>
      """
    And the inline bundle is deployed to "test"
    When I send GET /v1/foodcarts
    Then the response status is 404
    And the fault code is "messaging.adaptors.http.flow.ApplicationNotFound"

  @gateway-only
  Scenario: A LocalTargetConnection with neither APIProxy nor Path is refused at deployment
    Given this target endpoint XML:
      """
      <TargetEndpoint name="datamanager">
        <LocalTargetConnection/>
      </TargetEndpoint>
      """
    When I deploy the inline bundle to "test"
    Then the deployment is refused
    And the deployment error mentions "LocalTargetConnection"
