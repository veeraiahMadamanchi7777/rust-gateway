Feature: Apigee-style bundles deploy and run unchanged
  Every bundle under compat/ is written as Apigee's tooling writes it and
  is deployed here as it is (docs/design/MIGRATION.md). Backend URLs in the
  bundles are real host names; the harness sends those calls to the mock
  backend. A scenario tagged @known-gap needs something listed under
  "Known gaps" in docs/design/STATUS.md: remove the tag when the gap is
  closed, never edit the bundle.

  Rule: orders-v1 (API key, spike arrest, quota, path extraction, faults)

    Background:
      Given the Apigee bundle "compat/orders-v1" is deployed to "test"
      And an API product "orders-basic" for the proxy "orders-v1" with a quota of 2 per 1 hour
      And a developer "ada@example.com"
      And an app "orders-app" of developer "ada@example.com" with the API product "orders-basic"

    # Apigee: reference/policies/extract-variables-policy#uripath
    # Apigee: reference/policies/assign-message-policy#set
    Scenario: A call with a key reaches the backend with the extracted order id
      When I send GET /orders/v1/orders/42?apikey=${key}
      Then the response status is 200
      And the response header "Access-Control-Allow-Origin" is "*"
      And the gateway called the URL "https://orders.internal.example.com/api/orders/42"
      And the backend received a request with header "X-Order-Id" equal to "42"
      And the backend received a request with header "X-Client-App" equal to "orders-app"
      And the backend received a request without the query parameter "apikey"

    # FailedToResolveAPIKey, status 401:
    # https://docs.cloud.google.com/apigee/docs/api-platform/reference/policies/verify-api-key-policy#errorreference
    # Apigee: reference/policies/verify-api-key-policy#errorreference
    # Apigee: fundamentals/fault-handling#faultrules
    Scenario: A call without a key gets the bundle's fault rule response
      When I send GET /orders/v1/orders/42
      Then the response status is 401
      And the response header "WWW-Authenticate" is 'ApiKey realm="orders"'
      And the response JSON at "fault" is "FailedToResolveAPIKey"
      And the backend received 0 requests

    # Apigee: reference/policies/raise-fault-policy#faultresponse
    Scenario: An unknown resource gets the RaiseFault response
      When I send POST /orders/v1/refunds?apikey=${key}
      Then the response status is 404
      And the response JSON at "error" is "not_found"

    # The product's quota (2 an hour) replaces the policy's 1000 through
    # countRef. QuotaViolation, status 429:
    # https://docs.cloud.google.com/apigee/docs/api-platform/reference/policies/quota-policy#errorreference
    # Apigee: reference/policies/quota-policy#errorreference
    # Apigee: reference/policies/quota-policy#allow
    Scenario: The API product's quota is enforced
      When I send GET /orders/v1/orders?apikey=${key}
      And the clock advances 1 second
      And I send GET /orders/v1/orders?apikey=${key}
      And the clock advances 1 second
      And I send GET /orders/v1/orders?apikey=${key}
      Then the response statuses were "200, 200, 429"
      And the fault code is "policies.ratelimit.QuotaViolation"

    # With UseEffectiveCount a sliding window allows bursts up to the rate,
    # so at 30ps the 31st call within a second fails with
    # SpikeArrestViolation, status 429:
    # https://docs.cloud.google.com/apigee/docs/api-platform/reference/policies/spike-arrest-policy
    # Apigee: reference/policies/spike-arrest-policy#useeffectivecount
    Scenario: The 31st call within a second trips the spike arrest
      Given an API product "orders-bulk" for the proxy "orders-v1"
      And an app "bulk-app" of developer "ada@example.com" with the API product "orders-bulk"
      When I send GET /orders/v1/orders?apikey=${key} 31 times
      Then the response status is 429
      And the fault code is "policies.ratelimit.SpikeArrestViolation"
      And the backend received 30 requests

    @gateway-only
    Scenario: orders-v1 is supported in full
      When I run migrate-check on "compat/orders-v1"
      Then the migrate-check exit code is 0

  Rule: oauth-token (client credentials)

    Background:
      Given the Apigee bundle "compat/oauth-token" is deployed to "test"
      And an API product "internal" for the proxy "oauth-token"
      And a developer "ada@example.com"
      And an app "batch-job" of developer "ada@example.com" with the API product "internal"

    # Apigee: reference/policies/oauthv2-policy#generateresponse
    Scenario: A client gets a token and uses it
      Given the request header "Authorization" is "Basic ${basic}"
      When I send POST /oauth/client_credential/accesstoken?grant_type=client_credentials
      Then the response status is 200
      And the response JSON at "token_type" is "BearerToken"
      And the response JSON at "client_id" is "${key}"
      Given the response JSON at "access_token" is kept as "token"
      And the request header "Authorization" is "Bearer ${token}"
      When I send GET /oauth/client_credential/whoami
      Then the response status is 200
      And the response JSON at "app" is "batch-job"

    # The response names token_type BearerToken and the client_id:
    # https://docs.cloud.google.com/apigee/docs/api-platform/reference/policies/oauthv2-policy
    # An unknown token: status 401, error code
    # keymanagement.service.invalid_access_token:
    # https://docs.cloud.google.com/apigee/docs/api-platform/reference/policies/oauthv2-policy#errorreference
    # Apigee: reference/policies/oauthv2-policy#errorreference
    Scenario: A made-up token is refused
      Given the request header "Authorization" is "Bearer made-up"
      When I send GET /oauth/client_credential/whoami
      Then the response status is 401
      And the fault code is "keymanagement.service.invalid_access_token"

  Rule: js-headers (JavaScript with a jsc resource)

    # Apigee: reference/policies/javascript-policy#properties
    # Apigee: reference/javascript-object-model#context-object-reference
    Scenario: The script sets a request header from flow variables and a property
      Given the Apigee bundle "compat/js-headers" is deployed to "test"
      When I send GET /js/status
      Then the response status is 200
      And the gateway called the URL "https://httpbin.org/anything/status"
      And the backend received a request with header "X-Trace" equal to "js:GET:/status"

  Rule: sf-security and catalog-v1 (a shared flow called through FlowCallout)

    Background:
      Given the Apigee bundle "compat/sf-security" is deployed to "test"
      And the Apigee bundle "compat/catalog-v1" is deployed to "test"
      And an API product "catalog" for the proxy "catalog-v1"
      And a developer "ada@example.com"
      And an app "shop" of developer "ada@example.com" with the API product "catalog"

    # Apigee: reference/policies/flow-callout-policy
    Scenario: The shared flow verifies the key and removes it
      Given the request header "x-api-key" is "${key}"
      When I send GET /catalog/v1/items
      Then the response status is 200
      And the backend received a request with path "/items"
      And the backend received a request without the header "x-api-key"

    # Apigee: reference/policies/verify-api-key-policy#errorreference
    # Apigee: reference/policies/flow-callout-policy
    Scenario: The shared flow's fault stops the proxy
      Given the request header "x-api-key" is "wrong"
      When I send GET /catalog/v1/items
      Then the response status is 401
      And the fault name is "InvalidApiKey"
      And the backend received 0 requests

  Rule: mtls-backend (target SSLInfo)

    # Apigee: reference/api-proxy-configuration-reference#advancedtargetendpoint
    # Apigee: system-administration/options-configuring-tls
    Scenario: The bundle deploys and calls its backend with two-way TLS
      Given a TLS backend that requires a client certificate
      And the truststore "payments-truststore-2024" in "test" holds the test CA
      And the keystore "payments-keystore-2024" in "test" holds the certificate "gateway-client" under the alias "gateway-client"
      And the reference "payments-truststore" in "test" refers to the keystore "payments-truststore-2024"
      And the reference "payments-keystore" in "test" refers to the keystore "payments-keystore-2024"
      And the Apigee bundle "compat/mtls-backend" is deployed to "test"
      When I send GET /payments/v1/charges
      Then the response status is 200
      And the gateway called the URL "https://payments.internal.example.com/v1/charges"
      And the TLS backend received a request with path "/v1/charges"
      And the TLS backend saw the client certificate "gateway-client"

    @gateway-only
    Scenario: mtls-backend is supported in full
      When I run migrate-check on "compat/mtls-backend"
      Then the migrate-check exit code is 0

  Rule: soap-orders (ExtractVariables XMLPayload)

    # Apigee: reference/policies/extract-variables-policy#xmlpayloadelement
    Scenario: A value is extracted from a SOAP body with XPath
      Given the Apigee bundle "compat/soap-orders" is deployed to "test"
      And the request header "Content-Type" is "text/xml"
      When I send POST /soap/orders with body:
        """
        <soap:Envelope xmlns:soap="http://schemas.xmlsoap.org/soap/envelope/">
          <soap:Body><GetOrder><OrderId>42</OrderId></GetOrder></soap:Body>
        </soap:Envelope>
        """
      Then the response status is 200
      And the backend received a request with header "X-Order-Id" equal to "42"

    @gateway-only
    Scenario: The XMLPayload policy is listed as supported
      When I run migrate-check on "compat/soap-orders"
      Then the migration report lists "EV-SoapAction" as "supported"
      And the migrate-check exit code is 0

  Rule: petstore-oas (OASValidation against the Swagger Petstore specification)

    Background:
      Given the Apigee bundle "compat/petstore-oas" is deployed to "test"

    # Apigee: reference/policies/oas-validation-policy#what-validated
    Scenario: A request the specification allows reaches the backend
      When I send GET /petstore/v1/pets?limit=10
      Then the response status is 200
      And the backend received a request with path "/api/v3/pets"
      And the backend received a request with query parameter "limit" equal to "10"

    # Apigee: reference/policies/oas-validation-policy#validate-request-message
    # Apigee: reference/policies/oas-validation-policy#fault-variables
    Scenario: A body that does not match the specification gets the bundle's fault rule response
      Given the request header "Content-Type" is "application/json"
      When I send POST /petstore/v1/pets with body:
        """
        {"name": "Rex"}
        """
      Then the response status is 400
      And the response body is:
        """
        {"code": 400, "message": "The request does not match the Petstore API specification"}
        """
      And the backend received 0 requests

    # Apigee: reference/policies/oas-validation-policy#validate-parameters
    Scenario: A query parameter the specification does not define is refused
      When I send GET /petstore/v1/pets?color=brown
      Then the response status is 400
      And the backend received 0 requests

    @gateway-only
    Scenario: petstore-oas is supported in full
      When I run migrate-check on "compat/petstore-oas"
      Then the migration report lists "OAS-ValidateRequest" as "supported"
      And the migrate-check exit code is 0
