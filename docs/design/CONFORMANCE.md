# Conformance with the Apigee documentation

One table per feature: the behaviours the Apigee documentation states (elements,
defaults, flow variables, fault names, codes and statuses) and whether a
scenario pins each one. Pages are relative to
`docs.cloud.google.com/apigee/docs/api-platform/`.

Status is one of:

- **covered** by a scenario (the feature file is named; files are in
  `crates/gateway/tests/features/` unless a path is given);
- **not-covered**: no scenario yet. Unit tests in the crate's `tests/` may
  exercise it, but they do not count here;
- **not-supported**: the gateway does not do it (see `STATUS.md`); a
  `@known-gap` scenario is named where one exists.

**Every session:** when you touch a feature, read its Apigee page, list the
documented behaviours here, and move rows to covered as scenarios pin them. Add
a table when a feature has none. Seeded by the BDD foundation session for the
worked examples and the `compat/` scenarios; everything else starts not-covered.

## VerifyAPIKey (`reference/policies/verify-api-key-policy`)

| Behaviour | Status |
|---|---|
| `<APIKey ref>` read from a query parameter | covered: `api_key.feature`, `compat.feature` |
| `<APIKey ref>` read from a header | covered: `compat.feature` (shared flow) |
| A valid key lets the request through to the target | covered: `api_key.feature` |
| No key: `FailedToResolveAPIKey`, 401 | covered: `api_key.feature` (status), `compat.feature` (fault name) |
| Unknown key: `InvalidApiKey`, 401 | covered: `api_key.feature` (status), `compat.feature` (fault name) |
| Revoked key: `ApiKeyNotApproved`, 401; approved again works | covered: `api_key.feature` |
| Error codes `oauth.v2.FailedToResolveAPIKey`, `oauth.v2.InvalidApiKey` in the default fault body | not-covered |
| `InvalidApiKeyForGivenResource` (product does not allow the proxy, path or environment), 401 | not-covered |
| `DeveloperStatusNotActive`, `invalid_client-app_not_approved`, `consumer_key_missing_api_product_association` | not-covered |
| Flow variables `verifyapikey.{policy}.*` (`client_id`, `developer.app.name`, `apiproduct.*`, ...) | covered in part: `compat.feature` (`developer.app.name`, the product quota variables) |
| `verifyapikey.{policy}.failed` | not-covered |

## Quota (`reference/policies/quota-policy`)

| Behaviour | Status |
|---|---|
| Calls up to `<Allow count>` pass, the next gets `QuotaViolation`, 429, `policies.ratelimit.QuotaViolation` | covered: `quota.feature`, `compat.feature` |
| Limit, interval and time unit taken from the API product (`UseQuotaConfigInAPIProduct`, `countRef` / `ref`) | covered: `quota.feature`, `compat.feature` |
| The count starts again in the next interval | covered: `quota.feature` |
| `<Identifier>` keeps separate counts | not-covered |
| `<MessageWeight>` | not-covered |
| Types `calendar` (with `StartTime`), `rollingwindow`, `flexi`; the default type | not-covered |
| `<Class>` with per-class `<Allow>` | not-covered |
| `CountOnly`, `EnforceOnly`, `SharedName` | not-covered |
| Flow variables `ratelimit.{policy}.allowed.count`, `used.count`, `available.count`, `exceed.count`, `expiry.time`, ... | not-covered |
| Faults `InvalidMessageWeight`, `FailedToResolveQuotaIntervalReference`, `FailedToResolveQuotaIntervalTimeUnitReference` | not-covered |
| `<Distributed>`, `<Synchronous>`, `<AsynchronousConfiguration>` | not-supported: `@gap-quota-distributed-synchronous` in `compat.feature` |
| ResetQuota for product-based quotas | not-supported |

## SpikeArrest (`reference/policies/spike-arrest-policy`)

| Behaviour | Status |
|---|---|
| `UseEffectiveCount` true: a sliding window allows bursts up to the rate; the next call gets `SpikeArrestViolation`, 429, `policies.ratelimit.SpikeArrestViolation` | covered: `compat.feature` |
| `UseEffectiveCount` false: the rate is smoothed into intervals (`10ps` is one call every 100 ms) | not-covered |
| `<Rate>` per minute (`pm`), `<Rate ref>` | not-covered |
| `<Identifier>`, `<MessageWeight>` | not-covered |
| Flow variables `ratelimit.{policy}.failed`, `ratelimit.{policy}.used.count`, ... | not-covered |
| Faults `InvalidMessageWeight`, `FailedToResolveSpikeArrestRate`, `InvalidAllowedRate` at deploy | not-covered |

## OAuthV2 (`reference/policies/oauthv2-policy`)

