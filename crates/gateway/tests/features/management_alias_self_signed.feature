Feature: Keystore aliases made from a self-signed certificate
  `format=selfsignedcert`: the gateway makes a new private key and a
  certificate signed with it from the `CertificateGenerationSpec` in the
  JSON body.

  Background:
    When I call the management API POST /environments/test/keystores with body:
      """
      {"name": "signing"}
      """

  # Apigee: reference/apis/apigee/rest/v1/organizations.environments.keystores.aliases/create#query-parameters
  # Assumed: the fields of CertificateGenerationSpec are not on the reference page; they are
  # Assumed: Apigee's (alias, keySize, sigAlg, subject, subjectAlternativeDNSNames, certValidityInDays)
  @assumed
  Scenario: selfsignedcert makes a key and a certificate that names its subject
    When I call the management API POST /environments/test/keystores/signing/aliases?format=selfsignedcert with body:
      """
      {"alias": "self-1", "sigAlg": "SHA256withECDSA",
       "subject": {"commonName": "api.example.com", "org": "Example"},
       "subjectAlternativeDNSNames": {"subjectAlternativeName": ["api.example.com", "www.example.com"]},
       "certValidityInDays": "30"}
      """
    Then the management API status is 200
    And the management API JSON at "alias" is "self-1"
    And the management API JSON at "type" is "KEY_CERT"
    And the management API JSON at "certsInfo.certInfo" has 1 items
    And the management API JSON at "certsInfo.certInfo[0].sigAlgName" is "SHA256withECDSA"
    And the management API JSON at "certsInfo.certInfo[0].publicKey" is "EC"
    And the management API JSON at "certsInfo.certInfo[0].subjectAlternativeNames" has 2 items
    And the management API JSON at "certsInfo.certInfo[0].subjectAlternativeNames[1]" is "www.example.com"
    And the management API JSON at "certsInfo.certInfo[0].isValid" is "Yes"
    And the management API JSON at "certsInfo.certInfo[0].expiryDate" is "certsInfo.certInfo[0].validFrom" plus 2592000000

  # Apigee: reference/apis/apigee/rest/v1/organizations.environments.keystores.aliases/create#query-parameters
  # Assumed: the defaults of CertificateGenerationSpec are not on the reference page; an RSA
  # Assumed: key of 2048 bits signed with SHA256withRSA, valid for 365 days, as Apigee's tools
  @assumed
  Scenario: The alias may be named in the query, and the defaults are an RSA key and a year
    When I call the management API POST /environments/test/keystores/signing/aliases?format=selfsignedcert&alias=self-2 with body:
      """
      {"subject": {"commonName": "self-2.example.com"}}
      """
    Then the management API status is 200
    And the management API JSON at "alias" is "self-2"
    And the management API JSON at "certsInfo.certInfo[0].sigAlgName" is "SHA256withRSA"
    And the management API JSON at "certsInfo.certInfo[0].publicKey" is "RSA"
    And the management API JSON at "certsInfo.certInfo[0].expiryDate" is "certsInfo.certInfo[0].validFrom" plus 31536000000
    When I call the management API GET /environments/test/keystores/signing/aliases/self-2/csr
    Then the management API status is 200

  @assumed
  # Assumed: the reference gives no error for a spec it cannot follow; 400 for an unknown sigAlg or no alias
  Scenario: A signature algorithm the gateway does not know, or no alias, is refused
    When I call the management API POST /environments/test/keystores/signing/aliases?format=selfsignedcert with body:
      """
      {"alias": "self-3", "sigAlg": "MD5withRSA", "subject": {"commonName": "x"}}
      """
    Then the management API status is 400
    When I call the management API POST /environments/test/keystores/signing/aliases?format=selfsignedcert with body:
      """
      {"subject": {"commonName": "x"}}
      """
    Then the management API status is 400
