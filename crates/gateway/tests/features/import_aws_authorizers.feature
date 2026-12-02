# `rust-gateway import aws`: JWT authorizers (HTTP APIs), Cognito user
# pool authorizers (REST APIs), and the authorizations that are not
# translated (Lambda authorizers, AWS_IAM). The token's key set is
# fetched from the issuer like any real host, so the backend answers it.
# The AWS documentation could not be read from the build environment
# (docs.aws.amazon.com is not on its network allowlist), so every scenario
# is written from AWS's documented behaviour as known, and tagged.
@import-aws
Feature: import aws translates JWT and Cognito authorizers

  # AWS: docs.aws.amazon.com/apigateway/latest/developerguide/http-api-jwt-authorizer.html
  @assumed @jump-aws-jwt
  # Assumed: AWS docs not reachable from the build environment; a JWT authorizer takes a bearer token from the identity source, checks its signature against the issuer's keys, its iss and aud, and that its scope claim holds one of the route's scopes; 401 without a valid token, 403 without the scope
  Scenario: An HTTP API JWT authorizer checks the token's issuer, audience and scopes
    Given this AWS export:
      """
      openapi: "3.0.1"
      info: {title: orders, version: "1"}
      servers:
      - url: "https://k1l2m3n4o5.execute-api.eu-west-1.amazonaws.com/{basePath}"
        variables: {basePath: {default: ""}}
      paths:
        /orders:
          get:
            security:
            - orders-jwt: [orders:read]
            x-amazon-apigateway-integration:
              type: http_proxy
              httpMethod: GET
              uri: "https://orders.internal.example.com/orders"
              payloadFormatVersion: "1.0"
      components:
        securitySchemes:
          orders-jwt:
            type: oauth2
            flows: {}
            x-amazon-apigateway-authorizer:
              identitySource: "$request.header.Authorization"
              jwtConfiguration:
                audience: [orders-api]
                issuer: "https://auth.example.com"
              type: jwt
      """
    When I import it
    Then the import exit code is 0
    And the import report lists "authorization jwt (GET /orders)" as "approximated"
    And the import report mentions "https://auth.example.com/.well-known/jwks.json"
    And every imported bundle passes migrate-check
    Given the backend responds with the test key set
    And a JWT signed with the test key with the claims:
      """
      {"iss": "https://auth.example.com", "aud": "orders-api", "sub": "user-1",
       "scope": "openid orders:read", "exp": 4102444800}
      """
    When I deploy the import to "test"
    And I send GET /orders
    Then the response status is 401
    When I send GET /orders with headers:
      | name          | value         |
      | Authorization | Bearer ${jwt} |
    Then the response status is 200
    Given a JWT signed with the test key with the claims:
      """
      {"iss": "https://auth.example.com", "aud": "orders-api", "sub": "user-1",
       "scope": "openid profile", "exp": 4102444800}
      """
    When I send GET /orders with headers:
      | name          | value         |
      | Authorization | Bearer ${jwt} |
    Then the response status is 403
    Given a JWT signed with the test key with the claims:
      """
      {"iss": "https://auth.example.com", "aud": "billing-api", "sub": "user-1",
       "scope": "orders:read", "exp": 4102444800}
      """
    When I send GET /orders with headers:
      | name          | value         |
      | Authorization | Bearer ${jwt} |
    Then the response status is 401

  # AWS: docs.aws.amazon.com/apigateway/latest/developerguide/apigateway-integrate-with-cognito.html
  # AWS: docs.aws.amazon.com/cognito/latest/developerguide/amazon-cognito-user-pools-using-tokens-verifying-a-jwt.html
  @assumed @jump-aws-cognito_user_pools
  # Assumed: AWS docs not reachable from the build environment; a Cognito user pool authorizer takes the token from the header the scheme names and accepts a token the pool issued (iss https://cognito-idp.<region>.amazonaws.com/<pool id>, keys at <iss>/.well-known/jwks.json)
  Scenario: A REST API Cognito authorizer accepts the tokens of its user pool only
    Given this AWS export:
      """
      openapi: "3.0.1"
      info: {title: profile, version: "1"}
      servers:
      - url: "https://a1b2c3d4e5.execute-api.eu-west-1.amazonaws.com/{basePath}"
        variables: {basePath: {default: "/prod"}}
      paths:
        /me:
          get:
            security:
            - shop-users: []
            x-amazon-apigateway-integration:
              type: http_proxy
              httpMethod: GET
              uri: "https://profile.internal.example.com/me"
      components:
        securitySchemes:
          shop-users:
            type: apiKey
            name: Authorization
            in: header
            x-amazon-apigateway-authtype: cognito_user_pools
            x-amazon-apigateway-authorizer:
              type: cognito_user_pools
              providerARNs:
              - "arn:aws:cognito-idp:eu-west-1:123456789012:userpool/eu-west-1_AbCdEf123"
      """
    When I import it
    Then the import exit code is 0
    And the import report lists "authorization cognito_user_pools (GET /me)" as "translated"
    And every imported bundle passes migrate-check
    Given the backend responds with the test key set
    And a JWT signed with the test key with the claims:
      """
      {"iss": "https://cognito-idp.eu-west-1.amazonaws.com/eu-west-1_AbCdEf123", "sub": "user-1",
       "token_use": "id", "aud": "3n4b5urk1ft4fl3mg5e62d9ado", "exp": 4102444800}
      """
    When I deploy the import to "test"
    And I send GET /prod/me with headers:
      | name          | value  |
      | Authorization | ${jwt} |
    Then the response status is 200
    And the gateway called the URL "https://profile.internal.example.com/me"
    Given a JWT signed with the test key with the claims:
      """
      {"iss": "https://cognito-idp.eu-west-1.amazonaws.com/eu-west-1_Other0000", "sub": "user-1",
       "exp": 4102444800}
      """
    When I send GET /prod/me with headers:
      | name          | value  |
      | Authorization | ${jwt} |
    Then the response status is 401

  # AWS: docs.aws.amazon.com/apigateway/latest/developerguide/apigateway-use-lambda-authorizer.html
  # AWS: docs.aws.amazon.com/apigateway/latest/developerguide/permissions.html (AWS_IAM)
  @assumed
  # Assumed: AWS docs not reachable from the build environment; a Lambda authorizer runs the customer's code, and AWS_IAM checks the caller's SigV4 signature
  Scenario: Lambda authorizers and AWS_IAM are not translated, and their methods are left out
    Given this AWS export:
      """
      openapi: "3.0.1"
      info: {title: admin, version: "1"}
      paths:
        /users:
          get:
            security:
            - token-checker: []
            x-amazon-apigateway-integration: {type: http_proxy, httpMethod: GET, uri: "https://admin.internal.example.com/users"}
        /audit:
          get:
            security:
            - sigv4: []
            x-amazon-apigateway-integration: {type: http_proxy, httpMethod: GET, uri: "https://admin.internal.example.com/audit"}
        /health:
          get:
            x-amazon-apigateway-integration: {type: http_proxy, httpMethod: GET, uri: "https://admin.internal.example.com/health"}
      components:
        securitySchemes:
          token-checker:
            type: apiKey
            name: Authorization
            in: header
            x-amazon-apigateway-authtype: custom
            x-amazon-apigateway-authorizer:
              type: token
              authorizerUri: "arn:aws:apigateway:eu-west-1:lambda:path/2015-03-31/functions/arn:aws:lambda:eu-west-1:123456789012:function:check/invocations"
              authorizerResultTtlInSeconds: 300
          sigv4:
            type: apiKey
            name: Authorization
            in: header
            x-amazon-apigateway-authtype: awsSigv4
      """
    When I import it
    Then the import exit code is 1
    And the import report lists "method GET /users" as "not translated"
    And the import report mentions "Lambda authorizer"
    And the import report lists "method GET /audit" as "not translated"
    And the import report mentions "AWS_IAM"
    And the import report lists "method GET /health" as "translated"
    And every imported bundle passes migrate-check
    When I deploy the import to "test"
    And I send GET /users
    Then the response status is 404