| Behaviour | Status |
|---|---|
| `GenerateAccessToken`, client credentials sent as a Basic `Authorization` header | covered: `compat.feature` |
| The generated response has `token_type` `BearerToken` and `client_id` | covered: `compat.feature` |
| `expires_in` in seconds, as a string | not-covered |
| `VerifyAccessToken` accepts a generated token and sets the app's variables | covered: `compat.feature` |
| Unknown token: 401, `keymanagement.service.invalid_access_token` | covered: `compat.feature` |
| Expired token (`access_token_expired`), revoked token (`access_token_not_approved`) | not-covered |
| Password grant, refresh token, scopes, custom attributes | not-covered |
| `RFCCompliantRequestResponse` | not-supported |
| Authorization code and implicit grants, `InvalidateToken`, `ValidateToken`, JWT access tokens | not-supported |

## ExtractVariables (`reference/policies/extract-variables-policy`)

| Behaviour | Status |
|---|---|
| `<URIPath><Pattern>` with `<VariablePrefix>` | covered: `compat.feature` |
| `QueryParam`, `Header`, `FormParam`, `Variable`, `JSONPayload` | not-covered |
| `IgnoreUnresolvedVariables` | not-supported (reported by `migrate-check`) |
| `<XMLPayload>` | not-supported: `@gap-extractvariables-xmlpayload` in `compat.feature` |

## AssignMessage (`reference/policies/assign-message-policy`)

| Behaviour | Status |
|---|---|
| `<Set><Headers>` with a message template, on request and response | covered: `compat.feature` |
| `<Remove><QueryParams>`, `<Remove><Headers>` | covered: `api_key.feature`, `compat.feature` |
| `<Set>` `Payload`, `StatusCode`, `ReasonPhrase` in a fault rule | covered: `compat.feature` |
| `Add`, `Copy`, `AssignVariable`, `AssignTo createNew` | not-covered |

## RaiseFault (`reference/policies/raise-fault-policy`)

| Behaviour | Status |
|---|---|
| `<FaultResponse><Set>` payload, status and reason phrase returned to the client | covered: `compat.feature` |
| `fault.name` is `RaiseFault`; `ShortFaultReason`; `AssignVariable` | not-covered |

## JavaScript (`reference/policies/javascript-policy`, `reference/javascript-object-model`)

| Behaviour | Status |
|---|---|
| `<ResourceURL>jsc://...`, `context.getVariable` / `setVariable`, `properties.<name>` | covered: `compat.feature` |
| `IncludeURL`, `timeLimit`, `ScriptExecutionFailed`, the `request` / `response` objects | not-covered |
| `httpClient`, `crypto` | not-supported (unfinished) |

## FlowCallout and shared flows (`reference/policies/flow-callout-policy`)

| Behaviour | Status |
|---|---|
| The shared flow's steps run in the calling proxy's flow | covered: `compat.feature` |
| A fault in the shared flow stops the proxy with that fault | covered: `compat.feature` |
| `<Parameters>`; flow hooks | not-covered |

## Runtime: flows, faults, targets (`fundamentals/`, `reference/`)

| Behaviour | Status |
|---|---|
| Conditional flows chosen by `proxy.pathsuffix MatchesPath` and `request.verb` | covered: `compat.feature` |
| A `FaultRule` whose condition matches `fault.name` builds the response | covered: `compat.feature`, `api_key.feature` |
| The default fault body `{"fault":{"faultstring","detail":{"errorcode"}}}` | covered: `quota.feature` |
| A proxy with no route (`<RouteRule name="noroute"/>`) answers from its own flow | covered: `compat.feature` |
| The target URL plus the path suffix is called; query parameters are passed on | covered: `compat.feature`, `api_key.feature` (`@assumed` for the URL form) |
| Flow order (PreFlow, conditional flows, PostFlow, PostClientFlow; request and response) | not-covered |
| `DefaultFaultRule`, `AlwaysEnforce`, fault rule evaluation order | not-covered |
| Load balancing, `MaxFailures`, health monitors, retries, backend down | not-covered |
| Timeouts, `success.codes`, retained headers | see "Endpoint transport properties" below |
| Target `SSLInfo` | see "Backend TLS" below; `compat.feature` (mtls-backend, two-way TLS with references) |

## Endpoint transport properties (`reference/endpoint-properties-reference`)

Scenarios are in `crates/gw-runtime/tests/features/`.

