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

Scenarios are in `quota_policy.feature` unless another file is named.

| Behaviour | Status |
|---|---|
| Calls up to `<Allow count>` pass, the next gets `QuotaViolation`, 429, `policies.ratelimit.QuotaViolation`, the documented fault string | covered: `quota.feature`, `quota_policy.feature`, `compat.feature` |
| Limit, interval and time unit taken from the API product (`UseQuotaConfigInAPIProduct`, `countRef` / `ref`); the product wins over `DefaultConfig`; `DefaultConfig` applies when the product has none | covered: `quota.feature`, `quota_shared.feature`, `compat.feature` |
| No `type`: the count resets at the top of the hour (example of 07:35:28 / 08:00:00) | covered |
| `calendar`: refreshes every interval from `StartTime` (example of 10:30 + 5 hours); `StartTime` required; one-digit month accepted | covered |
| `flexi`: starts at the first request, resets one interval later | covered |
| `rollingwindow`: counts the requests of the preceding interval, exactly | covered |
| A rejected request is not counted | covered, `@assumed` (the page does not say) |
| No `type` with minute, day, week, month; month of 28 days for `calendar` / `flexi` | not-covered (unit tests only) |
| `<Allow>` default count 2000; `countRef` wins over `count`, `count` is the fallback | covered |
| `<Interval ref>`, `<TimeUnit ref>` win over the text | covered |
| `<Class>` with per-class `<Allow>` and counter; an unknown class is a violation; not with `<Identifier>` | covered |
| `<Identifier>` keeps separate counts | covered |
| `<MessageWeight>`; weight 0 does not affect the counter | covered |
| One policy attached in several flows keeps one counter | covered |
| `SharedName`, `CountOnly`, `EnforceOnly` (shared counters example) and their required combinations | covered: `quota_shared.feature`, `quota_policy.feature` |
| `<Distributed>` false: each node keeps its own count | covered: `quota_distributed.feature` (`@needs-redis`) |
| `<Distributed>` + `<Synchronous>` true: one count updated on every request | covered: `quota_distributed.feature` |
| `<Synchronous>` false: updates every 10 seconds; calls over the limit can get through meanwhile | covered: `quota_distributed.feature` |
| `<SyncIntervalInSeconds>`, `<SyncMessageCount>` | covered: `quota_distributed.feature` |
| "`SyncMessageCount` or 10 seconds, whichever comes first"; both elements together | not-covered |
| Flow variables `allowed.count`, `used.count`, `available.count`, `exceed.count`, `total.exceed.count`, `expiry.time`, `identifier`, `class`, `class.allowed/used/available/exceed.count`, `failed` | covered |
| `class.total.exceed.count` summed over all intervals | not-supported (it equals `class.exceed.count`) |
| Faults `InvalidMessageWeight`, `FailedToResolveQuotaIntervalReference`, `FailedToResolveQuotaIntervalTimeUnitReference` (500) | covered |
| Deployment errors `InvalidQuotaInterval`, `InvalidQuotaTimeUnit`, `InvalidQuotaType`, `InvalidStartTime`, `StartTimeNotSupported`, `InvalidSynchronizeIntervalForAsyncConfiguration`, `InvalidAsynchronizeConfigurationForSynchronousQuota` | covered |
| Product `quotaCounterScope` (`PROXY` / per-operation counters) | not-covered |
| `second` only for non-distributed quotas; sync interval at least 10 seconds (Limits page) | not-covered (not enforced) |

## ResetQuota (`reference/policies/reset-quota-policy`)

Scenarios are in `reset_quota.feature`.

