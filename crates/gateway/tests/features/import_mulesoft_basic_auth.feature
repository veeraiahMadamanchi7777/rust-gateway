# MuleSoft's Basic Authentication: Simple policy (`http-basic-authentication-flex`)
# becomes the Apigee pattern for it (gap G2 in docs/design/MIGRATION-KITS.md):
# BasicAuthentication decodes the header, KeyValueMapOperations reads the
# expected credentials from a key value map, and RaiseFault answers 401.
# Expected values come from MuleSoft's documentation source, cited by page.
@kit-mulesoft
Feature: import mulesoft translates simple basic authentication

  # MuleSoft: flex-local-configuration-reference-guide.adoc (Inline Configuration Example: http-basic-authentication-flex with username chris and password admin)
  # MuleSoft: policies-included-basic-auth-simple.adoc (401 - invalid credentials in HTTP APIs; on an error the policy returns a WWW-Authenticate header)
  @jump-mulesoft-http-basic-authentication
  Scenario: The documented inline example asks for chris and admin
    Given this MuleSoft export:
      """
      apiVersion: gateway.mulesoft.com/v1alpha1
      kind: ApiInstance
      metadata:
        name: api-example
      spec:
        address: http://0.0.0.0:8080
        services:
          api-example:
            address: https://api.internal.example.com:443/
            routes:
              - rules:
                  - path: /api(/users/.*)
                  - path: /api(/comments/.*)
                config:
                  destinationPath: /v1/apps
        policies:
          - policyRef:
              name: http-basic-authentication-flex
            config:
              username: chris
              password: admin
      """
    When I import it
    Then the import exit code is 0
    And the import report lists "policy http-basic-authentication (API instance api-example, proxy api-example)" as "translated"
    And the import report lists "policy http-basic-authentication (API instance api-example, proxy api-example-api-example)" as "translated"
    And every imported bundle passes migrate-check
    And no imported bundle contains "admin"
    And the imported file "config/env/test/kvms.json" contains "admin"
    When I deploy the import to "test"
    And I send GET /api/users/1 with headers:
      | name          | value              |
      | Authorization | Basic Y2hyaXM6YWRtaW4= |
    Then the response status is 200
    And the backend received a request with path "/v1/apps/users/1"
    When I send GET /api/users/1 with headers:
      | name          | value                  |
      | Authorization | Basic Y2hyaXM6d3Jvbmc= |
    Then the response status is 401
    And the response header "WWW-Authenticate" is present
    When I send GET /api/comments/2
    Then the response status is 401
    And the response header "WWW-Authenticate" is present
    And the backend received 1 request

  # MuleSoft: flex-local-configuration-reference-guide.adoc (Environment Variables for Policy Bindings: $USERNAME and $PASSWORD)
  @jump-mulesoft-http-basic-authentication
  Scenario: Credentials given as the gateway's environment variables are stated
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
        - policyRef:
            name: http-basic-authentication-flex
          config:
            username: $USERNAME
            password: $PASSWORD
      """
    When I import it
    Then the import exit code is 0
    And the import report lists "policy http-basic-authentication (API instance orders)" as "approximated"
    And the import report mentions "the environment variable `$PASSWORD`"
    And every imported bundle passes migrate-check
