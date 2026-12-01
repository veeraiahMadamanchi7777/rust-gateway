## GenerateJWT, VerifyJWT, DecodeJWT (`reference/policies/generate-jwt-policy`, `verify-jwt-policy`, `decode-jwt-policy`, `jwt-policies-overview`)

Signed JWTs are pinned by unit tests in `crates/gw-policies/tests/security/jwt_*.rs` only
(not-covered here, except where a row says otherwise).

| Behaviour | Status |
|---|---|
| `<Algorithms><Key>`: `dir`, `RSA-OAEP-256`, `A128KW`, `A192KW`, `A256KW`, `A128GCMKW`, `A192GCMKW`, `A256GCMKW`, `PBES2-HS256+A128KW`, `PBES2-HS384+A192KW`, `PBES2-HS512+A256KW`, `ECDH-ES`, `ECDH-ES+A128KW`, `ECDH-ES+A192KW`, `ECDH-ES+A256KW` | covered: `jwt_encrypted.feature` (every one, generate then verify) |
| `<Algorithms><Content>`: `A128CBC-HS256`, `A192CBC-HS384`, `A256CBC-HS512`, `A128GCM`, `A192GCM`, `A256GCM` | covered: `jwt_encrypted.feature` |
| Another key algorithm (`RSA1_5`, `RSA-OAEP`, ...) refused at deployment | covered: `jwt_encrypted.feature` (`@assumed`: the error is documented for `<Algorithm>`) |
| GenerateJWT: `<Content>` required | covered: `jwt_encrypted.feature` |
| VerifyJWT: `alg` other than `<Key>` fails; `enc` other than `<Content>` fails; no `<Content>` accepts any | covered: `jwt_encrypted.feature` (fault `AlgorithmMismatch`) |
| `<Type>` `Signed`/`Encrypted` must agree with `<Algorithm>`/`<Algorithms>` | covered: `jwt_encrypted.feature` (deployment refused, `@assumed`) |
| `<Algorithm>` and `<Algorithms>` together: `InvalidConfiguration`, 401 | covered: `jwt_encrypted.feature` |
| `<PublicKey>` `<Value ref>` / literal, `<Certificate>` (validity and chain not checked) | covered: `jwt_encrypted.feature` (ref forms) |
| `<PublicKey>` `<JWKS>` (text, `ref`, `uri`, `uriRef`) with the required `<Id>` | covered in part: `jwt_encrypted.feature` (JWKS without `Id` refused); key selection by `kid`: not-covered |
| `<PrivateKey>` `<Value ref="private.*">`, `<Password ref="private.*">` (PKCS #8 encrypted keys) | covered: `jwt_encrypted.feature`; a password written in the policy and a key variable without `private.` are refused |
| `<SecretKey encoding>` (`hex`, `base16`, `base64`, `base64url`, default UTF-8) and `<Id>` (`kid`) | covered: `jwt_encrypted.feature` (`hex`, `base16`, `Id`) |
| `<PasswordKey>` `<SaltLength>` (default 8) and `<PBKDF2Iterations>` (default 10000) | covered: `jwt_encrypted.feature`; values below 8 and 1000 refused at deployment (`@assumed`, not pinned) |
| `<DirectKey>` `<Value encoding>` (default base64), exactly the content algorithm's key length | covered: `jwt_encrypted.feature` (wrong length: `EncryptionFailed`, `@assumed`) |
| `<Compress>`: `zip` `DEF`; only on an encrypted JWT | covered: `jwt_encrypted.feature` (signed + Compress refused, `@assumed`) |
| VerifyJWT variables of a decrypted JWT (`claim.*`, `decoded.claim.*`, `header.*`, `decoded.header.*`, `valid`, `is_expired`) | covered: `jwt_encrypted.feature` |
| Claims of a decrypted JWT checked as for a signed one (`TokenExpired`, `JwtSubjectMismatch`) | covered: `jwt_encrypted.feature` |
| DecodeJWT on an encrypted JWT: the unencrypted header only | covered: `jwt_encrypted.feature` |
| Faults `InvalidSaltLength`, `InvalidIterationCount`, `WrongKeyType`, `InvalidCurve`, `InvalidPrivateKey`, `InvalidPublicKey` | covered: `jwt_encrypted.feature` |
| `InvalidSecretKey` for an AES key of the wrong length; `InvalidToken` for a JWE that does not decrypt; `FailedToDecode` for a signed JWT given to an encrypted VerifyJWT | covered: `jwt_encrypted.feature` (`@assumed`) |
| `InvalidPasswordKey`, `InvalidJsonFormat`, `EncryptionFailed` (other causes) | not-covered |
| Tokens encrypted by another implementation (python-jwcrypto) | covered: `jwt_encrypted.feature` |
| Nested signed-then-encrypted JWTs | not-supported (GenerateJWT has no element for an inner JWS payload) |
