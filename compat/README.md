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
| `mtls-backend` | target `SSLInfo` (key store, trust store), a target property the gateway does not apply |
| `data-manager` | a plain pass-through proxy, the target of ServiceCallout's `LocalTargetConnection` samples (`service_callout.feature`) |
| `soap-orders` | ExtractVariables `XMLPayload` with namespaces and XPath |

Add a bundle when a session meets Apigee configuration that is not
covered here; see `docs/design/MIGRATION.md`.
