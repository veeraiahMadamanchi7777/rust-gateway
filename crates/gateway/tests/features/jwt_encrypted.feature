Feature: Encrypted JWT (JWE) in GenerateJWT, VerifyJWT and DecodeJWT
  GenerateJWT with <Algorithms> encrypts the claims; VerifyJWT with
  <Algorithms> decrypts and checks them; DecodeJWT reads only the
  unencrypted header. The keys are put in flow variables by AM-Keys.

  Background:
    Given this Apigee XML:
      """
      <APIProxy name="jwe" revision="1"/>
      """
    And this proxy endpoint XML:
      """
      <ProxyEndpoint name="default">
        <PreFlow><Request><Step><Name>AM-Keys</Name></Step></Request></PreFlow>
        <Flows>
          <Flow name="generate">
            <Request><Step><Name>GJ-1</Name></Step></Request>
            <Response><Step><Name>AM-Token</Name></Step></Response>
            <Condition>proxy.pathsuffix MatchesPath "/generate"</Condition>
          </Flow>
          <Flow name="verify">
            <Request><Step><Name>VJ-1</Name></Step></Request>
            <Response><Step><Name>AM-Claims</Name></Step></Response>
            <Condition>proxy.pathsuffix MatchesPath "/verify"</Condition>
          </Flow>
          <Flow name="decode">
            <Request><Step><Name>DJ-1</Name></Step></Request>
            <Response><Step><Name>AM-Decoded</Name></Step></Response>
            <Condition>proxy.pathsuffix MatchesPath "/decode"</Condition>
          </Flow>
        </Flows>
        <HTTPProxyConnection><BasePath>/jwe</BasePath></HTTPProxyConnection>
        <RouteRule name="noroute"/>
      </ProxyEndpoint>
      """
    And this policy XML:
      """
      <AssignMessage name="AM-Keys">
        <AssignTo createNew="false" type="request"/>
          <AssignVariable><Name>private.rsa_private</Name><Value>-----BEGIN PRIVATE KEY-----
      MIIEvQIBADANBgkqhkiG9w0BAQEFAASCBKcwggSjAgEAAoIBAQDLNxxQHvJPIEiS
      ISbWt3/p07ysooekBS0QGboAn8bOSAFL0CNyUG0LGYLaud7K4j7FAeFF+8r9Jez8
      CUEuBWrXiUP3Xs/uxILXueeccsFPJYB+17q1D+2pLvQtdB9qO1/AvzEOhsCCzldB
      959KeL8G7tCndvTpCpFXcNqqlFJMkRi+lbmRJp8m6N6GbxuUVrMrDKvoLIt7uT2d
      m9R8Z06/scEP6FTOCiR/62966a3ueI7muaXgCdBvSQzBNUkqTX4+xFOTPMRzGkbG
      BtQ1hXiqLPBIEQItS7NKbTyV12WzgkgFIYnZ7x7VUM5Ud1eCqWhc+9mwUzMr778H
      8EB/OPxxAgMBAAECggEAAQca9SgVPoRwYqHB+KVniLPCDv1t+GzGFQy+Jeu6uY2B
      xY9kjirqiCeYnlUIDmBjSVcay5InsLzOAw+5VmVBKQAxb8Gj8AHcvcs/LHfETcC7
      djmnhFozo3+cImjazmcP36fJOEcmgl0SXKrf1TDqGeoXG0TwBMC8NtiPinFFqd3O
      32GDK+C+rp5sgECv5HImi4jAJd7P1HhWsVZrLa64DwXD1y3mS4jCQt+/2ooV+i7m
      xDOh+TdOpUenxUa4H/4JiAOFRRgd2HOla5smoacgWVvIDEoja3oJYfbNvL3MkMoc
      /siMOOsbpQ8AJMxKQxwBXOvwaYuZhXskk82zge/GIQKBgQD53VPa0KZea6mjgyY+
      Q/KIPKDNPxKjD6r7PEcYigU3YDbWzuzH+i+01Wh5ibSfso1fouo5gClzjzkDUtS6
      2LjLUWimft3uqaq1a39iKvRKKFrFXAQ8WYoRqLtLzVxwe/kSN8Jypw+TJH/PBHw5
      0HAAutQwafKEgcCYIePe8OmdoQKBgQDQNIqLVJ93NSp88K2EyshbNhu/M2KEF6x+
      irdoLiCTgRtSvLfWkyMdmh9zYL9X8pWgJ1kuZDJ9c2/XG+HC4o1Wf+D6lhohfsJe
      QLOu+S13GWc5md6UmMurBHNsGyofKWYYNIYCjFMWkiMMlmA3cw89x05WemPe0OPO
      m0zoDgPM0QKBgAQrw6iVbxGIbo6CM/M6IyRPDsgeU2tRaaNEAFPSif/ApWm0jpNQ
      A9fa8CGHQPKhgmakS5CmKQr6yxLZIR/1WjBarYqJ955ySp04rCmxWd6bCdjdjlyL
      ihh9XpMHXJGsIB5DvAU58LKeG1wTUReN+TCp7bzZJ+k6WUKw3iLslpnBAoGBAJ3m
      GuQL61wWoABc7tt0hnpWELjymVYgNhtJzEpgISh8k2It6SX8NHdwuUVhK/vg54Ss
      EsBSENB/SWRTquWHtzTQiqjASVT5syKT4zFhnA9k3poajWkYb+1k1Lw55bn4RYs5
      2h/4l9LYRWh4asPiqL5rdoezDiafOQUpVivu5QbhAoGAESQNLEOVgxb3Fskgt72A
      pgDQm+T+NffAi6+IIrKWH1Ibd/b8D0OM7d7xC1v2F9JKUBOK9V8bQ9l8xr3ahKmj
      BcMYvIZ4gShh6XZini1oOF4EfmK6S6C8TXkkdszPUPHROmvocUQbmeA0HKMaFD/P
      Z5Fcxv76d4foKefhwWmnSJ8=
      -----END PRIVATE KEY-----</Value></AssignVariable>
          <AssignVariable><Name>public.rsa_public</Name><Value>-----BEGIN PUBLIC KEY-----
      MIIBIjANBgkqhkiG9w0BAQEFAAOCAQ8AMIIBCgKCAQEAyzccUB7yTyBIkiEm1rd/
      6dO8rKKHpAUtEBm6AJ/GzkgBS9AjclBtCxmC2rneyuI+xQHhRfvK/SXs/AlBLgVq
      14lD917P7sSC17nnnHLBTyWAfte6tQ/tqS70LXQfajtfwL8xDobAgs5XQfefSni/
      Bu7Qp3b06QqRV3DaqpRSTJEYvpW5kSafJujehm8blFazKwyr6CyLe7k9nZvUfGdO
      v7HBD+hUzgokf+tveumt7niO5rml4AnQb0kMwTVJKk1+PsRTkzzEcxpGxgbUNYV4
      qizwSBECLUuzSm08lddls4JIBSGJ2e8e1VDOVHdXgqloXPvZsFMzK++/B/BAfzj8
      cQIDAQAB
      -----END PUBLIC KEY-----</Value></AssignVariable>
          <AssignVariable><Name>public.rsa_certificate</Name><Value>-----BEGIN CERTIFICATE-----
      MIIDCTCCAfGgAwIBAgIUdS8uAqUdyaFJRfJq+wZcASjaJxQwDQYJKoZIhvcNAQEL
      BQAwEzERMA8GA1UEAwwIandlLXRlc3QwIBcNMjYxMjAxMTUyMjUwWhgPMjEyNjEx
      MDcxNTIyNTBaMBMxETAPBgNVBAMMCGp3ZS10ZXN0MIIBIjANBgkqhkiG9w0BAQEF
      AAOCAQ8AMIIBCgKCAQEAyzccUB7yTyBIkiEm1rd/6dO8rKKHpAUtEBm6AJ/GzkgB
      S9AjclBtCxmC2rneyuI+xQHhRfvK/SXs/AlBLgVq14lD917P7sSC17nnnHLBTyWA
      fte6tQ/tqS70LXQfajtfwL8xDobAgs5XQfefSni/Bu7Qp3b06QqRV3DaqpRSTJEY
      vpW5kSafJujehm8blFazKwyr6CyLe7k9nZvUfGdOv7HBD+hUzgokf+tveumt7niO
      5rml4AnQb0kMwTVJKk1+PsRTkzzEcxpGxgbUNYV4qizwSBECLUuzSm08lddls4JI
      BSGJ2e8e1VDOVHdXgqloXPvZsFMzK++/B/BAfzj8cQIDAQABo1MwUTAdBgNVHQ4E
      FgQUdS/MdtCuI8bgMkWsXTP3OHDJFr8wHwYDVR0jBBgwFoAUdS/MdtCuI8bgMkWs
      XTP3OHDJFr8wDwYDVR0TAQH/BAUwAwEB/zANBgkqhkiG9w0BAQsFAAOCAQEAQU7j
      n/W3XvCoQKmFyfJUQc68LTWpxYaBV4xkVJVPia0DCg2WOvmKfPFd3lOhkrgg2NqN
      vqLmx3lb+DlYfx666VYyPe0/R5zYth2ZqIu5hozrwTNOs134/K5Imb+Q9M5Luh0n
      C+GgfrodDXkb2Mp47CEVXuNTsKR99dH5SQ94xDqSF4Ite+uZ+F5evpB5Qqy+zXts
      SXrd8+9M93PH2QfegnClIU3yvb7mdYYnFyH3MmhHtkLFbFyOhpxqqjy031pR4vnP
      D+DfxcWurxm+INSE1STyOVpY+Tc/+DRZ+OlNoeaDZF+Kr4LUtt1RIvLoz4jD7ZYf
      DZ/dUQPvhfsShtvHjQ==
      -----END CERTIFICATE-----</Value></AssignVariable>
          <AssignVariable><Name>private.rsa_encrypted</Name><Value>-----BEGIN ENCRYPTED PRIVATE KEY-----
      MIIFLTBXBgkqhkiG9w0BBQ0wSjApBgkqhkiG9w0BBQwwHAQIFFzmQB5kQ88CAggA
      MAwGCCqGSIb3DQIJBQAwHQYJYIZIAWUDBAEqBBC7HTYaRMhuzGBj1E+imnuMBIIE
      0GXbCogxZDwEetGvPZZ8BWJbFKgCaY1M/z02TNaVVZV97oAE9SplCTDmpnqZLySL
      7yQOYmrwI4IviLNKvB9PBRizudC204yoqUnFkabNWH+8lSUGXKJeNbbHhQ1eCc+c
      cWXnZvwwrUyjcSa1CmXB9s6QDe5xDhU0Z5UnEpArGiYDCKL60wZM8u165598HDBg
      B7UIHmbH7Ueu1PwTDuciYBnuJtf/QQyP7UUB4Db4d0yiRDneJg1hWBNy+aUpPhyF
      qZ4jLM7R0Ko89McYQtODPlQyKad1tw9zdVcOvFr23VVKcgMOwJKn5bOTsu7yKFez
      VroKquJakxMWNRWXF+m/lkKCXrnzEZvKBakp1Xc8zuH4b4Z+22XIOzKumYnAap3r
      17FMIfw8IiS8tlyzZF5ZCc9xvPM46AxCnvIP8y4R97Q2KWnzDzILRGUmP0F1L5f5
      UTgZwKwhS6v/CsQjaYOArL15W4e03TZgQw5NCHU65UPyexywkVag5Epc1Nzlt67z
      E1FcWacUF1cgja9P5L89vZGufRs/tsW8FQy92rwcOO2syFcQi+LqBucAIgBrcNLR
      FnVsMX7KDnc4Shbceb8PkkAcH23O9KXQRNawFPEH/KN0WAzyRKJGcQymO0FWFfDE
      ENEV7vSyBWnNsXz1E1OMicY3EsXtnR76EcZMds5d/tqsPMz37LPNriqhNtlIQ7zY
      kDvzT7RusxaU9glf2z+XhUD8oS7TYF9S9LBKmdDJOFfTh7Lr035jNxDJxcf23vRz
      G6nAG/9xZZc1J2MRNxLJpghgkHgQQfOzbQ/EcP1lL0BivfBZw4x6OFrFcxc+K+wE
      zVkC4TG2DR9aaHiyAYnnUOTlERaG8pZr6ea1DpArDojo2mnIjtxlWsY87lJbksE6
      eiChoJg4fFNLC2izg5QhDzyMbQrSkX4Br+o7nGX/XwBIi8ANmcvgbcJddm+JPBB+
      taMKPhqOQjFGg9JnW2CFjDKoQf7kzkb/ls/ifcoOHuC+Z3NmrP78BviIZpP3zSyr
      AQ0V/q+OAtvrsWQeii18nSDdyWyUtEk9hOJcayKWDeyT5d+L65vDFjtXRKwS302F
      izwkdrUR/W1ZwNpKdfZOX5VsXKblZrdLe8kTKLLNYqAR0vtNxTHa70h2bOxb8LV6
      iLKY1ZBHLksyyQvi64x+omXOZP0R2MhkecqKWAP2JvdIjHH/A1U6i62i9VoLQvSZ
      R79SM2CSyt3b+OYDyb3ncG6wK0KWbdGBTM9JUcS/ov/c0jsAPZ79KirYjiG2ZaN6
      frRRTnU7i91TnoXtZbMPdkfn2CjOIUv0sM7hputeE5QeX4PpwUV4XBwFT+i9Uvh3
      8ct3AKTrUQOIIL/bMFHimVSqbq4y38/H5FPlo8gwYSlzt2uAhwCd38O3wIbgdilu
      y1ufIvbTq/qKsqCO62obN9H86xKp9cb9aXLGc56AzBiziMpR5d/oCLRI7IxP/utI
      kn4H/blgod64GksGl+wgB3WwINlBRvEkFenK7iWFMWz4tzfsL5OyBFPD8uWYslze
      Wv5KMY4f9fD0C0ZmFxsLhShIRCitD+0/0/Eelopbo/ue7h9XdwAxV3Wq1n+kh4m2
      kBoCli9d/9Cpbvzi/cOoZ0a/pCtaQlSSw4EHPvH3hIwt
      -----END ENCRYPTED PRIVATE KEY-----</Value></AssignVariable>
          <AssignVariable><Name>private.rsa_password</Name><Value>Secret123</Value></AssignVariable>
          <AssignVariable><Name>private.ec_private</Name><Value>-----BEGIN PRIVATE KEY-----
      MIGHAgEAMBMGByqGSM49AgEGCCqGSM49AwEHBG0wawIBAQQgX4LSqVhmAlDDVgV3
      ThT2+IrfRoYCmMntsHpaa5XncMqhRANCAAQAZAk7LsWUxX3H+0Sosjs9QzHHIFoU
      lbYFJ/cC3nHzEHZy/T5tT37EvPRQ0Zv5qhD+muh3c6xtjfJWDynMBK2+
      -----END PRIVATE KEY-----</Value></AssignVariable>
          <AssignVariable><Name>public.ec_public</Name><Value>-----BEGIN PUBLIC KEY-----
      MFkwEwYHKoZIzj0CAQYIKoZIzj0DAQcDQgAEAGQJOy7FlMV9x/tEqLI7PUMxxyBa
      FJW2BSf3At5x8xB2cv0+bU9+xLz0UNGb+aoQ/prod3OsbY3yVg8pzAStvg==
      -----END PUBLIC KEY-----</Value></AssignVariable>
          <AssignVariable><Name>public.ec384_public</Name><Value>-----BEGIN PUBLIC KEY-----
      MHYwEAYHKoZIzj0CAQYFK4EEACIDYgAEObNfIAdrd61WHmAganiv4OFiS+kn0FPy
      OEtZgI2fQjdkebZB0R/OS8NDYCgijIJx75l342PBMmpEe60+OWLg3E1/FaPF/qJ8
      5M/+YCVtP/StGRfUCKqQgYWdDiXCRstl
      -----END PUBLIC KEY-----</Value></AssignVariable>
          <AssignVariable><Name>private.key128</Name><Value>23002ed74b844cb0919b7c7b33d6ad38</Value></AssignVariable>
          <AssignVariable><Name>private.key192</Name><Value>03104554c74dd6b275604805b66c21456972f64982d222ac</Value></AssignVariable>
          <AssignVariable><Name>private.key256</Name><Value>2948c5055859656ff8c93480d9fc9649d460e2464203128b2ca0dde88907d40c</Value></AssignVariable>
          <AssignVariable><Name>private.cek512</Name><Value>3e1f53a7a841e6f12d892084b90ce7c47bdaae7daea697ea3f1874b756c6447976a405b68d50f1da85248797171b7a6b3d22281b0c482201deba488a255785c4</Value></AssignVariable>
          <AssignVariable><Name>private.cek256</Name><Value>+bcnq2g3WALuK1xYQvxB5SucnsMNhJ+xrT3C2mkB178=</Value></AssignVariable>
          <AssignVariable><Name>private.password</Name><Value>correct horse battery staple</Value></AssignVariable>
      </AssignMessage>
      """
    And this policy XML:
      """
      <AssignMessage name="AM-Token">
        <Set>
          <Payload contentType="application/json">{"token":"{jwt.GJ-1.generated_jwt}"}</Payload>
          <StatusCode>200</StatusCode>
        </Set>
        <AssignTo createNew="true" type="response"/>
      </AssignMessage>
      """
    And this policy XML:
      """
      <AssignMessage name="AM-Claims">
        <Set>
          <Payload contentType="application/json">{"valid":"{jwt.VJ-1.valid}","sub":"{jwt.VJ-1.claim.subject}","iss":"{jwt.VJ-1.decoded.claim.iss}","alg":"{jwt.VJ-1.header.algorithm}","enc":"{jwt.VJ-1.decoded.header.enc}","kid":"{jwt.VJ-1.header.kid}","zip":"{jwt.VJ-1.decoded.header.zip}","moniker":"{jwt.VJ-1.decoded.header.moniker}","role":"{jwt.VJ-1.decoded.claim.role}","expired":"{jwt.VJ-1.is_expired}"}</Payload>
          <StatusCode>200</StatusCode>
        </Set>
        <IgnoreUnresolvedVariables>true</IgnoreUnresolvedVariables>
        <AssignTo createNew="true" type="response"/>
      </AssignMessage>
      """
    And this policy XML:
      """
      <AssignMessage name="AM-Decoded">
        <Set>
          <Payload contentType="application/json">{"alg":"{jwt.DJ-1.header.algorithm}","enc":"{jwt.DJ-1.decoded.header.enc}","sub":"{jwt.DJ-1.claim.subject}","names":"{jwt.DJ-1.payload-claim-names}"}</Payload>
          <StatusCode>200</StatusCode>
        </Set>
        <IgnoreUnresolvedVariables>true</IgnoreUnresolvedVariables>
        <AssignTo createNew="true" type="response"/>
      </AssignMessage>
      """
    And this policy XML:
      """
      <DecodeJWT name="DJ-1">
        <Source>request.header.jwt</Source>
      </DecodeJWT>
      """
    And a GenerateJWT policy "GJ-1" holding "<Algorithms><Key>A256KW</Key><Content>A256GCM</Content></Algorithms><SecretKey encoding='hex'><Value ref='private.key256'/></SecretKey><Subject>ada</Subject>"
    And a VerifyJWT policy "VJ-1" holding "<Algorithms><Key>A256KW</Key></Algorithms><SecretKey encoding='hex'><Value ref='private.key256'/></SecretKey><Source>request.header.jwt</Source>"

  # Apigee: reference/policies/generate-jwt-policy#setting-the-key-elements-for-an-encrypted-jwt
  # Apigee: reference/policies/verify-jwt-policy#setting-the-key-elements-to-verify-an-encrypted-jwt
  # Apigee: reference/policies/jwt-policies-overview#encryption-algorithms
  Scenario Outline: A JWT encrypted by GenerateJWT is decrypted by VerifyJWT, for every documented algorithm
    Given a GenerateJWT policy "GJ-1" holding "<generate>"
    And a VerifyJWT policy "VJ-1" holding "<verify>"
    And the inline bundle is deployed to "test"
    When I send GET /jwe/generate
    Then the response status is 200
    Given the response JSON at "token" is kept as "token"
    When I send GET /jwe/verify with headers:
      | jwt | ${token} |
    Then the response status is 200
    And the response JSON at "valid" is "true"
    And the response JSON at "sub" is "ada"
    And the response JSON at "alg" is "<key>"
    And the response JSON at "enc" is "<content>"

    Examples:
      | key                | content       | generate                                                                                 | verify                                                                                   |
      | RSA-OAEP-256 | A128GCM | <Algorithms><Key>RSA-OAEP-256</Key><Content>A128GCM</Content></Algorithms><PublicKey><Value ref="public.rsa_public"/></PublicKey><Subject>ada</Subject><Issuer>urn://apigee</Issuer><ExpiresIn>1h</ExpiresIn> | <Algorithms><Key>RSA-OAEP-256</Key><Content>A128GCM</Content></Algorithms><PrivateKey><Value ref="private.rsa_private"/></PrivateKey><Subject>ada</Subject><Issuer>urn://apigee</Issuer><Source>request.header.jwt</Source> |
      | RSA-OAEP-256 | A256CBC-HS512 | <Algorithms><Key>RSA-OAEP-256</Key><Content>A256CBC-HS512</Content></Algorithms><PublicKey><Certificate ref="public.rsa_certificate"/></PublicKey><Subject>ada</Subject><Issuer>urn://apigee</Issuer><ExpiresIn>1h</ExpiresIn> | <Algorithms><Key>RSA-OAEP-256</Key><Content>A256CBC-HS512</Content></Algorithms><PrivateKey><Value ref="private.rsa_encrypted"/><Password ref="private.rsa_password"/></PrivateKey><Subject>ada</Subject><Issuer>urn://apigee</Issuer><Source>request.header.jwt</Source> |
      | ECDH-ES | A256GCM | <Algorithms><Key>ECDH-ES</Key><Content>A256GCM</Content></Algorithms><PublicKey><Value ref="public.ec_public"/></PublicKey><Subject>ada</Subject><Issuer>urn://apigee</Issuer><ExpiresIn>1h</ExpiresIn> | <Algorithms><Key>ECDH-ES</Key><Content>A256GCM</Content></Algorithms><PrivateKey><Value ref="private.ec_private"/></PrivateKey><Subject>ada</Subject><Issuer>urn://apigee</Issuer><Source>request.header.jwt</Source> |
      | ECDH-ES+A128KW | A128CBC-HS256 | <Algorithms><Key>ECDH-ES+A128KW</Key><Content>A128CBC-HS256</Content></Algorithms><PublicKey><Value ref="public.ec_public"/></PublicKey><Subject>ada</Subject><Issuer>urn://apigee</Issuer><ExpiresIn>1h</ExpiresIn> | <Algorithms><Key>ECDH-ES+A128KW</Key><Content>A128CBC-HS256</Content></Algorithms><PrivateKey><Value ref="private.ec_private"/></PrivateKey><Subject>ada</Subject><Issuer>urn://apigee</Issuer><Source>request.header.jwt</Source> |
      | ECDH-ES+A192KW | A192GCM | <Algorithms><Key>ECDH-ES+A192KW</Key><Content>A192GCM</Content></Algorithms><PublicKey><Value ref="public.ec_public"/></PublicKey><Subject>ada</Subject><Issuer>urn://apigee</Issuer><ExpiresIn>1h</ExpiresIn> | <Algorithms><Key>ECDH-ES+A192KW</Key><Content>A192GCM</Content></Algorithms><PrivateKey><Value ref="private.ec_private"/></PrivateKey><Subject>ada</Subject><Issuer>urn://apigee</Issuer><Source>request.header.jwt</Source> |
      | ECDH-ES+A256KW | A192CBC-HS384 | <Algorithms><Key>ECDH-ES+A256KW</Key><Content>A192CBC-HS384</Content></Algorithms><PublicKey><Value ref="public.ec_public"/></PublicKey><Subject>ada</Subject><Issuer>urn://apigee</Issuer><ExpiresIn>1h</ExpiresIn> | <Algorithms><Key>ECDH-ES+A256KW</Key><Content>A192CBC-HS384</Content></Algorithms><PrivateKey><Value ref="private.ec_private"/></PrivateKey><Subject>ada</Subject><Issuer>urn://apigee</Issuer><Source>request.header.jwt</Source> |
      | A128KW | A128GCM | <Algorithms><Key>A128KW</Key><Content>A128GCM</Content></Algorithms><SecretKey encoding="hex"><Value ref="private.key128"/></SecretKey><Subject>ada</Subject><Issuer>urn://apigee</Issuer><ExpiresIn>1h</ExpiresIn> | <Algorithms><Key>A128KW</Key><Content>A128GCM</Content></Algorithms><SecretKey encoding="hex"><Value ref="private.key128"/></SecretKey><Subject>ada</Subject><Issuer>urn://apigee</Issuer><Source>request.header.jwt</Source> |
      | A192KW | A192CBC-HS384 | <Algorithms><Key>A192KW</Key><Content>A192CBC-HS384</Content></Algorithms><SecretKey encoding="base16"><Value ref="private.key192"/></SecretKey><Subject>ada</Subject><Issuer>urn://apigee</Issuer><ExpiresIn>1h</ExpiresIn> | <Algorithms><Key>A192KW</Key><Content>A192CBC-HS384</Content></Algorithms><SecretKey encoding="base16"><Value ref="private.key192"/></SecretKey><Subject>ada</Subject><Issuer>urn://apigee</Issuer><Source>request.header.jwt</Source> |
      | A256KW | A256GCM | <Algorithms><Key>A256KW</Key><Content>A256GCM</Content></Algorithms><SecretKey encoding="hex"><Value ref="private.key256"/></SecretKey><Subject>ada</Subject><Issuer>urn://apigee</Issuer><ExpiresIn>1h</ExpiresIn> | <Algorithms><Key>A256KW</Key><Content>A256GCM</Content></Algorithms><SecretKey encoding="hex"><Value ref="private.key256"/></SecretKey><Subject>ada</Subject><Issuer>urn://apigee</Issuer><Source>request.header.jwt</Source> |
      | A128GCMKW | A128CBC-HS256 | <Algorithms><Key>A128GCMKW</Key><Content>A128CBC-HS256</Content></Algorithms><SecretKey encoding="hex"><Value ref="private.key128"/></SecretKey><Subject>ada</Subject><Issuer>urn://apigee</Issuer><ExpiresIn>1h</ExpiresIn> | <Algorithms><Key>A128GCMKW</Key><Content>A128CBC-HS256</Content></Algorithms><SecretKey encoding="hex"><Value ref="private.key128"/></SecretKey><Subject>ada</Subject><Issuer>urn://apigee</Issuer><Source>request.header.jwt</Source> |
      | A192GCMKW | A192GCM | <Algorithms><Key>A192GCMKW</Key><Content>A192GCM</Content></Algorithms><SecretKey encoding="hex"><Value ref="private.key192"/></SecretKey><Subject>ada</Subject><Issuer>urn://apigee</Issuer><ExpiresIn>1h</ExpiresIn> | <Algorithms><Key>A192GCMKW</Key><Content>A192GCM</Content></Algorithms><SecretKey encoding="hex"><Value ref="private.key192"/></SecretKey><Subject>ada</Subject><Issuer>urn://apigee</Issuer><Source>request.header.jwt</Source> |
      | A256GCMKW | A256CBC-HS512 | <Algorithms><Key>A256GCMKW</Key><Content>A256CBC-HS512</Content></Algorithms><SecretKey encoding="hex"><Value ref="private.key256"/></SecretKey><Subject>ada</Subject><Issuer>urn://apigee</Issuer><ExpiresIn>1h</ExpiresIn> | <Algorithms><Key>A256GCMKW</Key><Content>A256CBC-HS512</Content></Algorithms><SecretKey encoding="hex"><Value ref="private.key256"/></SecretKey><Subject>ada</Subject><Issuer>urn://apigee</Issuer><Source>request.header.jwt</Source> |
      | PBES2-HS256+A128KW | A128GCM | <Algorithms><Key>PBES2-HS256+A128KW</Key><Content>A128GCM</Content></Algorithms><PasswordKey><Value ref="private.password"/></PasswordKey><Subject>ada</Subject><Issuer>urn://apigee</Issuer><ExpiresIn>1h</ExpiresIn> | <Algorithms><Key>PBES2-HS256+A128KW</Key><Content>A128GCM</Content></Algorithms><PasswordKey><Value ref="private.password"/></PasswordKey><Subject>ada</Subject><Issuer>urn://apigee</Issuer><Source>request.header.jwt</Source> |
      | PBES2-HS384+A192KW | A192GCM | <Algorithms><Key>PBES2-HS384+A192KW</Key><Content>A192GCM</Content></Algorithms><PasswordKey><Value ref="private.password"/></PasswordKey><Subject>ada</Subject><Issuer>urn://apigee</Issuer><ExpiresIn>1h</ExpiresIn> | <Algorithms><Key>PBES2-HS384+A192KW</Key><Content>A192GCM</Content></Algorithms><PasswordKey><Value ref="private.password"/></PasswordKey><Subject>ada</Subject><Issuer>urn://apigee</Issuer><Source>request.header.jwt</Source> |
      | PBES2-HS512+A256KW | A256GCM | <Algorithms><Key>PBES2-HS512+A256KW</Key><Content>A256GCM</Content></Algorithms><PasswordKey><Value ref="private.password"/><SaltLength>16</SaltLength><PBKDF2Iterations>2000</PBKDF2Iterations></PasswordKey><Subject>ada</Subject><Issuer>urn://apigee</Issuer><ExpiresIn>1h</ExpiresIn> | <Algorithms><Key>PBES2-HS512+A256KW</Key><Content>A256GCM</Content></Algorithms><PasswordKey><Value ref="private.password"/><SaltLength>16</SaltLength><PBKDF2Iterations>2000</PBKDF2Iterations></PasswordKey><Subject>ada</Subject><Issuer>urn://apigee</Issuer><Source>request.header.jwt</Source> |
      | dir | A256CBC-HS512 | <Algorithms><Key>dir</Key><Content>A256CBC-HS512</Content></Algorithms><DirectKey><Value encoding="hex" ref="private.cek512"/></DirectKey><Subject>ada</Subject><Issuer>urn://apigee</Issuer><ExpiresIn>1h</ExpiresIn> | <Algorithms><Key>dir</Key><Content>A256CBC-HS512</Content></Algorithms><DirectKey><Value encoding="hex" ref="private.cek512"/></DirectKey><Subject>ada</Subject><Issuer>urn://apigee</Issuer><Source>request.header.jwt</Source> |
      | dir | A256GCM | <Algorithms><Key>dir</Key><Content>A256GCM</Content></Algorithms><DirectKey><Value ref="private.cek256"/></DirectKey><Subject>ada</Subject><Issuer>urn://apigee</Issuer><ExpiresIn>1h</ExpiresIn> | <Algorithms><Key>dir</Key><Content>A256GCM</Content></Algorithms><DirectKey><Value encoding="base64" ref="private.cek256"/></DirectKey><Subject>ada</Subject><Issuer>urn://apigee</Issuer><Source>request.header.jwt</Source> |

  Rule: Generating and verifying, one element at a time

    Background:
      Given this policy XML:
        """
        <GenerateJWT name="GJ-1">
          <Type>Encrypted</Type>
          <Algorithms>
            <Key>A256KW</Key>
            <Content>A256GCM</Content>
          </Algorithms>
          <SecretKey encoding="hex">
            <Id>key-1</Id>
            <Value ref="private.key256"/>
          </SecretKey>
          <Subject>ada</Subject>
          <Issuer>urn://apigee</Issuer>
          <ExpiresIn>1h</ExpiresIn>
          <AdditionalClaims>
            <Claim name="role">admin</Claim>
          </AdditionalClaims>
          <AdditionalHeaders>
            <Claim name="moniker">Harvey</Claim>
          </AdditionalHeaders>
        </GenerateJWT>
        """
      And this policy XML:
        """
        <VerifyJWT name="VJ-1">
          <Algorithms>
            <Key>A256KW</Key>
          </Algorithms>
          <SecretKey encoding="hex">
            <Value ref="private.key256"/>
          </SecretKey>
          <Source>request.header.jwt</Source>
        </VerifyJWT>
        """

    # Apigee: reference/policies/verify-jwt-policy#flow-variables
    # Apigee: reference/policies/generate-jwt-policy#secretkey-child
    # Apigee: reference/policies/generate-jwt-policy#additionalheadersclaim
    Scenario: VerifyJWT sets the claim and header variables of a decrypted JWT
      Given the inline bundle is deployed to "test"
      When I send GET /jwe/generate
      Then the response JSON at "token" is kept as "token"
      When I send GET /jwe/verify with headers:
        | jwt | ${token} |
      Then the response status is 200
      And the response JSON at "valid" is "true"
      And the response JSON at "sub" is "ada"
      And the response JSON at "iss" is "urn://apigee"
      And the response JSON at "role" is "admin"
      And the response JSON at "alg" is "A256KW"
      And the response JSON at "enc" is "A256GCM"
      And the response JSON at "kid" is "key-1"
      And the response JSON at "moniker" is "Harvey"
      And the response JSON at "expired" is "false"

    # Apigee: reference/policies/verify-jwt-policy#algorithms-child
    Scenario: Without a Content element VerifyJWT accepts any content algorithm
      Given the inline bundle is deployed to "test"
      When I send GET /jwe/generate
      Then the response JSON at "token" is kept as "token"
      When I send GET /jwe/verify with headers:
        | jwt | ${token} |
      Then the response status is 200

    # Apigee: reference/policies/verify-jwt-policy#algorithms-child
    # Apigee: reference/policies/verify-jwt-policy#verify-jwt-runtime-errors
    Scenario: A key algorithm other than the one in Key is refused with AlgorithmMismatch
      Given a VerifyJWT policy "VJ-1" holding "<Algorithms><Key>A128KW</Key></Algorithms><SecretKey encoding='hex'><Value ref='private.key128'/></SecretKey><Source>request.header.jwt</Source>"
      And the inline bundle is deployed to "test"
      When I send GET /jwe/generate
      Then the response JSON at "token" is kept as "token"
      When I send GET /jwe/verify with headers:
        | jwt | ${token} |
      Then the response status is 401
      And the fault code is "steps.jwt.AlgorithmMismatch"

    # Apigee: reference/policies/verify-jwt-policy#algorithms-child
    # Apigee: reference/policies/verify-jwt-policy#verify-jwt-runtime-errors
    Scenario: A content algorithm other than the one in Content is refused with AlgorithmMismatch
      Given a VerifyJWT policy "VJ-1" holding "<Algorithms><Key>A256KW</Key><Content>A128GCM</Content></Algorithms><SecretKey encoding='hex'><Value ref='private.key256'/></SecretKey><Source>request.header.jwt</Source>"
      And the inline bundle is deployed to "test"
      When I send GET /jwe/generate
      Then the response JSON at "token" is kept as "token"
      When I send GET /jwe/verify with headers:
        | jwt | ${token} |
      Then the response status is 401
      And the fault name is "AlgorithmMismatch"

    # Apigee: reference/policies/verify-jwt-policy#verify-jwt-runtime-errors
    # Apigee: reference/policies/verify-jwt-policy#timeallowance
    Scenario: The claims of a decrypted JWT are checked like those of a signed one
      Given the inline bundle is deployed to "test"
      When I send GET /jwe/generate
      Then the response JSON at "token" is kept as "token"
      Given the clock advances 2 hours
      When I send GET /jwe/verify with headers:
        | jwt | ${token} |
      Then the response status is 401
      And the fault name is "TokenExpired"

    # Apigee: reference/policies/verify-jwt-policy#verify-jwt-runtime-errors
    Scenario: A decrypted JWT whose subject differs is refused with JwtSubjectMismatch
      Given a VerifyJWT policy "VJ-1" holding "<Algorithms><Key>A256KW</Key></Algorithms><SecretKey encoding='hex'><Value ref='private.key256'/></SecretKey><Subject>grace</Subject><Source>request.header.jwt</Source>"
      And the inline bundle is deployed to "test"
      When I send GET /jwe/generate
      Then the response JSON at "token" is kept as "token"
      When I send GET /jwe/verify with headers:
        | jwt | ${token} |
      Then the response status is 401
      And the fault name is "JwtSubjectMismatch"

    @assumed
    # Assumed: the pages name no fault for a JWE that does not decrypt (a
    # wrong key or a changed ciphertext); InvalidToken is the fault of a
    # signature that does not verify, its counterpart for signed tokens.
    Scenario: A JWT encrypted with another key is refused with InvalidToken
      Given a VerifyJWT policy "VJ-1" holding "<Algorithms><Key>A256KW</Key></Algorithms><SecretKey encoding='base64'><Value ref='private.cek256'/></SecretKey><Source>request.header.jwt</Source>"
      And the inline bundle is deployed to "test"
      When I send GET /jwe/generate
      Then the response JSON at "token" is kept as "token"
      When I send GET /jwe/verify with headers:
        | jwt | ${token} |
      Then the response status is 401
      And the fault name is "InvalidToken"

    @assumed
    # Assumed: as above, a changed ciphertext is InvalidToken.
    Scenario: A JWT whose ciphertext was changed is refused with InvalidToken
      Given the inline bundle is deployed to "test"
      When I send GET /jwe/verify with headers:
        | jwt | eyJhbGciOiJBMjU2S1ciLCJlbmMiOiJBMjU2R0NNIn0.AAAA.AAAAAAAAAAAAAAAA.AAAA.AAAAAAAAAAAAAAAAAAAAAA |
      Then the response status is 401
      And the fault name is "InvalidToken"

    # Apigee: reference/policies/generate-jwt-policy#compress
    # Apigee: reference/policies/verify-jwt-policy#flow-variables
    Scenario: Compress deflates the claims before encrypting, and VerifyJWT inflates them
      Given a GenerateJWT policy "GJ-1" holding "<Algorithms><Key>A256KW</Key><Content>A256GCM</Content></Algorithms><SecretKey encoding='hex'><Value ref='private.key256'/></SecretKey><Subject>ada</Subject><Compress>true</Compress>"
      And the inline bundle is deployed to "test"
      When I send GET /jwe/generate
      Then the response JSON at "token" is kept as "token"
      When I send GET /jwe/verify with headers:
        | jwt | ${token} |
      Then the response status is 200
      And the response JSON at "zip" is "DEF"
      And the response JSON at "sub" is "ada"

    # Apigee: reference/policies/jwt-policies-overview#parts-of-a-jwt
    # Apigee: reference/policies/decode-jwt-policy#flow-variables
    Scenario: DecodeJWT reads only the unencrypted header of an encrypted JWT
      Given the inline bundle is deployed to "test"
      When I send GET /jwe/generate
      Then the response JSON at "token" is kept as "token"
      When I send GET /jwe/decode with headers:
        | jwt | ${token} |
      Then the response status is 200
      And the response JSON at "alg" is "A256KW"
      And the response JSON at "enc" is "A256GCM"
      And the response JSON at "sub" is ""

  Rule: Keys that do not fit

    # Apigee: reference/policies/verify-jwt-policy#verify-jwt-runtime-errors
    Scenario: A PasswordKey whose salt length differs from the token's is refused with InvalidSaltLength
      Given a GenerateJWT policy "GJ-1" holding "<Algorithms><Key>PBES2-HS256+A128KW</Key><Content>A128GCM</Content></Algorithms><PasswordKey><Value ref='private.password'/><SaltLength>16</SaltLength></PasswordKey><Subject>ada</Subject>"
      And a VerifyJWT policy "VJ-1" holding "<Algorithms><Key>PBES2-HS256+A128KW</Key></Algorithms><PasswordKey><Value ref='private.password'/></PasswordKey><Source>request.header.jwt</Source>"
      And the inline bundle is deployed to "test"
      When I send GET /jwe/generate
      Then the response JSON at "token" is kept as "token"
      When I send GET /jwe/verify with headers:
        | jwt | ${token} |
      Then the response status is 401
      And the fault code is "steps.jwt.InvalidSaltLength"

    # Apigee: reference/policies/verify-jwt-policy#verify-jwt-runtime-errors
    # Apigee: reference/policies/generate-jwt-policy#passwordkey-child
    Scenario: A PasswordKey whose iteration count differs from the token's is refused with InvalidIterationCount
      Given a GenerateJWT policy "GJ-1" holding "<Algorithms><Key>PBES2-HS256+A128KW</Key><Content>A128GCM</Content></Algorithms><PasswordKey><Value ref='private.password'/><PBKDF2Iterations>20000</PBKDF2Iterations></PasswordKey><Subject>ada</Subject>"
      And a VerifyJWT policy "VJ-1" holding "<Algorithms><Key>PBES2-HS256+A128KW</Key></Algorithms><PasswordKey><Value ref='private.password'/></PasswordKey><Source>request.header.jwt</Source>"
      And the inline bundle is deployed to "test"
      When I send GET /jwe/generate
      Then the response JSON at "token" is kept as "token"
      When I send GET /jwe/verify with headers:
        | jwt | ${token} |
      Then the response status is 401
      And the fault code is "steps.jwt.InvalidIterationCount"

    # Apigee: reference/policies/generate-jwt-policy#generate-jwt-runtime-errors
    Scenario: An RSA key for an elliptic curve algorithm is refused with WrongKeyType
      Given a GenerateJWT policy "GJ-1" holding "<Algorithms><Key>ECDH-ES</Key><Content>A128GCM</Content></Algorithms><PublicKey><Value ref='public.rsa_public'/></PublicKey><Subject>ada</Subject>"
      And the inline bundle is deployed to "test"
      When I send GET /jwe/generate
      Then the response status is 401
      And the fault code is "steps.jwt.WrongKeyType"

    # Apigee: reference/policies/verify-jwt-policy#verify-jwt-runtime-errors
    Scenario: A private key on another curve than the token's is refused with InvalidCurve
      Given a GenerateJWT policy "GJ-1" holding "<Algorithms><Key>ECDH-ES</Key><Content>A128GCM</Content></Algorithms><PublicKey><Value ref='public.ec384_public'/></PublicKey><Subject>ada</Subject>"
      And a VerifyJWT policy "VJ-1" holding "<Algorithms><Key>ECDH-ES</Key></Algorithms><PrivateKey><Value ref='private.ec_private'/></PrivateKey><Source>request.header.jwt</Source>"
      And the inline bundle is deployed to "test"
      When I send GET /jwe/generate
      Then the response JSON at "token" is kept as "token"
      When I send GET /jwe/verify with headers:
        | jwt | ${token} |
      Then the response status is 401
      And the fault code is "steps.jwt.InvalidCurve"

    # Apigee: reference/policies/verify-jwt-policy#verify-jwt-runtime-errors
    Scenario: A private key that is not a PEM key is refused with InvalidPrivateKey
      Given a VerifyJWT policy "VJ-1" holding "<Algorithms><Key>RSA-OAEP-256</Key></Algorithms><PrivateKey><Value ref='private.password'/></PrivateKey><Source>request.header.jwt</Source>"
      And a GenerateJWT policy "GJ-1" holding "<Algorithms><Key>RSA-OAEP-256</Key><Content>A128GCM</Content></Algorithms><PublicKey><Value ref='public.rsa_public'/></PublicKey><Subject>ada</Subject>"
      And the inline bundle is deployed to "test"
      When I send GET /jwe/generate
      Then the response JSON at "token" is kept as "token"
      When I send GET /jwe/verify with headers:
        | jwt | ${token} |
      Then the response status is 401
      And the fault code is "steps.jwt.InvalidPrivateKey"

    # Apigee: reference/policies/generate-jwt-policy#generate-jwt-runtime-errors
    Scenario: A public key that is not a PEM key is refused with InvalidPublicKey
      Given a GenerateJWT policy "GJ-1" holding "<Algorithms><Key>RSA-OAEP-256</Key><Content>A128GCM</Content></Algorithms><PublicKey><Value ref='private.password'/></PublicKey><Subject>ada</Subject>"
      And the inline bundle is deployed to "test"
      When I send GET /jwe/generate
      Then the response status is 401
      And the fault code is "steps.jwt.InvalidPublicKey"

    # Apigee: reference/policies/generate-jwt-policy#generate-jwt-runtime-errors
    @assumed
    # Assumed: the page does not say which fault a secret key of the wrong
    # length for AES key wrap raises; InvalidSecretKey ("did not meet the
    # requirements") is the closest.
    Scenario: A secret key of the wrong length for the key algorithm is refused with InvalidSecretKey
      Given a GenerateJWT policy "GJ-1" holding "<Algorithms><Key>A256KW</Key><Content>A128GCM</Content></Algorithms><SecretKey encoding='hex'><Value ref='private.key128'/></SecretKey><Subject>ada</Subject>"
      And the inline bundle is deployed to "test"
      When I send GET /jwe/generate
      Then the response status is 401
      And the fault code is "steps.jwt.InvalidSecretKey"

    # Apigee: reference/policies/generate-jwt-policy#directkey-child
    # Apigee: reference/policies/generate-jwt-policy#generate-jwt-runtime-errors
    @assumed
    # Assumed: the page requires a direct key of exactly the content
    # algorithm's length but names no fault; EncryptionFailed is the fault
    # for an encryption that fails.
    Scenario: A direct key of the wrong length for the content algorithm is refused with EncryptionFailed
      Given a GenerateJWT policy "GJ-1" holding "<Algorithms><Key>dir</Key><Content>A256CBC-HS512</Content></Algorithms><DirectKey><Value encoding='hex' ref='private.key256'/></DirectKey><Subject>ada</Subject>"
      And the inline bundle is deployed to "test"
      When I send GET /jwe/generate
      Then the response status is 401
      And the fault code is "steps.jwt.EncryptionFailed"

    # Apigee: reference/policies/generate-jwt-policy#generate-jwt-runtime-errors
    Scenario: Both Algorithm and Algorithms are refused at run time with InvalidConfiguration
      Given a GenerateJWT policy "GJ-1" holding "<Algorithm>HS256</Algorithm><Algorithms><Key>A256KW</Key><Content>A128GCM</Content></Algorithms><SecretKey encoding='hex'><Value ref='private.key256'/></SecretKey><Subject>ada</Subject>"
      And the inline bundle is deployed to "test"
      When I send GET /jwe/generate
      Then the response status is 401
      And the fault code is "steps.jwt.InvalidConfiguration"

  Rule: Configurations that cannot be deployed

    # Apigee: reference/policies/generate-jwt-policy#generate-jwt-deployment-errors
    @assumed
    # Assumed: InvalidValueForElement is documented for <Algorithm>; the same
    # is assumed for a key or content algorithm that is not in the list.
    Scenario: A key algorithm Apigee does not list refuses the deployment
      Given a GenerateJWT policy "GJ-1" holding "<Algorithms><Key>RSA1_5</Key><Content>A128GCM</Content></Algorithms><PublicKey><Value ref='public.rsa_public'/></PublicKey>"
      When I deploy the inline bundle to "test"
      Then the deployment is refused
      And the deployment error mentions "RSA1_5"

    # Apigee: reference/policies/generate-jwt-policy#algorithms-child
    Scenario: GenerateJWT without a content algorithm refuses the deployment
      Given a GenerateJWT policy "GJ-1" holding "<Algorithms><Key>A256KW</Key></Algorithms><SecretKey encoding='hex'><Value ref='private.key256'/></SecretKey>"
      When I deploy the inline bundle to "test"
      Then the deployment is refused
      And the deployment error mentions "Content"

    # Apigee: reference/policies/generate-jwt-policy#generate-jwt-deployment-errors
    Scenario: A key element that does not fit the key algorithm refuses the deployment
      Given a GenerateJWT policy "GJ-1" holding "<Algorithms><Key>RSA-OAEP-256</Key><Content>A128GCM</Content></Algorithms><SecretKey encoding='hex'><Value ref='private.key256'/></SecretKey>"
      When I deploy the inline bundle to "test"
      Then the deployment is refused
      And the deployment error mentions "MissingConfigurationElement"

    # Apigee: reference/policies/verify-jwt-policy#privatekeyvalue
    # Apigee: reference/policies/generate-jwt-policy#generate-jwt-deployment-errors
    Scenario: A private key variable without the private prefix refuses the deployment
      Given a VerifyJWT policy "VJ-1" holding "<Algorithms><Key>RSA-OAEP-256</Key></Algorithms><PrivateKey><Value ref='rsa_private'/></PrivateKey>"
      When I deploy the inline bundle to "test"
      Then the deployment is refused
      And the deployment error mentions "InvalidVariableNameForSecret"

    # Apigee: reference/policies/verify-jwt-policy#privatekeypassword
    Scenario: A private key password written in the policy refuses the deployment
      Given a VerifyJWT policy "VJ-1" holding "<Algorithms><Key>RSA-OAEP-256</Key></Algorithms><PrivateKey><Value ref='private.rsa_encrypted'/><Password>Secret123</Password></PrivateKey>"
      When I deploy the inline bundle to "test"
      Then the deployment is refused
      And the deployment error mentions "Password"

    # Apigee: reference/policies/generate-jwt-policy#publickey-child
    Scenario: A JWKS without an Id in GenerateJWT refuses the deployment
      Given a GenerateJWT policy "GJ-1" holding "<Algorithms><Key>RSA-OAEP-256</Key><Content>A128GCM</Content></Algorithms><PublicKey><JWKS ref='public.jwks'/></PublicKey>"
      When I deploy the inline bundle to "test"
      Then the deployment is refused
      And the deployment error mentions "Id"

    # Apigee: reference/policies/verify-jwt-policy#type
    @assumed
    # Assumed: the page says Encrypted needs <Algorithms> but names no
    # error; the deployment is refused.
    Scenario: Type Encrypted with an Algorithm element refuses the deployment
      Given a VerifyJWT policy "VJ-1" holding "<Type>Encrypted</Type><Algorithm>HS256</Algorithm><SecretKey><Value ref='private.key256'/></SecretKey>"
      When I deploy the inline bundle to "test"
      Then the deployment is refused
      And the deployment error mentions "Type"

    # Apigee: reference/policies/generate-jwt-policy#compress
    @assumed
    # Assumed: the page says Compress is valid only for an encrypted JWT but
    # names no error; on a signed JWT the deployment is refused.
    Scenario: Compress on a signed JWT refuses the deployment
      Given a GenerateJWT policy "GJ-1" holding "<Algorithm>HS256</Algorithm><SecretKey><Value ref='private.key256'/></SecretKey><Compress>true</Compress>"
      When I deploy the inline bundle to "test"
      Then the deployment is refused
      And the deployment error mentions "Compress"

    # Apigee: reference/policies/jwt-policies-overview#encryption-algorithms
    @gateway-only
    Scenario: migrate-check reports an encrypted JWT pair as supported
      Given a GenerateJWT policy "GJ-1" holding "<Type>Encrypted</Type><Algorithms><Key>A256KW</Key><Content>A256GCM</Content></Algorithms><SecretKey encoding='hex'><Id>k1</Id><Value ref='private.key256'/></SecretKey><Subject>ada</Subject><Compress>true</Compress>"
      And a VerifyJWT policy "VJ-1" holding "<Type>Encrypted</Type><Algorithms><Key>PBES2-HS256+A128KW</Key><Content>A128GCM</Content></Algorithms><PasswordKey><Value ref='private.password'/><SaltLength>8</SaltLength><PBKDF2Iterations>10000</PBKDF2Iterations></PasswordKey><Source>request.header.jwt</Source>"
      When I run migrate-check on the inline bundle
      Then the migration report lists "GJ-1" as "supported"
      And the migration report lists "VJ-1" as "supported"

  Rule: Tokens encrypted by another implementation

    # Apigee: reference/policies/jwt-policies-overview#use-cases
    # Apigee: reference/policies/verify-jwt-policy#setting-the-key-elements-to-verify-an-encrypted-jwt
    Scenario Outline: A JWT encrypted elsewhere (python-jwcrypto) is decrypted and verified
      Given a VerifyJWT policy "VJ-1" holding "<verify>"
      And the inline bundle is deployed to "test"
      When I send GET /jwe/verify with headers:
        | jwt | <token> |
      Then the response status is 200
      And the response JSON at "sub" is "ada"

      Examples:
        | key | verify | token |
        | RSA-OAEP-256 | <Algorithms><Key>RSA-OAEP-256</Key></Algorithms><PrivateKey><Value ref='private.rsa_private'/></PrivateKey><Issuer>urn://elsewhere</Issuer><Source>request.header.jwt</Source> | eyJhbGciOiJSU0EtT0FFUC0yNTYiLCJlbmMiOiJBMjU2R0NNIiwidHlwIjoiSldUIn0.yhKeOq-SAzU51ymY6moQts7aADLKNsNDPpIf8mLQ4WonLDiAE1A8o3Dp9r1AKfS6SVcyVwhDfKu-b0usLnRUudzJeYZIkMdJGnV82I8X1TTLS5JYKI1-b2GYfRR7ehznnipNv8T6faWI-zqw2rdLPirsmCqlQHtzTC6UK84CBURWOIjkGbeSIvM07Yao9EMMLA25do8WPAwy4vkD0X3Quv8ub2riab2N2njjwRkAdzoKbVLF_cVYiIuAqsb1pheAmK_TxRXOyNdvOQt5-l3DMKD2Uy1jOnM9ya5fgVbKfbsdfk7jghkLu5lypRrKK56qaUSr2XZ9gKIbjYw8SB3lEA.PQSQU_hiMzCUhtbL.lhmB-h0GQAbuNSj0emhh6pHOVT8_0GSilB3TZK0krEKcZQ9ATtqUk5jVdtQkq6W3FK0N_gow02dqgQw.JQRjwidH_O43R8JY5629TQ |
        | ECDH-ES+A256KW | <Algorithms><Key>ECDH-ES+A256KW</Key></Algorithms><PrivateKey><Value ref='private.ec_private'/></PrivateKey><Issuer>urn://elsewhere</Issuer><Source>request.header.jwt</Source> | eyJhbGciOiJFQ0RILUVTK0EyNTZLVyIsImVuYyI6IkExMjhDQkMtSFMyNTYiLCJlcGsiOnsiY3J2IjoiUC0yNTYiLCJrdHkiOiJFQyIsIngiOiJwenNITnNOX2dOci1Uc182eG1leG50U1k5dWN6V2t3VzRHT2NvUmZ0QVlrIiwieSI6Ikhuam92ZF8xd0s2Q29DRHNaQ2tZRVJHQ1ZkOVI5aENjZHkxV0pOMFJnb1EifSwidHlwIjoiSldUIn0.fF--VIxsax2Q8nREWSKdgIVBoiZU57HCRq359w1Szfeck-DBh9nsiw.NSeyo4sbj_frMsKfIXmwoQ._wZng4TCuU_Mc7uzcgqmGv_eSY-nIWDpgXl2kyfXHibQjEwTYUit1LBOshNJuDyY6YQbpq6eElpqeAkDZNtt-A.l_WICPHCfNfzV0jPQU3m2A |
        | A256KW | <Algorithms><Key>A256KW</Key></Algorithms><SecretKey encoding='hex'><Value ref='private.key256'/></SecretKey><Issuer>urn://elsewhere</Issuer><Source>request.header.jwt</Source> | eyJhbGciOiJBMjU2S1ciLCJlbmMiOiJBMjU2Q0JDLUhTNTEyIiwidHlwIjoiSldUIn0.RWLYRzKhg628zDb7mmsNBjX1hoP49bPaQFIB8S6QK5xKVillgYwR-gt5Rfdg_sQaq8mgwj2QEnxMNewcMNXg-S2_vnci-HS1.FBBUFTIqBEcCrj4uJhyZmg.929WrsBe5fsHClGIYjCvZFE4OiQhIZ9w8yQ2oby6VccXXb1FJiFkcCkNMPwb5kRSVpqgSdLSikn76eTbhGdFXQ.JGVuPfeTAeIvHN2emp5B79onPcZJiafyWDam0jDy_Bo |
        | PBES2-HS256+A128KW | <Algorithms><Key>PBES2-HS256+A128KW</Key></Algorithms><PasswordKey><Value ref='private.password'/><SaltLength>16</SaltLength></PasswordKey><Issuer>urn://elsewhere</Issuer><Source>request.header.jwt</Source> | eyJhbGciOiJQQkVTMi1IUzI1NitBMTI4S1ciLCJlbmMiOiJBMTI4R0NNIiwicDJjIjoxMDAwMCwicDJzIjoibDJCNkR6aU5fNVhOOEtBd0p6ZTZXZyIsInR5cCI6IkpXVCJ9.pVOBxlVCCbsIMGXU8ZpiKhZsUi3nFCH7.gVW-vgjAjC8CrIQp.uQHAOU-5_or0H2WmtTXZAJMOE4mp4UdhaISZkKGehe9MW_lzgo0rgLI-0vrvbSAPYqOBnD9pwKDPQ1U.lOAuy_zHCepvj0qas5wtJg |

    # Apigee: reference/policies/verify-jwt-policy#verify-an-encrypted-jwt
    @assumed
    # Assumed: the pages do not say what VerifyJWT with <Algorithms> does
    # with a signed (three-part) JWT; FailedToDecode is expected.
    Scenario: A signed JWT is refused by a VerifyJWT that expects an encrypted one
      Given the inline bundle is deployed to "test"
      When I send GET /jwe/verify with headers:
        | jwt | eyJhbGciOiJIUzI1NiJ9.eyJzdWIiOiJhZGEifQ.c2lnbmF0dXJl |
      Then the response status is 401
      And the fault name is "FailedToDecode"
