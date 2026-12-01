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
| Expired token (`access_token_expired`), revoked token (`access_token_not_approved`) | covered: `oauth_verify.feature`, `oauth_revoke.feature` |
| Password grant, refresh token, scopes, custom attributes | covered: `oauth_token.feature`, `oauth_refresh.feature`, `oauth_authorization_code.feature`, `oauth_info.feature` |
| `RFCCompliantRequestResponse` | covered: `oauth_refresh.feature`, `oauth_jwt_access_token.feature` |
| Authorization code and implicit grants, `InvalidateToken`, `ValidateToken`, JWT access tokens | covered: `oauth_authorization_code.feature`, `oauth_verify.feature`, `oauth_jwt_access_token.feature` |
| GetOAuthV2Info, SetOAuthV2Info, DeleteOAuthV2Info, RevokeOAuthV2 | covered: `oauth_info.feature`, `oauth_revoke.feature` |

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
| Load balancing, `MaxFailures`, health monitors, retries, timeouts, backend down | not-covered |
| Target `SSLInfo` | not-supported: `@gap-target-sslinfo` in `compat.feature` |

## Not yet tabled

No scenario and no table yet; the session that touches one adds it: ResponseCache,
PopulateCache, LookupCache, InvalidateCache, ResetQuota, BasicAuthentication,
AccessControl, CORS, DecodeJWT, VerifyJWT, GenerateJWT, HMAC,
JSONThreatProtection, RegularExpressionProtection, KeyValueMapOperations,
AccessEntity, JSONToXML, XMLToJSON, ServiceCallout, MessageLogging,
AssertCondition, the management API, `rust-gateway apply`.