| Behaviour | Status |
|---|---|
| `<Allow>` gives that many calls back on the `_default` counter | covered |
| `<Quota ref>`, `<Allow ref>`; `ref` wins, `name` / text is the fallback | covered |
| `<Identifier ref>` changes only that identifier's counter | covered |
| `<Class ref>` changes only that class's counter | covered |
| The counter of a quota with `UseQuotaConfigInAPIProduct` (and of a distributed one) | covered |
| `InvalidRLPolicy`, `FailedToResolveRLPolicy` (500), `FailedToResolveAllowCountRef` | covered (`InvalidRLPolicy` is raised for a name no Quota policy in the process has, not per proxy) |
| `InvalidCount` at deployment | covered |
| The change is discarded when the quota resets | not-covered |

## SpikeArrest (`reference/policies/spike-arrest-policy`)

Scenarios are in `spike_arrest.feature`.

| Behaviour | Status |
|---|---|
| `UseEffectiveCount` true: a sliding window allows bursts up to the rate; the next call gets `SpikeArrestViolation`, 429, `policies.ratelimit.SpikeArrestViolation`, the documented fault string | covered: `spike_arrest.feature`, `compat.feature` |
| The window slides: a call passes once the burst is a period old | covered |
| `UseEffectiveCount` false (the default): `5ps` is one call per 200 ms, `10ps` one per 100 ms, `30pm` one per 2 s | covered |
| A rate above 1000ps is whole requests per one-millisecond interval | covered, `@assumed` (the page gives no example above 1000ps) |
| `<Rate ref>` wins over the text; the text is the fallback | covered |
| `<Identifier>`; `<MessageWeight>` (10pm with weight 2 is five a minute) | covered |
| Flow variables `available.count`, `exceed.count`, `failed` | covered |
| Faults `FailedToResolveSpikeArrestRate`, `InvalidMessageWeight` (500); `InvalidAllowedRate` at deployment | covered |
| `failed` set by the fail-open path when the counter store is down | not-covered (unit test only) |
| Counts synchronized across nodes with `UseEffectiveCount` true | not-covered (true with a Redis store; no scenario) |
| `messagesPerPeriod`, `periodInMicroseconds`, `maxBurstMessageCount`, per-node rate division | not-supported |

## ResponseCache (`reference/policies/response-cache-policy`)

Scenarios are in `response_cache.feature`.

| Behaviour | Status |
|---|---|
| The 10-minute cache example: the second call is served from the cache, the backend is not called | covered |
| `<KeyFragment ref>` separates entries; `cachekey` in the `org__env__proxy__endpoint__fragment` form | covered |
| `<SkipCacheLookup>` skips the lookup and refreshes the entry | covered |
| `<SkipCachePopulation>` | covered |
| `<ExcludeErrorResponse>` default true: an error response is not cached | covered |
| `<ExcludeErrorResponse>` false; 3xx responses | not-covered |
| `<UseAcceptHeader>` true and its default false | covered |
| `<UseResponseCacheHeaders>`: the lowest of `ExpirySettings` and `s-maxage`, else `max-age`, else `Expires`; default false | covered |
| `<ExpirySettings>` `TimeoutInSeconds`, `ExpiryDate`, `TimeOfDay`, precedence, `ref` | covered for this family in `cache_policies.feature` (PopulateCache) |
| `<CacheResource>` and `cachename`; `cachehit` | covered |
| `<CacheLookupTimeoutInSeconds>` default 30: a slower lookup is a miss | not-covered by a scenario (unit test `traffic/cache.rs`; a scenario cannot slow the cache) |
| `invalidentry` | not-covered |
| `InvalidTimeout`, `InvalidMessagePatternForErrorCode` at deployment | covered |
| `InvalidCacheResourceReference`, `CacheNotFound` | not-supported (a named cache exists as soon as a policy names it) |
| `ResponseCacheStepAttachmentNotAllowedReq` / `Resp`; not allowed in a shared flow; 256 KB object and 2 KB key limits | not-supported |

## PopulateCache, LookupCache, InvalidateCache (`reference/policies/populate-cache-policy`, `lookup-cache-policy`, `invalidate-cache-policy`)

Scenarios are in `cache_policies.feature`.

