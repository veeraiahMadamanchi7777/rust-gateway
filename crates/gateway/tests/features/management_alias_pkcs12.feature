Feature: Keystore aliases from a PKCS #12 file
  `format=pkcs12`: the file in the `file` field of a `multipart/form-data`
  body, with the `password` field when the file is encrypted.

  Background:
    Given the certificate "gateway-client" from the test CA is kept as "client"
    And the test CA certificate is kept as "ca"
    When I call the management API POST /environments/test/keystores with body:
      """
      {"name": "payments-keystore"}
      """

  # Apigee: reference/apis/apigee/rest/v1/organizations.environments.keystores.aliases/create
  # Apigee: reference/apis/apigee/rest/v1/Alias
  Scenario: A PKCS #12 file with a key and its certificate makes a KEY_CERT alias
    When I call the management API POST /environments/test/keystores/payments-keystore/aliases?alias=p12&format=pkcs12 with the PKCS #12 file of "client" protected by "s3cret"
    Then the management API status is 200
    And the management API JSON at "alias" is "p12"
    And the management API JSON at "type" is "KEY_CERT"
    And the management API JSON at "certsInfo.certInfo" has 1 items
    And the management API JSON at "certsInfo.certInfo[0].subjectAlternativeNames[0]" is "gateway-client"
    When I call the management API GET /environments/test/keystores/payments-keystore/aliases/p12/csr
    Then the management API status is 200

  # Apigee: reference/apis/apigee/rest/v1/organizations.environments.keystores.aliases/create
  Scenario: A PKCS #12 file of a certificate alone makes a CERT alias
    When I call the management API POST /environments/test/keystores/payments-keystore/aliases?alias=ca&format=pkcs12 with the PKCS #12 file of "ca" protected by "s3cret"
    Then the management API status is 200
    And the management API JSON at "type" is "CERT"

  # Apigee: reference/apis/apigee/rest/v1/organizations.environments.keystores.aliases/create
  # Assumed: the reference gives no error for a PKCS #12 file that cannot be read with the password; 400
  @assumed
  Scenario: A PKCS #12 file the password does not open is refused
    When I call the management API POST /environments/test/keystores/payments-keystore/aliases?alias=p12&format=pkcs12 with the form:
      | field    | value          |
      | file     | ${client.cert} |
      | password | s3cret         |
    Then the management API status is 400
    And the management API JSON at "error.status" is "INVALID_ARGUMENT"
