# Encrypted JWT: unfinished draft

Not compiled, not tested, not wired into the build. Kept so the work can be resumed.

- `jwe-wip.patch`: `git apply` it on this branch. josekit 0.11 on its RustCrypto backends
  (no OpenSSL) in `gw_kit::jwt_codec::jwe`; `<Type>`/`<Algorithms>`, the key elements and the
  JWE faults in `gw-policies/src/security/jwt`; the JWT entries moved to `supported/jwt.rs`.
- `jwt_encrypted.feature.draft`: the scenarios, written before the code (the private keys in it
  are throwaway test keys); `conformance_jwt.md`: the CONFORMANCE table it would add.
- `oauth_assumed_review_notes.md`: notes towards the review of the OAuth `@assumed` scenarios.
