# MuleSoft's identity policies: `jwt-validation` becomes VerifyJWT,
# `client-id-enforcement` VerifyAPIKey (the client id is the key), and
# `message-logging` MessageLogging. The MuleSoft documentation could not
# be read from the build environment (docs.mulesoft.com is not on its
# network allowlist), so the scenarios are written from MuleSoft's
# documented behaviour as known and tagged @assumed. The tokens were
# signed with crates/gw-policies/tests/fixtures/jwt/private.pem (key-1 of
# jwks.json) and with the HMAC secrets the exports name; they expire in 2100.
@kit-mulesoft
Feature: import mulesoft translates JWT validation, client id enforcement and message logging

  Background:
    Given the file "crates/gw-policies/tests/fixtures/jwt/jwks.json" is kept as "jwks"

  # MuleSoft: policies-included-jwt-validation.adoc (jwtOrigin httpBearerAuthenticationHeader, jwtKeyOrigin jwks, jwksUrl, validateAudClaim, supportedAudiences; 400 - Token was not provided; 401 - claims validation failed)
  # Corrected: the docs answer a call without a token 400, not 401
  @jump-mulesoft-jwt-validation
  Scenario: jwt-validation with a JWKS URL and an audience
    Given this MuleSoft export:
      """
      apiVersion: gateway.mulesoft.com/v1alpha1
      kind: ApiInstance
      metadata: {name: orders}
      spec:
        address: http://0.0.0.0:8081/orders
        services:
          backend: {address: "https://orders.internal.example.com"}
      ---
      apiVersion: gateway.mulesoft.com/v1alpha1
      kind: PolicyBinding
      metadata: {name: orders-jwt}
      spec:
        targetRef: {name: orders}
        policyRef: {name: jwt-validation-flex}
        config:
          jwtOrigin: httpBearerAuthenticationHeader
          signingMethod: rsa
          signingKeyLength: 256
          jwtKeyOrigin: jwks
          jwksUrl: https://idp.example.com/.well-known/jwks.json
          skipClientIdValidation: true
          validateAudClaim: true
          mandatoryAudClaim: true
          supportedAudiences: orders-api
      """
    And the backend responds with the body:
      """
      ${jwks}
      """
    When I import it
    Then the import exit code is 0
    And the import report lists "policy jwt-validation (binding orders-jwt)" as "translated"
    And every imported bundle passes migrate-check
    When I deploy the import to "test"
    And I send GET /orders/1 with headers:
      | name          | value                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                  |
      | Authorization | Bearer eyJhbGciOiJSUzI1NiIsImtpZCI6ImtleS0xIiwidHlwIjoiSldUIn0.eyJzdWIiOiJhZGEiLCJhdWQiOiJvcmRlcnMtYXBpIiwiaXNzIjoiaHR0cHM6Ly9pZHAuZXhhbXBsZS5jb20iLCJjbGllbnRfaWQiOiJzaG9wLWNsaWVudCIsImV4cCI6NDEwMjQ0NDgwMH0.CWPutOqJR1NeIPpNdxGnRvCn_NrqhuhJeoLUCbeczVWBAbzoNautfHiy8zTltNW99CCqNqxfLhNX2UwTQOk35GuG8uIX_JIr6GFUwZrT_Jb7Pb2KG2SMJjRqgTwt73_mjqrMsDukiWPxStShUgyRY7BNDqofLvnBLBm08Ylu-8N2yOH0ruTZ2Jh7uGgo2P6rQ-qwNGAhczn3fwX-C9EyiwpgHA4tS91HwyOmK0zavyc8Z6Zuy9MZoygON9ENQRUmHrxjy_gwbSVr6DW0v-qCJPYMmBrWNQvl0p4pIh_PIL2RGgXm265PveLL3FZ7MI1yH_XthBAax8lgnqVONZ8Ldg |
    Then the response status is 200
    When I send GET /orders/1 with headers:
      | name          | value                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                       |
      | Authorization | Bearer eyJhbGciOiJSUzI1NiIsImtpZCI6ImtleS0xIiwidHlwIjoiSldUIn0.eyJzdWIiOiJhZGEiLCJhdWQiOiJiaWxsaW5nLWFwaSIsImlzcyI6Imh0dHBzOi8vaWRwLmV4YW1wbGUuY29tIiwiZXhwIjo0MTAyNDQ0ODAwfQ.LxqPyQ8Vn56aYAAsuYYbJhhWm5CcKK4rAzoObFkYkXWGZpwOdkyhRYTvKehyndr68yz3k-I3CTLQnWGr-6jDu_tQExtRO6LkbqDWhfvUhIiZLsryMWfmT9J6uUj955cs2TUpMe-II57VnrBM_K3nOHEC4Akfzz0ZDdyZFGMaesM-s0tcqFktsPgK7akBLjj9uS9CG-KEcsRJ9JoG7-yQ_1f7_bSnKRjHpJillTlr0lGmphvkIJM1Xu0sEinofIFMIHdiRzeI2PAtjSgi7vjQ5UPYOtrfTQj6elOK1j5olPwzHvYabKneq36DmoQRdbdXYy8lIA527fBQgTrDyEgXFg |
    Then the response status is 401
    When I send GET /orders/1
    Then the response status is 400

  # MuleSoft: policies-included-jwt-validation.adoc (jwtExpression default #[attributes.headers['jwt']]; JWT Key: the PEM public key without the header and footer for RSA; 400 - Token was not provided)
  @jump-mulesoft-jwt-validation
  Scenario: jwt-validation with an RSA key given as text, read from the jwt header by default
    Given this MuleSoft export:
      """
      apiVersion: gateway.mulesoft.com/v1alpha1
      kind: ApiInstance
      metadata: {name: orders}
      spec:
        address: http://0.0.0.0:8081/orders
        services:
          backend: {address: "https://orders.internal.example.com"}
        policies:
        - policyRef: {name: jwt-validation-flex}
          config:
            jwtOrigin: customExpression
            signingMethod: rsa
            signingKeyLength: 256
            jwtKeyOrigin: text
            textKey: MIIBIjANBgkqhkiG9w0BAQEFAAOCAQ8AMIIBCgKCAQEAv0a/ywRMMvxdmWoAi6ReGRny6tF1BFeioK7AsbVCVS4/xI+FmIAKrh6kYb952eskt84Ro9M3dGQD2nFpr7CBBlIH0Gcoof22SF9b8u3NATm3FaW2HPuzbmqJ8CFvzNP6rhUxdxFXut99fustgwFrIWxUlGzD9d1D7cVtLyJ6JLqcilELUj2PqMMdmBRriEZ5zhSIVIonoQoA7i9joibjd/26o4wWyol08TJB2iAb5HViQWpjsQ2t53ZxUOBKQyE8oVxvgK7G3j8DZL7q2HevJoHuNqBuTkvR5rW6ih17IF2d3CMpzj+GGvnFQIpj/IbXBqKvrnrrYxXOCu+OtN8LswIDAQAB
            skipClientIdValidation: true
      """
    When I import it
    Then the import exit code is 0
    And the import report lists "policy jwt-validation (API instance orders)" as "translated"
    And every imported bundle passes migrate-check
    When I deploy the import to "test"
    And I send GET /orders/1 with headers:
      | name | value                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                  |
      | jwt  | eyJhbGciOiJSUzI1NiIsImtpZCI6ImtleS0xIiwidHlwIjoiSldUIn0.eyJzdWIiOiJhZGEiLCJhdWQiOiJvcmRlcnMtYXBpIiwiaXNzIjoiaHR0cHM6Ly9pZHAuZXhhbXBsZS5jb20iLCJjbGllbnRfaWQiOiJzaG9wLWNsaWVudCIsImV4cCI6NDEwMjQ0NDgwMH0.CWPutOqJR1NeIPpNdxGnRvCn_NrqhuhJeoLUCbeczVWBAbzoNautfHiy8zTltNW99CCqNqxfLhNX2UwTQOk35GuG8uIX_JIr6GFUwZrT_Jb7Pb2KG2SMJjRqgTwt73_mjqrMsDukiWPxStShUgyRY7BNDqofLvnBLBm08Ylu-8N2yOH0ruTZ2Jh7uGgo2P6rQ-qwNGAhczn3fwX-C9EyiwpgHA4tS91HwyOmK0zavyc8Z6Zuy9MZoygON9ENQRUmHrxjy_gwbSVr6DW0v-qCJPYMmBrWNQvl0p4pIh_PIL2RGgXm265PveLL3FZ7MI1yH_XthBAax8lgnqVONZ8Ldg |
    Then the response status is 200
    When I send GET /orders/1 with headers:
      | name | value                                                                                                                                                       |
      | jwt  | eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJzdWIiOiJhZGEiLCJpc3MiOiJodHRwczovL2lkcC5leGFtcGxlLmNvbSIsImV4cCI6NDEwMjQ0NDgwMH0.TiT4I0ZKLahQe4-7UT_VjJUqJc6H0JafJ16KqgPG30w |
    Then the response status is 401
    When I send GET /orders/1
    Then the response status is 400

  # MuleSoft: docs.mulesoft.com/mule-gateway/policies-included-jwt-validation (jwtKeyOrigin text, textKey, signingMethod hmac, validateCustomClaim, mandatoryCustomClaims)
  @assumed @jump-mulesoft-jwt-validation
  # Assumed: MuleSoft docs not reachable from the build environment; an HMAC key given as text signs the token, and a mandatory custom claim must have the given value
  Scenario: jwt-validation with an HMAC key keeps the key out of the bundle
    Given this MuleSoft export:
      """
      apiVersion: gateway.mulesoft.com/v1alpha1
      kind: ApiInstance
      metadata: {name: orders}
      spec:
        address: http://0.0.0.0:8081/orders
        services:
          backend: {address: "https://orders.internal.example.com"}
        policies:
        - policyRef: {name: jwt-validation-flex}
          config:
            jwtOrigin: customExpression
            jwtExpression: "#[attributes.headers['x-token']]"
            signingMethod: hmac
            signingKeyLength: 256
            jwtKeyOrigin: text
            textKey: mulesoft-shared-secret-of-32-bytes!
            skipClientIdValidation: true
            validateCustomClaim: true
            mandatoryCustomClaims:
            - {key: iss, value: "https://idp.example.com"}
      """
    When I import it
    Then the import report lists "policy jwt-validation (API instance orders)" as "translated"
    And every imported bundle passes migrate-check
    And no imported bundle contains "mulesoft-shared-secret-of-32-bytes!"
    And the imported file "config/env/test/kvms.json" contains "mulesoft-shared-secret-of-32-bytes!"
    When I deploy the import to "test"
    And I send GET /orders/1 with headers:
      | name    | value                                                                                                                                                       |
      | x-token | eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJzdWIiOiJhZGEiLCJpc3MiOiJodHRwczovL2lkcC5leGFtcGxlLmNvbSIsImV4cCI6NDEwMjQ0NDgwMH0.TiT4I0ZKLahQe4-7UT_VjJUqJc6H0JafJ16KqgPG30w |
    Then the response status is 200
    When I send GET /orders/1 with headers:
      | name    | value                                                                                                                                                       |
      | x-token | eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJzdWIiOiJhZGEiLCJpc3MiOiJodHRwczovL2lkcC5leGFtcGxlLmNvbSIsImV4cCI6NDEwMjQ0NDgwMH0.Jvk-GZayatTpBMhd6ZvLR9oeuwActQ4-FydMmX6QTe4 |
    Then the response status is 401
    When I send GET /orders/1 with headers:
      | name    | value                                                                                                                                                         |
      | x-token | eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJzdWIiOiJhZGEiLCJpc3MiOiJodHRwczovL2V2aWwuZXhhbXBsZS5jb20iLCJleHAiOjQxMDI0NDQ4MDB9.mKOuGlFShrc8xqW6fncH10sBPXsD27qIqZneeiVM4iQ |
    Then the response status is 401

  # MuleSoft: docs.mulesoft.com/mule-gateway/policies-included-jwt-validation (mandatoryExpClaim, nonMandatoryCustomClaims, DataWeave claim checks)
  @assumed @jump-mulesoft-jwt-validation
  # Assumed: MuleSoft docs not reachable from the build environment; what VerifyJWT cannot check the same way is named in the report
  Scenario: jwt-validation settings VerifyJWT has no equivalent for are stated
    Given this MuleSoft export:
      """
      apiVersion: gateway.mulesoft.com/v1alpha1
      kind: ApiInstance
      metadata: {name: orders}
      spec:
        address: http://0.0.0.0:8081/orders
        services:
          backend: {address: "https://orders.internal.example.com"}
        policies:
        - policyRef: {name: jwt-validation-flex}
          config:
            signingMethod: rsa
            jwtKeyOrigin: jwks
            jwksUrl: https://idp.example.com/.well-known/jwks.json
            jwksServiceTimeToLive: 60
            mandatoryExpClaim: true
            validateAudClaim: true
            mandatoryAudClaim: false
            supportedAudiences: orders-api,billing-api
            skipClientIdValidation: false
            clientIdExpression: "#[vars.claimSet.client_id]"
      """
    When I import it
    Then the import report lists "policy jwt-validation (API instance orders)" as "approximated"
    And the import report mentions "without `exp`"
    And the import report mentions "only `orders-api` is accepted"
    And the import report mentions "the client id"
    And every imported bundle passes migrate-check
    And the imported file "orders/apiproxy/policies/VerifyAPIKey-orders.xml" contains "jwt.VerifyJWT-orders.decoded.claim.client_id"

  # MuleSoft: docs.mulesoft.com/mule-gateway/policies-included-client-id-enforcement (credentialsOriginHasHttpBasicAuthenticationHeader, clientIdExpression, clientSecretExpression)
  @assumed @jump-mulesoft-client-id-enforcement
  # Assumed: MuleSoft docs not reachable from the build environment; the client id is read from the header clientIdExpression names, a call from an unknown or missing client is answered 401
  Scenario: client-id-enforcement checks the client id as an API key
    Given this MuleSoft export:
      """
      apiVersion: gateway.mulesoft.com/v1alpha1
      kind: ApiInstance
      metadata: {name: orders}
      spec:
        address: http://0.0.0.0:8081/orders
        services:
          backend: {address: "https://orders.internal.example.com"}
      ---
      apiVersion: gateway.mulesoft.com/v1alpha1
      kind: PolicyBinding
      metadata: {name: orders-client-id}
      spec:
        targetRef: {name: orders}
        policyRef: {name: client-id-enforcement-flex}
        config:
          credentialsOriginHasHttpBasicAuthenticationHeader: customExpression
          clientIdExpression: "#[attributes.headers['client_id']]"
          clientSecretExpression: "#[attributes.headers['client_secret']]"
      """
    And an API product "orders-product" for the proxy "orders"
    And a developer "ada@example.com"
    And an app "shop" of developer "ada@example.com" with the API product "orders-product"
    When I import it
    Then the import report lists "policy client-id-enforcement (binding orders-client-id)" as "approximated"
    And the import report mentions "the client secret is not checked"
    And every imported bundle passes migrate-check
    When I deploy the import to "test"
    And I send GET /orders/1 with headers:
      | name      | value  |
      | client_id | ${key} |
    Then the response status is 200
    When I send GET /orders/1 with headers:
      | name      | value   |
      | client_id | unknown |
    Then the response status is 401
    And the response header "WWW-Authenticate" is "Client-ID-Enforcement"
    When I send GET /orders/1
    Then the response status is 401

  # MuleSoft: docs.mulesoft.com/mule-gateway/policies-included-client-id-enforcement (credentialsOriginHasHttpBasicAuthenticationHeader: httpBasicAuthenticationHeader)
  @assumed @jump-mulesoft-client-id-enforcement
  # Assumed: MuleSoft docs not reachable from the build environment; with HTTP Basic origin the client id is the user name of the Authorization header
  Scenario: client-id-enforcement reads the client id from HTTP Basic credentials
    Given this MuleSoft export:
      """
      apiVersion: gateway.mulesoft.com/v1alpha1
      kind: ApiInstance
      metadata: {name: orders}
      spec:
        address: http://0.0.0.0:8081/orders
        services:
          backend: {address: "https://orders.internal.example.com"}
        policies:
        - policyRef: {name: client-id-enforcement-flex}
          config:
            credentialsOriginHasHttpBasicAuthenticationHeader: httpBasicAuthenticationHeader
      """
    And an API product "orders-product" for the proxy "orders"
    And a developer "ada@example.com"
    And an app "shop" of developer "ada@example.com" with the API product "orders-product"
    When I import it
    Then the import report lists "policy client-id-enforcement (API instance orders)" as "approximated"
    And every imported bundle passes migrate-check
    When I deploy the import to "test"
    And I send GET /orders/1 with headers:
      | name          | value          |
      | Authorization | Basic ${basic} |
    Then the response status is 200
    When I send GET /orders/1 with headers:
      | name          | value                    |
      | Authorization | Basic dW5rbm93bjpzZWNyZXQ= |
    Then the response status is 401
    And the response header "WWW-Authenticate" is 'Basic realm="mule-realm"'

  # MuleSoft: docs.mulesoft.com/mule-gateway/policies-included-message-logging (loggingConfiguration, itemData: message, level, firstSection, secondSection)
  @assumed @jump-mulesoft-message-logging
  # Assumed: MuleSoft docs not reachable from the build environment; each logging item writes its message to the gateway's log before (firstSection) and after (secondSection) the backend call
  Scenario: message-logging logs a message read from the request
    Given this MuleSoft export:
      """
      apiVersion: gateway.mulesoft.com/v1alpha1
      kind: ApiInstance
      metadata: {name: orders}
      spec:
        address: http://0.0.0.0:8081/orders
        services:
          backend: {address: "https://orders.internal.example.com"}
        policies:
        - policyRef: {name: message-logging-flex}
          config:
            loggingConfiguration:
            - itemName: by-request-id
              itemData:
                message: "#[attributes.headers['x-request-id']]"
                level: INFO
                firstSection: true
                secondSection: false
            - itemName: computed
              itemData:
                message: "#[upper(attributes.method) ++ ' ' ++ attributes.requestPath]"
                level: DEBUG
                firstSection: false
                secondSection: true
      """
    When I import it
    Then the import exit code is 0
    And the import report lists "policy message-logging (API instance orders)" as "approximated"
    And the import report mentions "upper(attributes.method)"
    And every imported bundle passes migrate-check
    And the imported file "orders/apiproxy/policies/MessageLogging-orders.xml" contains "{request.header.x-request-id}"
    When I deploy the import to "test"
    And I send GET /orders/1 with headers:
      | name         | value |
      | x-request-id | r-42  |
    Then the response status is 200

  # MuleSoft: flex-gateway-istio.adoc (the message-logging-flex example: a Request item in the first section, a Response item in the second)
  # MuleSoft: policies-flex-dataweave-support.adoc (attributes.version, attributes.method, attributes.headers, attributes.requestUri, attributes.statusCode; ++ and default)
  # MuleSoft: policies-included-message-logging.adoc (category: log message prefix; firstSection and secondSection default false)
  @jump-mulesoft-message-logging
  Scenario: The documented message-logging example, with texts and request values joined by ++
    Given this MuleSoft export:
      """
      apiVersion: gateway.mulesoft.com/v1alpha1
      kind: ApiInstance
      metadata:
        name: bookinfo-reviews
      spec:
        address: http://0.0.0.0:8081/bookinfo/reviews/
        services:
          upstream:
            address: http://reviews.bookinfo.svc:9080
        policies:
        - policyRef:
            name: message-logging-flex
          config:
            loggingConfiguration:
            - itemName: "Request"
              itemData:
                message: "#['> ' ++ attributes.version ++ ' ' ++  attributes.method ++ ' ' ++ attributes.headers.host ++ attributes.requestUri]"
                level: "INFO"
                category: audit
                firstSection: true
            - itemName: "Response"
              itemData:
                message: "#['< Status=' ++ attributes.statusCode ++ ' Length=' ++ (attributes.headers['content-length'] default 'none')]"
                level: "INFO"
                secondSection: true
            - itemName: "Nowhere"
              itemData:
                message: "#[attributes.method]"
                level: "WARN"
      """
    When I import it
    Then the import exit code is 0
    And the import report lists "policy message-logging (API instance bookinfo-reviews)" as "approximated"
    And the import report mentions "item `Response` is not logged"
    And every imported bundle passes migrate-check
    And the imported file "bookinfo-reviews/apiproxy/policies/MessageLogging-bookinfo-reviews.xml" contains "HTTP/{request.version} {request.verb} {request.header.host}{request.uri}</Message>"
    And the imported file "bookinfo-reviews/apiproxy/policies/MessageLogging-bookinfo-reviews.xml" contains "<Message>audit "
    And no imported bundle contains "<logLevel>WARN</logLevel>"
    When I deploy the import to "test"
    And I send GET /bookinfo/reviews/1
    Then the response status is 200
