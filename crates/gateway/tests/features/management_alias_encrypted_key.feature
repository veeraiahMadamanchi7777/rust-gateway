Feature: Keystore aliases from an encrypted private key
  `format=keycertfile` with a `keyFile` encrypted with a password
  (PKCS #8) and the `password` field. The key is kept decrypted, which is
  what the runtime reads.

  Background:
    Given the certificate "gateway-client" from the test CA is kept as "client"
    And the key of "client" encrypted with the password "s3cret" is kept as "locked"
    When I call the management API POST /environments/test/keystores with body:
      """
      {"name": "payments-keystore"}
      """

  # Apigee: reference/apis/apigee/rest/v1/organizations.environments.keystores.aliases/create
  Scenario: An encrypted key with its password makes a KEY_CERT alias
    When I call the management API POST /environments/test/keystores/payments-keystore/aliases?alias=locked&format=keycertfile with the form:
      | field    | value          |
      | keyFile  | ${locked.key}  |
      | certFile | ${locked.cert} |
      | password | s3cret         |
    Then the management API status is 200
    And the management API JSON at "type" is "KEY_CERT"
    When I call the management API GET /environments/test/keystores/payments-keystore/aliases/locked/csr
    Then the management API status is 200
    And the management API reply text contains "BEGIN CERTIFICATE REQUEST"

  # Apigee: reference/apis/apigee/rest/v1/organizations.environments.keystores.aliases/create
  # Assumed: the reference gives no error for a wrong or missing password; 400
  @assumed
  Scenario: A wrong or missing password is refused
    When I call the management API POST /environments/test/keystores/payments-keystore/aliases?alias=locked&format=keycertfile with the form:
      | field    | value          |
      | keyFile  | ${locked.key}  |
      | certFile | ${locked.cert} |
      | password | wrong          |
    Then the management API status is 400
    When I call the management API POST /environments/test/keystores/payments-keystore/aliases?alias=locked&format=keycertfile with the form:
      | field    | value          |
      | keyFile  | ${locked.key}  |
      | certFile | ${locked.cert} |
    Then the management API status is 400
    And the management API JSON at "error.status" is "INVALID_ARGUMENT"