| Behaviour | Status |
|---|---|
| A populated `<Source>` value is read back into `<AssignTo>`; nothing found leaves it unset | covered |
| `lookupcache.{policy}.cachehit`, `assignto`, `cachename`, `cachekey` | covered |
| `<Scope>` default `Exclusive`, `Global`, `Application`; `<Prefix>` replaces the scope; policies must agree on the key | covered |
| `<Scope>` `Proxy`, `Target` | not-covered (unit tests only) |
| `<ExpirySettings>`: `TimeoutInSeconds`, `ExpiryDate` (`mm-dd-yyyy`; in the past means 30 days), `TimeOfDay` (UTC), precedence, `ref` with text fallback | covered |
| `<CacheResource>` keeps entries apart from the shared cache | covered |
| InvalidateCache removes one entry; `<PurgeChildEntries>` removes all with the `<Prefix>` | covered |
| InvalidateCache `<CacheContext>` | not-covered (unit tests only) |
| `EntryCannotBeCached`, 500, `populatecache.{policy}.failed` | covered, `@assumed` (raised when the `Source` variable is not set) |
| LookupCache `<CacheLookupTimeoutInSeconds>` default 12 | not-covered by a scenario (unit test) |
| `InvalidTimeout` at deployment | covered |
| `InvalidCacheResourceReference`, `CacheNotFound` | not-supported |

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
| Load balancing, `MaxFailures`, health monitors, retries, timeouts, backend down | not-covered |
| Target `SSLInfo` | not-supported: `@gap-target-sslinfo` in `compat.feature` |

## Analytics record (`analytics/analytics-reference`)

The gateway's analytics log (`analytics_log: true`) writes one JSON record per
request, with Apigee's dimension and metric names. Scenarios are in
`analytics_log.feature`.

| Behaviour | Status |
|---|---|
| Dimensions `organization`, `environment`, `apiproxy`, `apiproxy_revision`, `proxy_basepath`, `proxy_pathsuffix`, `api_product`, `developer_app`, `developer_email`, `client_id`, `target`, `request_verb`, `response_status_code` | covered |
| `(not set)` for a consumer or target dimension with no value | covered |
| `is_error`, `ax_edge_execution_fault_code` | covered |
| Metrics `total_response_time`, `target_response_time`, `request_processing_latency`, `response_processing_latency` (milliseconds) | covered (lower bounds only) |
| `developer` (`org@@@id` form), `target_url`, `client_ip`, `request_uri`, `ax_execution_fault_flow_name` | written, not-covered |
| `total_response_time` from the client's first byte | not-supported: measured from the first flow to the end of PostClientFlow |
| `target_host`, `target_ip`, `target_response_code`, `target_basepath`, `target_error`, `policy_error`, `ax_cache_*`, `ax_ua_*`, `ax_resolved_client_ip`, `proxy_client_ip`, `x_apigee_mintng_*`, `access_token`, `environment group`, date dimensions | not-supported |

## Prometheus metrics (gateway-only)

No Apigee counterpart; `metrics.feature` and `metrics_store_errors.feature`
(`@gateway-only`) pin `/metrics` on the management listener without the admin
token: `gateway_requests_total` (proxy, status), `gateway_request_duration_seconds`,
`gateway_policy_executions_total` and `gateway_policy_duration_seconds` (policy, result),
`gateway_target_duration_seconds` (target endpoint), `gateway_faults_total` (fault
name), `gateway_requests_in_flight`, `gateway_snapshot_reloads_total`,
`gateway_store_errors_total` (store).

## Not yet tabled

No scenario and no table yet; the session that touches one adds it: BasicAuthentication,
AccessControl, CORS, DecodeJWT, VerifyJWT, GenerateJWT, HMAC,
JSONThreatProtection, RegularExpressionProtection, KeyValueMapOperations,
AccessEntity, JSONToXML, XMLToJSON, ServiceCallout, MessageLogging,
AssertCondition, the management API, `rust-gateway apply`.
