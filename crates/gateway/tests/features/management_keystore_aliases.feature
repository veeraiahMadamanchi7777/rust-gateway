Feature: Keystore aliases through the management API
  `environments/{env}/keystores/{keystore}/aliases`: a certificate, or a key
  and certificate, uploaded as PEM files (`format=keycertfile`); get, list,
  the certificate, a CSR, update of the certificate, delete.

  Background:
    Given the certificate "gateway-client" from the test CA is kept as "client"
    And the test CA certificate is kept as "ca"
    When I call the management API POST /environments/test/keystores with body:
      """
      {"name": "payments-keystore"}
      """

  # Apigee: reference/apis/apigee/rest/v1/organizations.environments.keystores.aliases/create#query-parameters
  # Apigee: reference/apis/apigee/rest/v1/Alias
  Scenario: keycertfile with a key and a certificate makes a KEY_CERT alias
    When I call the management API POST /environments/test/keystores/payments-keystore/aliases?alias=client-1&format=keycertfile with the form:
      | field    | value          |
      | keyFile  | ${client.key}  |
      | certFile | ${client.cert} |
    Then the management API status is 200
    And the management API JSON at "alias" is "client-1"
    And the management API JSON at "type" is "KEY_CERT"
    And the management API JSON at "certsInfo.certInfo" has 1 items
    And the management API JSON at "certsInfo.certInfo[0].subjectAlternativeNames[0]" is "gateway-client"
    And the management API JSON at "certsInfo.certInfo[0].isValid" is "Yes"
    And the management API JSON at "certsInfo.certInfo[0].version" is "3"

  # Apigee: reference/apis/apigee/rest/v1/organizations.environments.keystores.aliases/create
  Scenario: For a truststore the keyFile is left out, which makes a CERT alias
    When I call the management API POST /environments/test/keystores/payments-keystore/aliases?alias=ca&format=keycertfile with the form:
      | field    | value      |
      | certFile | ${ca.cert} |
    Then the management API status is 200
    And the management API JSON at "type" is "CERT"

  # Apigee: reference/apis/apigee/rest/v1/organizations.environments.keystores.aliases/create
  Scenario: A certificate followed by its chain is one alias with a chain of certificates
    When I call the management API POST /environments/test/keystores/payments-keystore/aliases?alias=client-1&format=keycertfile with the form:
      | field    | value                     |
      | keyFile  | ${client.key}             |
      | certFile | ${client.cert}${ca.cert}  |
    Then the management API status is 200
    And the management API JSON at "certsInfo.certInfo" has 2 items

  # Apigee: reference/apis/apigee/rest/v1/organizations.environments.keystores.aliases/create#query-parameters
  Scenario: A chain without a newline between its certificates is refused by default
    Given the chain of "client" and "ca" without a newline between them is kept as "glued"
    When I call the management API POST /environments/test/keystores/payments-keystore/aliases?alias=client-1&format=keycertfile with the form:
      | field    | value         |
      | keyFile  | ${client.key} |
      | certFile | ${glued}      |
    Then the management API status is 400
    And the management API JSON at "error.status" is "INVALID_ARGUMENT"

  # Apigee: reference/apis/apigee/rest/v1/organizations.environments.keystores.aliases/create#query-parameters
  Scenario: ignoreNewlineValidation accepts a chain without a newline between its certificates
    Given the chain of "client" and "ca" without a newline between them is kept as "glued"
    When I call the management API POST /environments/test/keystores/payments-keystore/aliases?alias=client-1&format=keycertfile&ignoreNewlineValidation=true with the form:
      | field    | value         |
      | keyFile  | ${client.key} |
      | certFile | ${glued}      |
    Then the management API status is 200
    And the management API JSON at "certsInfo.certInfo" has 2 items

  # Apigee: reference/apis/apigee/rest/v1/organizations.environments.keystores.aliases/create#query-parameters
  Scenario: An expired certificate is refused unless ignoreExpiryValidation is true
    Given an expired certificate from the test CA is kept as "old"
    When I call the management API POST /environments/test/keystores/payments-keystore/aliases?alias=old&format=keycertfile with the form:
      | field    | value       |
      | keyFile  | ${old.key}  |
      | certFile | ${old.cert} |
    Then the management API status is 400
    When I call the management API POST /environments/test/keystores/payments-keystore/aliases?alias=old&format=keycertfile&ignoreExpiryValidation=true with the form:
      | field    | value       |
      | keyFile  | ${old.key}  |
      | certFile | ${old.cert} |
    Then the management API status is 200
    And the management API JSON at "certsInfo.certInfo[0].isValid" is "No"

  @assumed
  # Assumed: format is documented as required and alias as required for keycertfile; the status of a missing one is not given, 400
  Scenario: format and alias are required
    When I call the management API POST /environments/test/keystores/payments-keystore/aliases?alias=client-1 with the form:
      | field    | value          |
      | certFile | ${client.cert} |
    Then the management API status is 400
    When I call the management API POST /environments/test/keystores/payments-keystore/aliases?format=keycertfile with the form:
      | field    | value          |
      | certFile | ${client.cert} |
    Then the management API status is 400

  @gateway-only
  Scenario: The pkcs12 and selfsignedcert formats are refused by name
    When I call the management API POST /environments/test/keystores/payments-keystore/aliases?alias=p&format=pkcs12 with the form:
      | field | value          |
      | file  | ${client.cert} |
    Then the management API status is 400
    And the management API JSON at "error.message" is "format `pkcs12` is not supported: upload the key and certificate as PEM files with format=keycertfile"
    When I call the management API POST /environments/test/keystores/payments-keystore/aliases?alias=s&format=selfsignedcert with body:
      """
      {"alias": "s", "subject": {"commonName": "self"}}
      """
    Then the management API status is 400
    And the management API JSON at "error.message" is "format `selfsignedcert` is not supported: upload the key and certificate as PEM files with format=keycertfile"

  @assumed
  # Assumed: the reference gives no errors for aliases; a taken alias is 409, an unknown keystore 404
  Scenario: An alias is taken once, and only in a keystore that exists
    When I call the management API POST /environments/test/keystores/payments-keystore/aliases?alias=ca&format=keycertfile with the form:
      | field    | value      |
      | certFile | ${ca.cert} |
    And I call the management API POST /environments/test/keystores/payments-keystore/aliases?alias=ca&format=keycertfile with the form:
      | field    | value      |
      | certFile | ${ca.cert} |
    Then the management API status is 409
    When I call the management API POST /environments/test/keystores/missing/aliases?alias=ca&format=keycertfile with the form:
      | field    | value      |
      | certFile | ${ca.cert} |
    Then the management API status is 404

  # Apigee: reference/apis/apigee/rest/v1/organizations.environments.keystores.aliases/get#response-body
  # Apigee: reference/apis/apigee/rest/v1/organizations.environments.keystores.aliases/list#response-body
  Scenario: An alias can be read, and the aliases listed
    When I call the management API POST /environments/test/keystores/payments-keystore/aliases?alias=ca&format=keycertfile with the form:
      | field    | value      |
      | certFile | ${ca.cert} |
    And I call the management API GET /environments/test/keystores/payments-keystore/aliases/ca
    Then the management API status is 200
    And the management API JSON at "alias" is "ca"
    And the management API JSON at "type" is "CERT"
    When I call the management API GET /environments/test/keystores/payments-keystore/aliases
    Then the management API status is 200
    And the management API JSON at "[0]" is "ca"

  @assumed
  # Assumed: getCertificate's body is "defined by the method" and not shown; the PEM text of the alias's certificates here
  # Apigee: reference/apis/apigee/rest/v1/organizations.environments.keystores.aliases/getCertificate
  Scenario: getCertificate returns the certificate in PEM form
    When I call the management API POST /environments/test/keystores/payments-keystore/aliases?alias=client-1&format=keycertfile with the form:
      | field    | value          |
      | keyFile  | ${client.key}  |
      | certFile | ${client.cert} |
    And I call the management API GET /environments/test/keystores/payments-keystore/aliases/client-1/certificate
    Then the management API status is 200
    And the management API reply text is "${client.cert}"

  # Apigee: reference/apis/apigee/rest/v1/organizations.environments.keystores.aliases/csr
  Scenario: csr generates a PKCS #10 request for the alias's private key
    When I call the management API POST /environments/test/keystores/payments-keystore/aliases?alias=client-1&format=keycertfile with the form:
      | field    | value          |
      | keyFile  | ${client.key}  |
      | certFile | ${client.cert} |
    And I call the management API GET /environments/test/keystores/payments-keystore/aliases/client-1/csr
    Then the management API status is 200
    And the management API reply text contains "-----BEGIN CERTIFICATE REQUEST-----"

  @assumed
  # Assumed: the reference does not say what csr does for an alias without a private key; 400
  Scenario: csr is refused for an alias that holds no key
    When I call the management API POST /environments/test/keystores/payments-keystore/aliases?alias=ca&format=keycertfile with the form:
      | field    | value      |
      | certFile | ${ca.cert} |
    And I call the management API GET /environments/test/keystores/payments-keystore/aliases/ca/csr
    Then the management API status is 400

  @assumed
  # Assumed: update's body is HttpBody without a named field; the certificate is the request body itself (PEM text)
  # Apigee: reference/apis/apigee/rest/v1/organizations.environments.keystores.aliases/update
  Scenario: update replaces the certificate of an alias and keeps its key
    Given the certificate "gateway-client-2" from the test CA is kept as "renewed"
    When I call the management API POST /environments/test/keystores/payments-keystore/aliases?alias=client-1&format=keycertfile with the form:
      | field    | value          |
      | keyFile  | ${client.key}  |
      | certFile | ${client.cert} |
    And I call the management API PUT /environments/test/keystores/payments-keystore/aliases/client-1?ignoreExpiryValidation=false with the text:
      """
      ${renewed.cert}
      """
    Then the management API status is 200
    And the management API JSON at "type" is "KEY_CERT"
    And the management API JSON at "certsInfo.certInfo[0].subjectAlternativeNames[0]" is "gateway-client-2"

  @assumed
  # Assumed: ignoreExpiryValidation is documented as required for update; the status when it is missing is not given, 400
  Scenario: update without ignoreExpiryValidation is refused
    When I call the management API POST /environments/test/keystores/payments-keystore/aliases?alias=ca&format=keycertfile with the form:
      | field    | value      |
      | certFile | ${ca.cert} |
    And I call the management API PUT /environments/test/keystores/payments-keystore/aliases/ca with the text:
      """
      ${ca.cert}
      """
    Then the management API status is 400

  # Apigee: reference/apis/apigee/rest/v1/organizations.environments.keystores.aliases/delete#response-body
  Scenario: Deleting an alias returns it, and it is gone
    When I call the management API POST /environments/test/keystores/payments-keystore/aliases?alias=ca&format=keycertfile with the form:
      | field    | value      |
      | certFile | ${ca.cert} |
    And I call the management API DELETE /environments/test/keystores/payments-keystore/aliases/ca
    Then the management API status is 200
    And the management API JSON at "alias" is "ca"
    When I call the management API GET /environments/test/keystores/payments-keystore/aliases/ca
    Then the management API status is 404