| Behaviour | Status |
|---|---|
| `io.timeout.millis`: a slower backend gets 504 Gateway Timeout; a faster one is answered | covered: `target_timeouts.feature` |
| Fault code `messaging.adaptors.http.flow.GatewayTimeout`, fault string `Gateway Timeout` | covered (`@assumed`: not on the page): `target_timeouts.feature` |
| `connect.timeout.millis`: 503 when the connection is not made in time; per target | covered: `target_timeouts.feature` |
| Fault code `messaging.adaptors.http.flow.ServiceUnavailable` for a connect timeout | covered (`@assumed`): `target_timeouts.feature` |
| Defaults `io.timeout.millis` 55000, `connect.timeout.millis` 3000, `keepalive.timeout.millis` 60000 | not-covered (applied; too slow to pin in a scenario) |
| `keepalive.timeout.millis`: idle pooled connections are closed after it | not-covered (applied as the pool's idle timeout) |
| 504 instead of 503 for a connect timeout behind a LoadBalancer; up to three retries with `RetryEnabled` | not-covered (the gateway retries once per remaining server and answers 503) |
| 408 Request Timeout when reading the client's request times out | not-supported |
| `api.timeout` (proxy endpoint): 504 when the whole proxy takes longer; none by default | covered: `target_timeouts.feature` |
| `io.timeout.millis` reduced to what is left of `api.timeout`; the 300 s ingress timeout | not-covered (`api.timeout` bounds the whole pipeline instead) |
| `success.codes`: default 1xx-3xx success, 4xx/5xx error; `1xx,2xx,3xx,400`; `400` alone; `2XX, 1XX, 505` | covered: `success_codes.feature` |
| A status outside `success.codes` raises `ErrorResponseCode` and returns the backend's response | covered (`@assumed`: fault not named on the page): `success_codes.feature` |
| `request.retain.headers`, `request.retain.headers.enabled` | covered: `retained_headers.feature` |
| `response.retain.headers`, `response.retain.headers.enabled` | covered: `retained_headers.feature` |
| `retain.queryparams`, `retain.queryparams.enabled` | covered: `retained_headers.feature` |
| `request.streaming.enabled`, `response.streaming.enabled` (both endpoints), default false | covered: `payloads.feature`; `crates/gw-runtime/tests/streaming.rs` shows bodies flowing while still being sent |
| With streaming, payload policies of that endpoint's flow do not get the body (all four flows) | covered: `payloads.feature` |
| `request.payload.parse.limit` / `response.payload.parse.limit`: default 10M, raised by the property | covered: `payloads.feature` |
| Limits outside 10M..30M | covered (`@assumed`: refused at deployment): `payloads.feature` |
| Over the limit: `protocol.http.TooBigBody`, fault string `Body buffer overflow` (`develop/enabling-streaming`) | covered: `payloads.feature`; statuses 413 (request) and 502 (response) are `@assumed` |
| 10 KB request URL (414 `TooBigLine`, code `@assumed`); 60 KB request headers (431) and response headers (502) `TooBigHeaders` (`reference/limits`) | covered: `request_headers.feature` |
| The 30 MB system limit for buffered messages | covered in effect: the configurable limit is at most 30M |
| `allow.tls.session.resumption` (default true) | covered: `target_tls_validation.feature` |
| `use.proxy.host.header.with.target.uri` (default true) | covered: `request_headers.feature` |
| `use.proxy`, `use.proxy.tunneling` (hybrid's forward proxy, which the gateway does not have) | accepted without effect |
| `allow.post.without.content.length`, `allow.put.without.content.length`, `ignore.allow.header.for.405`, `supports.http11`, `compression.algorithm` (target) | not-supported (reported by `migrate-check`) |
| `X-Forwarded-For` (default false) | covered: `request_headers.feature` (the client's address, `@assumed`) |
| `compression.algorithm`, `HTTPHeader.allowDuplicates`, `HTTPHeader.multiValued`, `request.queryparams.ignore.content.type.charset` (proxy) | not-supported (reported by `migrate-check`) |
| `X-Apigee-*` request headers removed | covered: `request_headers.feature` |

## Backend TLS (`reference/api-proxy-configuration-reference#advancedtargetendpoint`, `system-administration/options-configuring-tls`, `deploy/load-balancing-across-backend-servers`)

Scenarios are in `crates/gw-runtime/tests/features/`, against a TLS backend with a test CA.

| Behaviour | Status |
|---|---|
| `TrustStore`: the backend is trusted when its chain ends in the store; otherwise not called | covered: `target_tls.feature` |
| `Enabled`: an `http://` URL is called without TLS even when true | covered: `target_tls.feature` |
| `Enabled` false with an `https://` URL: TLS is used and the block ignored; absent means on for https | covered: `target_tls_validation.feature` |
| No `TrustStore` | covered (`@assumed`: public web roots, stricter than Apigee): `target_tls.feature` |
| `ClientAuthEnabled` (default false) with `KeyStore` and `KeyAlias`: two-way TLS | covered: `target_mtls.feature`, `compat.feature` |
| `KeyStore` and `KeyAlias` required when `ClientAuthEnabled` is true | covered: `target_mtls.feature` (refused at deployment) |
| `IgnoreValidationErrors` (default false) | covered: `target_tls.feature` |
| `Enforce` true: strict validation, `IgnoreValidationErrors` ignored | covered: `target_tls.feature` |
| Expired and self-signed certificates: refused, accepted with `IgnoreValidationErrors`, refused again with `Enforce` | covered: `target_tls_validation.feature` |
| The environment flag `features.SSLInfo.Enforce` overrides `Enforce` both ways | covered: `target_tls_validation.feature` (the flag is read from the environment record's `properties`) |
| `Protocols` (all when absent); TLS 1.0/1.1 give `SslHandshakeFailed` | covered: `target_tls.feature` |
| `Ciphers` (all when absent), Java names | covered: `target_tls.feature` (TLS 1.3 names `@assumed`) |
| `CommonName` checked against the certificate | covered: `target_tls.feature` |
| `CommonName@wildcardMatch`, `commonName.wildcardMatch` | covered (`@assumed` meaning): `target_tls_validation.feature` |
| A name mismatch cannot be ignored with `IgnoreValidationErrors` | covered: `target_tls_validation.feature` |
| `ref://` references for `KeyStore` and `TrustStore`; changing a reference needs no redeploy | covered: `target_mtls.feature`, `compat.feature` |
| Flow variables in `Enabled`, `ClientAuthEnabled`, `KeyStore`, `KeyAlias`, `TrustStore` | covered: `target_mtls.feature` |
| Handshake failure: `messaging.adaptors.http.flow.SslHandshakeFailed` | covered: `target_tls.feature` (status 503 `@assumed`) |
| Target server `sSLInfo`: `enabled`, `clientAuthEnabled`, `keyStore`, `keyAlias`, `trustStore`, `ignoreValidationErrors`, `enforce`, `protocols`, `ciphers`, `commonName.value`; booleans bare or as strings | covered: `target_server_tls.feature` |
| The target server's `sSLInfo` takes precedence over the endpoint's `SSLInfo` | covered: `target_server_tls.feature` |
| A target server without `sSLInfo` uses the endpoint's | covered (`@assumed`): `target_server_tls.feature` |
| Health monitor `UseTargetServerSSLInfo` (default false) | covered: `health_monitor_tls.feature` |
| A new certificate needs a new keystore and a reference change (expiry handling) | not-covered |
| The `clientAuth` extended key usage requirement for client certificates | not-covered |

## LocalTargetConnection (`fundamentals/connecting-proxies-other-proxies`, `reference/api-proxy-configuration-reference#targetendpoint`)

| Behaviour | Status |
|---|---|
| `<APIProxy>` with `<ProxyEndpoint>` | covered: `crates/gw-runtime/tests/features/local_target.feature` |
| `<Path>` | covered: `local_target.feature` |
| `<Path>`, `<APIProxy>` and `<ProxyEndpoint>` as message templates | covered: `local_target.feature` |
| Verb, headers and body reach the chained proxy | covered: `local_target.feature` |
| Path suffix and query passed on; a proxy that is not deployed gives 404 | covered (`@assumed`): `local_target.feature` |
| Neither `<APIProxy>` nor `<Path>` | covered (`@gateway-only`, refused at deployment) |
| The client IP of a chained call is local; chained calls counted separately; no Debug for the name form | not-covered |

## Graceful shutdown (gateway-only)

| Behaviour | Status |
|---|---|
| Stop accepting; requests in flight and their PostClientFlow finish within the grace period; idle connections close at once; the rest is cut off when it ends | covered: `crates/gw-runtime/tests/features/graceful_shutdown.feature` |
| `rust-gateway run` does this on SIGTERM and SIGINT; `shutdown_grace_seconds` defaults to 30 | unit and end-to-end tests: `crates/gateway/tests/config.rs`, `tests/e2e/binary.rs` |

## Not yet tabled

No scenario and no table yet; the session that touches one adds it: ResponseCache,
PopulateCache, LookupCache, InvalidateCache, ResetQuota, BasicAuthentication,
AccessControl, CORS, DecodeJWT, VerifyJWT, GenerateJWT, HMAC,
JSONThreatProtection, RegularExpressionProtection, KeyValueMapOperations,
AccessEntity, JSONToXML, XMLToJSON, ServiceCallout, MessageLogging,
AssertCondition, the management API, `rust-gateway apply`.
