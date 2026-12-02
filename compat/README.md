# Apigee compatibility bundles

Bundles written exactly as Apigee's tooling writes them (XML declaration,
`DisplayName`, empty `Properties`, `FaultRules`, `VirtualHost`, the usual
policy names, real backend URLs). They are test input and must never be
edited to suit the gateway: `crates/gateway/tests/features/compat.feature`
deploys every one unchanged and calls it. Where a bundle needs something
the gateway does not do yet, its scenario is tagged `@known-gap`; closing
the gap means removing the tag, not changing the bundle.

| Bundle | What it uses |
|---|---|
| `orders-v1` | VerifyAPIKey, SpikeArrest, Quota (product-driven, `Distributed`, `Synchronous`), ExtractVariables `URIPath`, AssignMessage, RaiseFault, a FaultRule, conditional flows |
| `oauth-token` | OAuthV2 `GenerateAccessToken` (client credentials) and `VerifyAccessToken`, a proxy with no target |
| `js-headers` | Javascript with a `jsc` resource and a property |
| `sf-security` + `catalog-v1` | a shared flow bundle called through FlowCallout |
| `mtls-backend` | target `SSLInfo` (two-way TLS, key store and trust store through references), `keepalive.timeout.millis` |
| `data-manager` | a plain pass-through proxy, the target of ServiceCallout's `LocalTargetConnection` samples (`service_callout.feature`) |
| `soap-orders` | ExtractVariables `XMLPayload` with namespaces and XPath |
| `kong/` | not bundles: Kong decK exports, input for `rust-gateway import kong` (see `kong/README.md`) |
| `maven-mock` | a Maven deploy plugin project: `apiproxy/` with the plugin's sample `config.json` beside it (per-environment token replacement at packaging) |
| `petstore-oas` | OASValidation with a `resources/oas` YAML specification (`ValidateMessageBody`, `AllowUnspecifiedParameters`), a FaultRule on `OASValidation.{policy}.failed` |

`mulesoft/` holds MuleSoft configurations (not Apigee bundles) for `rust-gateway import
mulesoft`: `flex-local/` (Flex Gateway local mode) and `api-manager/` (one API as the
Anypoint Platform API returns it); `import_mulesoft_compat.feature` imports them unchanged.

`aws/` is not a bundle: it is an AWS API Gateway export set (a REST API and an HTTP API
exported as OpenAPI 3.0, and the AWS CLI's output for stages, domains, mappings, keys and
usage plans), the input of `rust-gateway import aws`; `import_aws_compat.feature` pins
what it becomes.

Add a bundle when a session meets Apigee configuration that is not
covered here; see `docs/design/MIGRATION.md`.
