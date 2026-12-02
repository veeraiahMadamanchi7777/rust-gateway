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
| `InvalidApiKeyForGivenResource` (product does not allow the proxy, path or environment), 401 | covered: `api_key_cache.feature` (a deleted product) |
| `DeveloperStatusNotActive` 401, `invalid_client-app_not_approved` 401, `consumer_key_missing_api_product_association` 400 | covered: `api_key_cache.feature` |
| `<CacheExpiryInSeconds ref>`: the cache TTL, 1 to 180, default 180; the variable wins over the literal | covered: `api_key_cache.feature`; a literal outside 1..180 refused at deployment (`@assumed`) |
| Revoked key, revoked app, inactive developer, product removed from the key or deleted: refused on the next call although the records were cached (this gateway drops them on every change, so the TTL is only a safety net) | covered: `api_key_cache.feature`; on a second instance once the change feed delivers the change: `api_key_cache_cluster.feature` |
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
| `class.total.exceed.count` summed over all intervals | covered: `quota_units.feature` (kept in a counter next to the quota's that no interval resets) |
| Faults `InvalidMessageWeight`, `FailedToResolveQuotaIntervalReference`, `FailedToResolveQuotaIntervalTimeUnitReference` (500) | covered |
| Deployment errors `InvalidQuotaInterval`, `InvalidQuotaTimeUnit`, `InvalidQuotaType`, `InvalidStartTime`, `StartTimeNotSupported`, `InvalidSynchronizeIntervalForAsyncConfiguration`, `InvalidAsynchronizeConfigurationForSynchronousQuota` | covered |
| Product `quotaCounterScope`: `PRODUCT` one counter for every operation of the product across proxies; `OPERATION` (and unspecified) one per operation; an operation's own quota keeps its own counter (`PROXY` one per proxy is not-covered) | covered: `quota_counter_scope.feature` |
| `<TimeUnit>second</TimeUnit>` on a non-distributed quota | covered: `quota_units.feature` |
| `second` on a distributed quota refused with `InvalidQuotaTimeUnit`; a `SyncIntervalInSeconds` under 10 used as 10 | covered: `quota_units.feature`, `quota_distributed.feature` (`@assumed`: the page names no error for either) |

## ResetQuota (`reference/policies/reset-quota-policy`)

Scenarios are in `reset_quota.feature`.

| Behaviour | Status |
|---|---|
| `<Allow>` gives that many calls back on the `_default` counter | covered |
| `<Quota ref>`, `<Allow ref>`; `ref` wins, `name` / text is the fallback | covered |
| `<Identifier ref>` changes only that identifier's counter | covered |
| `<Class ref>` changes only that class's counter | covered |
| The counter of a quota with `UseQuotaConfigInAPIProduct` (and of a distributed one) | covered |
| `InvalidRLPolicy`, `FailedToResolveRLPolicy` (500), `FailedToResolveAllowCountRef` | covered (`InvalidRLPolicy` when the API proxy has no Quota policy of that name, a Quota of another proxy included; not checked for a ResetQuota in a shared flow) |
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
| Counts synchronized across nodes with `UseEffectiveCount` true ("distributed in a region"); with false each node smooths its own traffic | covered: `spike_arrest_distributed.feature` (`@needs-redis`) |
| `messagesPerPeriod`, `periodInMicroseconds`, `maxBurstMessageCount` | not-supported |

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
| `InvalidCacheResourceReference`, `CacheNotFound` | not applicable: on Apigee X a cache exists as soon as a policy names it (the management API's cache list is derived from the deployed policies), so no name is unknown; `CacheNotFound` is about a cache missing on one Message Processor, which has no equivalent here |
| A response over 256 KB is sent and not cached; a key over 2 KB is neither looked up nor stored (`#Usage_Notes`, `#CacheKeyElement`, `api-platform/reference/limits`) | covered: `response_cache.feature` (`@assumed`: the pages give the limits, not the behaviour past them) |
| `ResponseCacheStepAttachmentNotAllowedReq` / `Resp`; not allowed in a shared flow | not-supported |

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
| `InvalidCacheResourceReference`, `CacheNotFound` | not applicable (as for ResponseCache) |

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
| A refresh's `scope` filters the refresh token's scopes as generation does; none kept gives a token without scopes (`security/oauth/working-scopes#howarescopesassignedtoaccesstokens`, `access-tokens#refreshinganaccesstoken-optionalparameters`) | covered: `oauth_refresh.feature` |
| `RFCCompliantRequestResponse` | covered: `oauth_refresh.feature`, `oauth_jwt_access_token.feature` |
| Authorization code and implicit grants, `InvalidateToken`, `ValidateToken`, JWT access tokens | covered: `oauth_authorization_code.feature`, `oauth_verify.feature`, `oauth_jwt_access_token.feature` |
| `InvalidateToken` on a refresh token issued with a JWT access token is a runtime error (`security/oauth/validating-and-invalidating-access-tokens#revokingaccessandrefreshtokens-tokenstokenelement`); the token is unchanged | covered: `gw-policies/tests/security/oauth_invalidate_jwt.rs` (fault `invalid_refresh_token`, 401, `@assumed`: the page names none) |
| GetOAuthV2Info, SetOAuthV2Info, DeleteOAuthV2Info, RevokeOAuthV2 | covered: `oauth_info.feature`, `oauth_revoke.feature` |
| GetOAuthV2Info and SetOAuthV2Info refuse a revoked token with `invalid_access_token`, 500 (`get-oauth-v2-info-policy`, `#runtime-errors`; `set-oauth-v2-info-policy`, `#runtime-errors`; `oauth-http-status-code-reference` gives 404 instead) | covered: `oauth_info.feature` |
| VerifyAccessToken: a token with scopes passes only while one of them is among the scopes the app recognizes (its own, or the union of its approved products'); a token without scopes is unaffected; the call fails when none of the products specify scopes (`security/oauth/working-scopes#summary`, `#howarescopesassignedtoaccesstokens`) | covered: `oauth_verify.feature`, `oauth_jwt_access_token.feature`; the fault (`InvalidAPICallAsNoApiProductMatchFound`, 401) and its place after `<Scope>` and the product match are `@assumed` |
| `<CacheExpiryInSeconds ref>` for `VerifyAccessToken` (default 180; supported range 1 to 180) | covered: `oauth_verify.feature`; 0 refused at deployment, a literal over 180 deploys and is used as 180 (both `@assumed`: the page lists no error). The cache holds the key, app, developer and products, not the token record: a revoked token is refused at once |
| An expired token is still reported as expired, then purged three days after it expires (`api-platform/security/oauth/oauth-introduction`); the delay is `store.token_purge_seconds` | covered: `oauth_token_purge.feature`; an access token issued with a refresh token is kept as long as the refresh token (`@assumed`) |

## JavaScript (`reference/policies/javascript-policy`, `reference/javascript-object-model`)

Files: `javascript_policy.feature`, `javascript_object_model.feature`, `javascript_httpclient.feature`.

| Behaviour | Status |
|---|---|
| `<ResourceURL>jsc://...`, `context.getVariable` / `setVariable`, `properties.<name>` | covered: `compat.feature`, `javascript_object_model.feature` |
| The three documented samples: target-rewrite, the property sample, the `<Source>` sample | covered: `javascript_policy.feature` |
| `<Source>` wins over `<ResourceURL>`; `<IncludeURL>` files run first, in order | covered: `javascript_policy.feature` |
| `timeLimit`: "Javascript runtime exceeded limit of Nms"; the default when absent (200 ms) | covered (fault code and default `@assumed`): `javascript_policy.feature` |
| `ScriptExecutionFailed` with `Type: message. (file:line)` for RangeError, ReferenceError, SyntaxError, TypeError, URIError | covered: `javascript_policy.feature` |
| A thrown non-error value; `ScriptExecutionFailedLineNumber`; `ScriptSecurityError` | covered (`@assumed`: which errors get which code): `javascript_policy.feature` |
| `fault.name`, `javascript.{policy}.failed`, the documented fault rule | covered: `javascript_policy.feature` |
| Deployment errors `InvalidResourceUrlFormat`, `InvalidResourceUrlReference`, `WrongResourceType`, `NoResourceURLOrSource` | covered: `javascript_policy.feature` |
| `context.flow` in the four flows, with the page's two examples | covered: `javascript_object_model.feature` |
| `context.session` across the policies of one request, empty for the next | covered: `javascript_object_model.feature` |
| `context.removeVariable`; `setVariable("target.url")` | covered: `javascript_object_model.feature` |
| Request `headers`, `queryParams` (multi-value, `[i]`, `length()`), `method`, `body.asJSON`, `body.asForm`, `url` read and set | covered: `javascript_object_model.feature` |
| Response `headers`, `status.code`, `status.message`, `content` read and set | covered: `javascript_object_model.feature` |
| `content.asXML` as a string (comments removed) and walked by element name | covered (E4X `.@attr` is not parsed; `['@attr']` reads an attribute): `javascript_object_model.feature` |
| `properties` (the JS-1 and JS-2 examples), read-only between requests | covered (read-only `@assumed`): `javascript_object_model.feature` |
| `print()` (the debug example) | covered (output kept in `javascript.{policy}.print`, `@assumed`: no Debug tool) |
| `crypto.getSHA1`, `getSHA256`, `getSHA512`, `getMD5`, `getHash`, `update`, `digest`, `digest64`; the crypto sample | covered: `javascript_object_model.feature` |
| `crypto.dateFormat(format, [timezone], [time])` with the page's patterns | covered: `javascript_object_model.feature` (zones: UTC, GMT offsets, US zones, every tz database region ID) |
| `crypto.dateFormat` with a tz database region ID (`Europe/London`, `Asia/Kolkata`) | covered: `javascript_object_model.feature` |
| `httpClient.get`, `send`, `Request`, the exchange (`isComplete`, `waitForComplete`, `isSuccess`, `isError`, `getResponse`, `getError`), callbacks, parallel requests | covered: `javascript_httpclient.feature` |
| 4xx/5xx is not an `isError()`; a refused connection is | covered: `javascript_httpclient.feature` |
| `Request(url, verb, headers, body)`; waiting counts towards `timeLimit` | covered (`@assumed`): `javascript_httpclient.feature` |
| `crypto.wsSecRsaSign`, `crypto.wsSecRsaValidate` | not-supported (a call fails and says so; `@gateway-only` scenario) |
| `<SSLInfo>` for httpClient: `TrustStore`, two-way TLS with `KeyStore` (through a reference) and `KeyAlias` | covered: `javascript_httpclient_tls.feature` |
| `languageVersion` | not-supported (reported by `migrate-check`) |
| `request.content.asJSON` converting large integers in place | not-covered |

## FlowCallout and shared flows (`reference/policies/flow-callout-policy`)

| Behaviour | Status |
|---|---|
| The shared flow's steps run in the calling proxy's flow | covered: `compat.feature` |
| A fault in the shared flow stops the proxy with that fault | covered: `compat.feature` |
| The String-Handler sample with `<Parameters>` | covered: `flow_callout.feature` |
| `<Parameter>` with `value`, `ref`, a literal and a `{variable}` | covered: `flow_callout.feature` |
| Parameters "visible only during the shared flow's execution" | covered: `flow_callout.feature` |
| `apigee.edge.sharedflow.name` during the shared flow, and only then | covered: `flow_callout.feature` |
| One shared flow calling another | covered: `flow_callout.feature` |
| `flow.SharedFlowNotFound`, 500 | covered: `flow_callout.feature` |
| A FlowCallout without `<SharedFlowBundle>` is refused at deployment | covered (`@assumed`): `flow_callout.feature` |
| `apigee.edge.flowhook.name` and `apigee.edge.sharedflow.name` while a flow hook's shared flow runs, and only then | covered: `flow_hook_variables.feature` |

## ServiceCallout (`reference/policies/service-callout-policy`)

Files: `service_callout.feature`, `service_callout_tls.feature`.

| Behaviour | Status |
|---|---|
| `<Request>` built inline (`Set`, `Add`, `Copy`), or from a variable made earlier (the geocoding samples) | covered |
| `clearPayload` (default true) and `variable` (default `servicecallout.request`) | covered |
| `IgnoreUnresolvedVariables` (default false) | covered |
| `<Response>`: the response kept in the named variable, its headers and content as variables | covered |
| No `<Response>`: the call is made, the flow does not wait, a failure is not seen | covered |
| `<Timeout>` (default 55000): a slower service fails the policy with 500 | covered |
| `<URL>` with variables; `servicecallout.requesturi`, `servicecallout.{policy}.target.url` | covered |
| `<LoadBalancer>` with target servers and `<Path>` (the documented sample) | covered; `Weighted`, `MaxFailures`, `IsFallback`, `RetryEnabled` by unit tests only |
| `LeastConnections` on a tie picks the first listed server, as target endpoints do (the algorithms are shared: `gw_domain::balancer`) | covered: `service_callout.feature` (`@assumed`: the page does not say who wins a tie) |
| `<LocalTargetConnection>` by `<APIProxy>`/`<ProxyEndpoint>` and by `<Path>` | covered (`compat/data-manager`) |
| `<SSLInfo>`: one-way, two-way with `ref://` key store, trust store; a target server's `sSLInfo` | covered: `service_callout_tls.feature` |
| `servicecallout.{policy}.expectedcn` | covered (`@assumed`: the CommonName or the URL host) |
| `ExecutionFailed` (error status, unreachable, untrusted certificate), `RequestVariableNotMessageType` (the documented error response), `RequestVariableNotRequestMessageType` | covered |
| `servicecallout.{policy}.failed` in a fault rule | covered |
| Deployment errors `URLMissing`, `ConnectionInfoMissing`, `InvalidTimeoutValue` | covered |
| `<HTTPTargetConnection>/<Authentication>` (`GoogleAccessToken`, `GoogleIDToken`), `googletoken.EmptyIDTokenAudience`, `GoogleTokenGenerationFailure`, `FAILED_PRECONDITION`, `PERMISSION_DENIED` | not-supported (refused by name; `@gateway-only` scenario) |
| Gateway-only `<Authentication><AwsSigV4>`: the call signed with AWS Signature Version 4; `steps.servicecallout.AwsSigV4CredentialsMissing` | covered: `service_callout_aws_sigv4.feature` (`@gateway-only`) |
| `<HTTPTargetConnection>/<Properties>` other than `success.codes` (such as `request.retain.headers`) | not-covered |

## MessageLogging (`reference/policies/message-logging-policy`)

File: `message_logging.feature`.

| Behaviour | Status |
|---|---|
| The Syslog sample (TCP, `FormatMessage`, `DateFormat`, `logLevel` ALERT) | covered |
| Defaults: UDP, port 514, host localhost, `FormatMessage` false (priority and date kept), `DateFormat` `yyyy-MM-dd'T'HH:mm:ss.SSSZ`, `logLevel` INFO (`<14>`) | covered (unformatted layout `@assumed`) |
| `FormatMessage` true: `<pri>1 date uuid Apigee - - - message` | covered |
| `PayloadOnly` overrides `FormatMessage` | covered |
| `logLevel` ALERT, ERROR, WARN change the priority | covered (`@assumed`: severities 1, 3, 4) |
| Default variable values: `{var:default}` and `defaultVariableValue` | covered |
| The Syslog over TLS sample; an empty `SSLInfo` means no TLS; TLS needs TCP (`InvalidProtocol`) | covered |
| Logging is asynchronous: a slow or unreachable syslog server never delays or fails the call | covered |
| In the PostClientFlow with `message.*` | covered |
| `InvalidJsonMessage`, `messagelogging.{policy}.failed`, `messagelogging.failed`, the documented fault rule | covered |
| `InvalidProtocol`, `InvalidPort` | covered |
| `StepDefinitionExecutionFailed` | not-covered (nothing in this policy raises it) |
| `<SSLInfo>` `TrustStore`, and `ClientAuthEnabled` with `KeyStore` / `KeyAlias` (two-way TLS), from the environment's records | covered: `message_logging_tls_stores.feature` |
| `<SSLInfo>` `Ciphers`, `Protocols`, `CommonName`, `IgnoreValidationErrors` | not-supported (reported by `migrate-check`) |
| `<CloudLogging>`, `InvalidGoogleCloudLogName`, `TooManyPendingLoggingRequest` | not-supported (refused at deployment; `@gateway-only` scenarios) |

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

## Read-only variables (`reference/variables-reference`)

| Behaviour | Status |
|---|---|
| `apiproxy.name`, `environment.name`, `proxy.name` keep their values after a policy tries to write them (the "Read only" column) | covered: `read_only_variables.feature` |
| AssignMessage `<AssignVariable>` on a read-only variable raises `SetVariableFailed` | covered, @assumed: `read_only_variables.feature` |
| JavaScript `context.setVariable` / `removeVariable` on a read-only variable throw | covered, @assumed: `read_only_variables.feature` |
| A proxy that writes `apiproxy.name` keeps its quota counters | covered, @assumed: `read_only_variables.feature` |
| ExtractVariables on any read-only variable raises `ImmutableVariable` | covered (for `apiproxy.name` and the others it listed before): `extract_variables_errors.feature` |
| KeyValueMapOperations `assignTo`, HMAC `<Output>`, GenerateJWT `<OutputVariable>` and FlowCallout parameters leave a read-only variable (`gateway.*` included) as it is | covered, @gateway-only (KVM, FlowCallout): `read_only_variables.feature`, `flow_callout.feature` |

## Multi-valued message variables (`reference/variables-reference`)

| Behaviour | Status |
|---|---|
| `request.header.h.N` splits the header's values by commas, indexed from 1 | covered: `multi_valued_variables.feature` |
| `request.header.h.values.count`, `.values.string` | covered: `multi_valued_variables.feature` |
| `request.queryparam.q.N`, `.values` (`['hello', 'world']`), `.values.count` | covered: `multi_valued_variables.feature` |
| `request.queryparams.names.string`; `headers.*` and `formparams.*` `count`, `names`, `names.string` | covered, @assumed (a repeated name listed once): `multi_valued_variables.feature` |
| `request.formparam.f`, `.N`, `.values.count`, read from a form body | covered, @assumed (indexing as for query parameters): `multi_valued_variables.feature` |
| Writing an indexed variable (`request.queryparam.type.1`) | not-supported |
| A query parameter is read decoded (`request.queryparam.*`, ExtractVariables, RegularExpressionProtection, OAuthV2); `request.uri` and the target's query string encode it again | covered, @assumed: `query_parameters.feature` |

## Endpoint transport properties (`reference/endpoint-properties-reference`)

Scenarios are in `crates/gateway/tests/features/`.

| Behaviour | Status |
|---|---|
| `io.timeout.millis`: a slower backend gets 504 Gateway Timeout; a faster one is answered | covered: `target_timeouts.feature` |
| Fault code `messaging.adaptors.http.flow.GatewayTimeout`, fault string `Gateway Timeout` | covered (`@assumed`: not on the page): `target_timeouts.feature` |
| `connect.timeout.millis`: 503 when the connection is not made in time; per target | covered: `target_timeouts.feature` |
| Fault code `messaging.adaptors.http.flow.ServiceUnavailable` for a connect timeout | covered (`@assumed`): `target_timeouts.feature` |
| Defaults `io.timeout.millis` 55000, `connect.timeout.millis` 3000, `keepalive.timeout.millis` 60000 | not-covered (applied; too slow to pin in a scenario) |
| `keepalive.timeout.millis`: idle pooled connections are closed after it | not-covered (applied as the pool's idle timeout) |
| Up to three retries with a LoadBalancer and `RetryEnabled` | covered: `gw-runtime/tests/targets.rs` (`a_request_is_retried_at_most_three_times`) |
| 504 instead of 503 for a connect timeout behind a LoadBalancer ("in some cases") | not-supported (503) |
| 408 Request Timeout when reading the client's request times out | covered: `gw-runtime/tests/slow_client.rs`; the proxy endpoint's `io.timeout.millis` (default 55000) bounds each pause, @assumed |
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
| `ignore.allow.header.for.405`: a backend's 405 reaches the client as 405, or 502 when false | covered: `status_405.feature` |
| `compression.algorithm` (target): gzip, deflate or none, re-encoding a compressed request | covered: `target_compression.feature` |
| `supports.http11` (target): HTTP/1.0 to the target when false or when the client sent HTTP/1.0; `request.version` set from the client's request | covered: `target_http_version.feature` (the HTTP/1.0 client case not-covered) |
| `allow.post.without.content.length`, `allow.put.without.content.length` | not-supported (reported by `migrate-check`) |
| `X-Forwarded-For` (default false) | covered: `request_headers.feature` (the client's address, `@assumed`) |
| `compression.algorithm`, `HTTPHeader.allowDuplicates`, `HTTPHeader.multiValued`, `request.queryparams.ignore.content.type.charset` (proxy) | not-supported (reported by `migrate-check`) |
| `X-Apigee-*` request headers removed | covered: `request_headers.feature` |

## Backend TLS (`reference/api-proxy-configuration-reference#advancedtargetendpoint`, `system-administration/options-configuring-tls`, `deploy/load-balancing-across-backend-servers`)

Scenarios are in `crates/gateway/tests/features/`, against a TLS backend with a test CA.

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
| `<APIProxy>` with `<ProxyEndpoint>` | covered: `crates/gateway/tests/features/local_target.feature` |
| `<Path>` | covered: `local_target.feature` |
| `<Path>`, `<APIProxy>` and `<ProxyEndpoint>` as message templates | covered: `local_target.feature` |
| Verb, headers and body reach the chained proxy | covered: `local_target.feature` |
| Path suffix and query passed on; a proxy that is not deployed gives 404 | covered (`@assumed`): `local_target.feature` |
| Neither `<APIProxy>` nor `<Path>` | covered (`@gateway-only`, refused at deployment) |
| The client IP of a chained call is local | covered: `gw-runtime/tests/chained_client_ip.rs` |
| Chained calls counted separately; no Debug for the name form | not-covered |

## Graceful shutdown (gateway-only)

| Behaviour | Status |
|---|---|
| Stop accepting; requests in flight and their PostClientFlow finish within the grace period; idle connections close at once; the rest is cut off when it ends | covered: `crates/gateway/tests/features/graceful_shutdown.feature` |
| `rust-gateway run` does this on SIGTERM and SIGINT; `shutdown_grace_seconds` defaults to 30 | unit and end-to-end tests: `crates/gateway/tests/config.rs`, `tests/e2e/binary.rs` |

## ExtractVariables (`reference/policies/extract-variables-policy`)

Generated from the scenarios: one row per scenario, titled by the behaviour it pins. "assumed" rows are tagged `@assumed` (the page does not state the value); "gateway-only" rows are about this gateway's tooling.

| Behaviour | Status |
|---|---|
| The documented URI sample sets urirequest.id from the path after the base path | covered: `extract_variables.feature` |
| ignoreCase is false unless set, so a path in another case does not match | covered: `extract_variables.feature` |
| Of the two documented URIPath patterns the one with more path segments is used | covered: `extract_variables.feature` |
| URIPath and QueryParam do nothing when the source is a response | covered: `extract_variables.feature` |
| A single pattern sets the variable to what follows /a/ | covered: `extract_variables.feature` |
| With three patterns the matching one with the longest path is used, and none matching sets nothing | covered: `extract_variables.feature` |
| A pattern with two variables sets both | covered: `extract_variables.feature` |
| In a path * matches one segment and ** any number of segments | covered: `extract_variables.feature` |
| A single * does not match two segments | covered: `extract_variables.feature` |
| The documented query parameter sample sets queryinfo.dbncode | covered: `extract_variables.feature` |
| The documented sample reads two query parameters with the same name | covered: `extract_variables.feature` |
| w.2 is the second query parameter named w, and is empty when there is none | covered: `extract_variables.feature` |
| % makes a brace literal, so the pattern matches "{user} Steve" and not "user Steve" | covered: `extract_variables.feature` |
| The documented header sample takes the token out of the Authorization header | covered: `extract_variables.feature` |
| With ignoreCase false a header in another case does not match and no variable is created | covered: `extract_variables.feature` |
| A header is read from a response message | covered: `extract_variables.feature` |
| myHeader.2 is the second header named myHeader | covered: `extract_variables.feature` |
| myHeader.values lists every header named myHeader | covered (assumed): `extract_variables.feature` |
| In a header pattern * matches any number of characters | covered: `extract_variables.feature` |
| The documented form parameter pattern takes the user out of the greeting | covered: `extract_variables.feature` |
| Form parameters are not extracted when the Content-Type is not a form | covered: `extract_variables.feature` |
| The documented pattern takes a value out of a variable | covered (assumed): `extract_variables.feature` |
| The documented pattern takes two values out of a variable | covered: `extract_variables.feature` |
| The element reference's Variable reads request.content | covered: `extract_variables.feature` |
| Without a VariablePrefix the variable is named user, with myprefix it is myprefix.user | covered: `extract_variables.feature` |
| A token in the query parameter is overwritten by one in the header | covered: `extract_variables.feature` |
| Without a Source the policy reads the request in the request flow | covered: `extract_variables.feature` |
| Without a Source the policy reads the response in the response flow | covered: `extract_variables.feature` |
| clearPayload="true" empties the source message after the extraction | covered: `extract_variables.feature` |
| clearPayload is false unless set, so the payload is kept | covered: `extract_variables.feature` |
| An empty JSON payload fails with ExecutionFailed | covered: `extract_variables_errors.feature` |
| A malformed JSON payload fails with ExecutionFailed | covered: `extract_variables_errors.feature` |
| An empty XML payload fails with ExecutionFailed | covered: `extract_variables_errors.feature` |
| A malformed XML payload fails with ExecutionFailed | covered: `extract_variables_errors.feature` |
| Writing to an immutable variable fails with ImmutableVariable | covered (assumed): `extract_variables_errors.feature` |
| A JSONPath to an object the payload does not have fails with InvalidJSONPath | covered: `extract_variables_errors.feature` |
| A JSONPayload whose Source variable does not exist fails with JsonPathParsingFailure | covered (assumed): `extract_variables_errors.feature` |
| Variables nested under one another by dots fail with SetVariableFailed | covered: `extract_variables_errors.feature` |
| A response source in the request flow fails with SourceMessageNotAvailable | covered: `extract_variables_errors.feature` |
| A source that is not defined fails with SourceMessageNotAvailable | covered: `extract_variables_errors.feature` |
| A JSON value that is not of the Variable's type fails with UnableToCast | covered: `extract_variables_errors.feature` |
| An XML value that is not of the Variable's type fails with UnableToCast | covered: `extract_variables_errors.feature` |
| The documented fault rule runs on extractvariables.<policy>.failed and fault.name | covered: `extract_variables_errors.feature` |
| With continueOnError="true" the flow continues after the policy fails | covered: `extract_variables_errors.feature` |
| With enabled="false" the policy is not enforced | covered: `extract_variables_errors.feature` |
| With IgnoreUnresolvedVariables true a JSONPath the payload lacks creates no variable | covered (assumed): `extract_variables_errors.feature` |
| IgnoreUnresolvedVariables is false unless set, so a referenced variable that does not exist is an error | covered (assumed): `extract_variables_errors.feature` |
| With IgnoreUnresolvedVariables true a referenced variable that does not exist is treated as empty | covered: `extract_variables_errors.feature` |
| A pattern that does not match creates no variable and is no error, whatever IgnoreUnresolvedVariables is | covered: `extract_variables_errors.feature` |
| migrate-check lists a policy with every element of the reference as supported | covered (gateway-only): `extract_variables_errors.feature` |
| A policy with nothing to extract is refused with NothingToExtract | covered: `extract_variables_errors.feature` |
| A namespace prefix without a URI is refused with NONEmptyPrefixMappedToEmptyURI | covered: `extract_variables_errors.feature` |
| A namespace prefix defined twice is refused with DuplicatePrefix | covered: `extract_variables_errors.feature` |
| An XMLPayload without an XPath is refused with NoXPathsToEvaluate | covered: `extract_variables_errors.feature` |
| An empty XPath is refused with EmptyXPathExpression | covered: `extract_variables_errors.feature` |
| A JSONPayload without a JSONPath is refused with NoJSONPathsToEvaluate | covered: `extract_variables_errors.feature` |
| An empty JSONPath is refused with EmptyJSONPathExpression | covered (assumed): `extract_variables_errors.feature` |
| A QueryParam without a name is refused with MissingName | covered: `extract_variables_errors.feature` |
| A payload Variable without a name is refused with MissingName | covered: `extract_variables_errors.feature` |
| A Pattern that names no variable is refused with PatternWithoutVariable | covered: `extract_variables_errors.feature` |
| A Pattern whose braces are not closed is refused with InvalidPattern | covered (assumed): `extract_variables_errors.feature` |
| A nodeset Variable whose XPath is not a node-set is refused with CannotBeConvertedToNodeset | covered: `extract_variables_errors.feature` |
| A JSONPath that does not compile is refused with JSONPathCompilationFailed | covered: `extract_variables_errors.feature` |
| An XPath with a prefix that is not declared is refused with XPathCompilationFailed | covered: `extract_variables_errors.feature` |
| An XPath on an axis Apigee does not support is refused when deployed | covered (gateway-only): `extract_variables_errors.feature` |
| The documented JSON sample sets the latitude and longitude of the response | covered (assumed): `extract_variables_payload.feature` |
| Every Variable is evaluated, each with its documented type | covered: `extract_variables_payload.feature` |
| A Variable without a type holds the value as text | covered (assumed): `extract_variables_payload.feature` |
| A JSONPath written as a message template is resolved from the variable | covered: `extract_variables_payload.feature` |
| JSON is extracted only when the Content-Type is application/json | covered: `extract_variables_payload.feature` |
| JSON is extracted from a variable named in Source | covered (assumed): `extract_variables_payload.feature` |
| The documented XML sample sets the travel mode, duration and time unit | covered: `extract_variables_payload.feature` |
| A namespace declared in Namespaces is used in the XPath | covered: `extract_variables_payload.feature` |
| Without namespaces in the XPath the Namespaces element is left out | covered: `extract_variables_payload.feature` |
| Every documented type of an XML Variable | covered: `extract_variables_payload.feature` |
| The type of an XML Variable is boolean unless set | covered: `extract_variables_payload.feature` |
| An XPath that selects nothing creates no variable, whatever its type | covered: `extract_variables_payload.feature` |
| stopPayloadProcessing="true" stops after one variable is populated | covered: `extract_variables_payload.feature` |
| stopPayloadProcessing is false unless set, so every variable is populated | covered: `extract_variables_payload.feature` |
| An XPath is not a message template: braces are matched as written | covered: `extract_variables_payload.feature` |
| The documented alternatives to the unsupported axes: match by attribute and by index | covered: `extract_variables_payload.feature` |
| XML is extracted only for text/xml, application/xml and application/*+xml | covered: `extract_variables_payload.feature` |
| A charset parameter on the Content-Type does not stop the extraction | covered (assumed): `extract_variables_payload.feature` |
| XML is extracted from a variable named in Source | covered (assumed): `extract_variables_payload.feature` |
| An XMLPayload policy works the same from the YAML form of the bundle | covered (gateway-only): `extract_variables_payload.feature` |
| `InstantiationFailed`, `JSONPathCompilationFailed` as a separate runtime case | not-covered (a policy that cannot be built is refused at deployment) |
| XPath `parent`, `ancestor`, `following`, `preceding` axes | not-supported, as on Apigee: refused at deployment as `XPathCompilationFailed` |

## AssignMessage (`reference/policies/assign-message-policy`)

Generated from the scenarios: one row per scenario, titled by the behaviour it pins. "assumed" rows are tagged `@assumed` (the page does not state the value); "gateway-only" rows are about this gateway's tooling.

| Behaviour | Status |
|---|---|
| Sample 1 adds a header to the request | covered: `assign_message.feature` |
| Sample 2 deletes the payload from the response | covered: `assign_message.feature` |
| Sample 3 adds a header to the existing response | covered: `assign_message.feature` |
| Sample 5 removes the apikey query parameter from the request | covered: `assign_message.feature` |
| Sample 6 sets variables, reads them and puts them in the response payload | covered: `assign_message.feature` |
| The actions run in the order they are written | covered: `assign_message.feature` |
| The policy the Apigee UI inserts deploys and runs as it is | covered: `assign_message.feature` |
| By default an unresolved variable stops processing with UnresolvedVariable | covered: `assign_message.feature` |
| False stops processing on an unresolved variable | covered: `assign_message.feature` |
| True ignores the unresolved variable and no fault is thrown | covered: `assign_message.feature` |
| A variable that resolves is used whatever the setting | covered: `assign_message.feature` |
| An ignored unresolved variable renders as nothing | covered (assumed): `assign_message.feature` |
| continueOnError lets the flow go on after the fault | covered: `assign_message.feature` |
| A Copy source that is not a message raises VariableOfNonMsgType | covered: `assign_message.feature` |
| An AssignVariable that cannot get its value raises SetVariableFailed | covered (assumed): `assign_message.feature` |
| The documented fault rule answers a VariableOfNonMsgType fault | covered: `assign_message.feature` |
| The documented fault rule answers a SetVariableFailed fault | covered: `assign_message.feature` |
| Index 0 in a Copy is refused with InvalidIndex | covered: `assign_message.feature` |
| A negative index in a Remove is refused with InvalidIndex | covered: `assign_message.feature` |
| An AssignVariable without a Name is refused with InvalidVariableName | covered: `assign_message.feature` |
| An AssignVariable with an empty Name is refused with InvalidVariableName | covered: `assign_message.feature` |
| A payload that cannot be read as a message template is refused with InvalidPayload | covered (assumed): `assign_message.feature` |
| AssignVariable with PropertySetRef is deployed | covered (gateway-only): `assign_message.feature` |
| migrate-check lists a policy with PropertySetRef as supported | covered (gateway-only): `assign_message.feature` |
| PropertySetRef reads the set and key named by request headers (Example 1) | covered: `property_set_ref.feature` |
| PropertySetRef reads a property set stored in the environment | covered: `property_set_ref.feature` |
| Value takes precedence over PropertySetRef | covered: `property_set_ref.feature` |
| A missing key assigns nothing when unresolved variables are ignored | covered (assumed): `property_set_ref.feature` |
| Set with Authentication is refused at deployment | covered (gateway-only): `assign_message.feature` |
| A policy that uses only what the gateway reads is reported as supported | covered (gateway-only): `assign_message.feature` |
| Add/Headers adds a header to the request sent to the target | covered: `assign_message_add_set.feature` |
| Add gives a header that exists one more value | covered: `assign_message_add_set.feature` |
| Add/QueryParams adds a query parameter to the request | covered: `assign_message_add_set.feature` |
| Add/QueryParams and Add/FormParams have no effect on a response | covered: `assign_message_add_set.feature` |
| Empty groups under Add add nothing | covered: `assign_message_add_set.feature` |
| Add/FormParams adds a form parameter and marks the request as a form | covered: `assign_message_add_set.feature` |
| A query parameter is swapped to a form parameter | covered: `assign_message_add_set.feature` |
| Three query parameters become form parameters and the query string is removed | covered: `assign_message_add_set.feature` |
| Add keeps the form parameters the request has | covered: `assign_message_add_set.feature` |
| Set/Headers sets a header on the request | covered: `assign_message_add_set.feature` |
| Set overwrites every value of a header that exists | covered: `assign_message_add_set.feature` |
| Set/Headers sets a header on the response from a variable | covered: `assign_message_add_set.feature` |
| Empty groups under Set set nothing | covered: `assign_message_add_set.feature` |
| Set/Payload overwrites the response payload and its Content-Type | covered: `assign_message_add_set.feature` |
| Set/Payload sets a plain text payload | covered: `assign_message_add_set.feature` |
| Set/FormParams sets a form parameter on a new custom request | covered: `assign_message_add_set.feature` |
| Set/FormParams overwrites a form parameter of the request | covered: `assign_message_add_set.feature` |
| Set/QueryParams sets a query parameter from a header | covered: `assign_message_add_set.feature` |
| Query parameters, form parameters, the verb and the version are not set on a response | covered: `assign_message_add_set.feature` |
| Set/StatusCode sets the status code of the response | covered: `assign_message_add_set.feature` |
| Set/StatusCode is a message template | covered: `assign_message_add_set.feature` |
| Set/StatusCode has no effect on a request | covered: `assign_message_add_set.feature` |
| A new response has the status code 200 | covered: `assign_message_add_set.feature` |
| Set/Verb sets the verb of the request | covered: `assign_message_add_set.feature` |
| Set/Verb is a message template | covered: `assign_message_add_set.feature` |
| Set/Version sets the HTTP version of the request | covered: `assign_message_add_set.feature` |
| Set/Version is a message template | covered: `assign_message_add_set.feature` |
| Set/Path sets the path of a custom request | covered (assumed): `assign_message_add_set.feature` |
| Set/ReasonPhrase sets the reason phrase of the response | covered (assumed): `assign_message_add_set.feature` |
| The target URL is overridden with AssignVariable in the target endpoint | covered: `assign_message_add_set.feature` |
| Without AssignTo the policy acts on the request in the request flow and on the response in the response flow | covered: `assign_message_assign_to.feature` |
| An AssignTo without text and createNew false acts on the message of the flow, whatever its type says | covered: `assign_message_assign_to.feature` |
| createNew true without a name replaces the request, and what it held is lost | covered: `assign_message_assign_to.feature` |
| createNew true with type response replaces the response | covered: `assign_message_assign_to.feature` |
| createNew true with a name creates a custom request and the flow goes on with the original | covered: `assign_message_assign_to.feature` |
| createNew true without a type creates a request in the request flow | covered: `assign_message_assign_to.feature` |
| createNew true without a type creates a response in the response flow | covered: `assign_message_assign_to.feature` |
| createNew false continues with a custom message that exists | covered: `assign_message_assign_to.feature` |
| createNew false with a name that cannot be resolved is an error | covered (assumed): `assign_message_assign_to.feature` |
| createNew false with a name that is not a message is an error | covered (assumed): `assign_message_assign_to.feature` |
| Without createNew a name that resolves to a message is used as it is | covered: `assign_message_assign_to.feature` |
| Without createNew a name that cannot be resolved is created with the given type | covered: `assign_message_assign_to.feature` |
| Without createNew a name that is not a message is replaced by a new message | covered: `assign_message_assign_to.feature` |
| A custom request takes a header from the request, a query parameter and a verb | covered: `assign_message_assign_to.feature` |
| The custom request sample enters the fault state when its variable does not exist | covered: `assign_message_assign_to.feature` |
| A custom request with a verb and a payload is sent by a ServiceCallout | covered: `assign_message_assign_to.feature` |
| A header of a named custom response is put into the request | covered: `assign_message_assign_to.feature` |
| A header, three form parameters, the path and all query parameters are copied to a new request | covered: `assign_message_copy.feature` |
| A Copy with no child elements copies every part of the source message | covered: `assign_message_copy.feature` |
| Without a source the message of the current flow is copied from | covered: `assign_message_copy.feature` |
| A source that cannot be resolved has no effect | covered: `assign_message_copy.feature` |
| A source that is the destination message has no effect | covered: `assign_message_copy.feature` |
| One form parameter is copied and the destination becomes a form | covered: `assign_message_copy.feature` |
| An empty FormParams copies all form parameters | covered: `assign_message_copy.feature` |
| Three form parameters are copied by name | covered: `assign_message_copy.feature` |
| The second value of a form parameter is copied by index | covered: `assign_message_copy.feature` |
| An indexed form parameter with only one value is not copied | covered: `assign_message_copy.feature` |
| Form parameters are not copied from a source that is not a form | covered: `assign_message_copy.feature` |
| One header is copied by name | covered: `assign_message_copy.feature` |
| An empty Headers copies all headers | covered: `assign_message_copy.feature` |
| The second value of a header is copied by index | covered: `assign_message_copy.feature` |
| An indexed header with only one value is not copied | covered: `assign_message_copy.feature` |
| A header whose entry says false is not copied | covered: `assign_message_copy.feature` |
| Headers are copied from a request to a response | covered: `assign_message_copy.feature` |
| Path true copies the path to the new request | covered: `assign_message_copy.feature` |
| The path, the verb, the query parameters and the version are not copied to a response | covered: `assign_message_copy.feature` |
| Payload true copies the request payload to the response | covered: `assign_message_copy.feature` |
| Parts that are not named, or are named false, are not copied | covered: `assign_message_copy.feature` |
| One query parameter is copied by name | covered: `assign_message_copy.feature` |
| An empty QueryParams copies all query parameters | covered: `assign_message_copy.feature` |
| The second value of a query parameter is copied by index | covered: `assign_message_copy.feature` |
| An indexed query parameter with only one value is not copied | covered: `assign_message_copy.feature` |
| StatusCode true copies the status code to a new response | covered: `assign_message_copy.feature` |
| The status code is not copied to a request | covered: `assign_message_copy.feature` |
| Verb true copies the verb to the new request | covered: `assign_message_copy.feature` |
| Version true copies the HTTP version to the new request | covered: `assign_message_copy.feature` |
| ReasonPhrase true copies the reason phrase to a new response | covered (assumed): `assign_message_copy.feature` |
| The body is removed from the response and the headers stay | covered: `assign_message_remove.feature` |
| All form parameters and one query parameter are removed | covered: `assign_message_remove.feature` |
| An empty Remove removes everything from the message | covered: `assign_message_remove.feature` |
| Three form parameters are removed by name | covered: `assign_message_remove.feature` |
| An empty FormParams removes all form parameters | covered: `assign_message_remove.feature` |
| The second value of a form parameter is removed by index | covered: `assign_message_remove.feature` |
| An indexed form parameter with only one value is not removed | covered: `assign_message_remove.feature` |
| A body that is not a form is left alone | covered: `assign_message_remove.feature` |
| A form parameter whose entry says false is kept | covered: `assign_message_remove.feature` |
| One header is removed by name | covered: `assign_message_remove.feature` |
| An empty Headers removes all headers | covered: `assign_message_remove.feature` |
| The second value of a header is removed by index | covered: `assign_message_remove.feature` |
| An indexed header with only one value is not removed | covered: `assign_message_remove.feature` |
| A header whose entry says false is kept, and headers are removed from a response too | covered: `assign_message_remove.feature` |
| Payload true clears the request payload | covered: `assign_message_remove.feature` |
| Payload false keeps the payload | covered: `assign_message_remove.feature` |
| An empty Payload element clears the payload | covered (assumed): `assign_message_remove.feature` |
| One query parameter is removed by name | covered: `assign_message_remove.feature` |
| An empty QueryParams removes all query parameters | covered: `assign_message_remove.feature` |
| The second value of a query parameter is removed by index | covered: `assign_message_remove.feature` |
| An indexed query parameter with only one value is not removed | covered: `assign_message_remove.feature` |
| A query parameter whose entry says false is kept | covered: `assign_message_remove.feature` |
| A variable that does not exist is created with a literal value | covered: `assign_message_variables.feature` |
| Ref copies a variable and Value is used when it cannot be read | covered: `assign_message_variables.feature` |
| Ref without a fallback copies variables that exist | covered: `assign_message_variables.feature` |
| A query parameter left out of the request gets a default value | covered: `assign_message_variables.feature` |
| A query parameter given in the request keeps its value | covered: `assign_message_variables.feature` |
| A Ref that does not exist is an error when unresolved variables are not ignored | covered (assumed): `assign_message_variables.feature` |
| A Ref that does not exist is passed over when unresolved variables are ignored | covered (assumed): `assign_message_variables.feature` |
| Value is a literal string even when it is wrapped in braces | covered: `assign_message_variables.feature` |
| The path suffix is not sent to the target when target.copy.pathsuffix is false | covered: `assign_message_variables.feature` |
| Several AssignVariable elements run in the order they are written | covered: `assign_message_variables.feature` |
| A template joins two variables and takes precedence over Value | covered: `assign_message_variables.feature` |
| A template takes precedence over Ref | covered: `assign_message_variables.feature` |
| The template is taken from the variable named by ref | covered: `assign_message_variables.feature` |
| The text of the template is used when the variable named by ref is null | covered: `assign_message_variables.feature` |
| The variable named by ref overrides the text of the template | covered: `assign_message_variables.feature` |
| A template may call a message template function | covered: `assign_message_variables.feature` |
| A template with an unresolved variable is an error when they are not ignored | covered (assumed): `assign_message_variables.feature` |
| The content of a resource in the jsc folder is assigned to the variable | covered: `assign_message_variables.feature` |
| An OpenAPI Spec resource is assigned and set as the response payload | covered: `assign_message_variables.feature` |
| The resource URL is a message template | covered: `assign_message_variables.feature` |
| ResourceURL takes precedence over Template, Ref and Value | covered: `assign_message_variables.feature` |
| A missing resource assigns null when unresolved variables are ignored | covered: `assign_message_variables.feature` |
| A missing resource is an error when unresolved variables are not ignored | covered (assumed): `assign_message_variables.feature` |
| The documented XML payload keeps its lines and indentation | covered (assumed): `payload_content.feature` |
| A flow variable is embedded in an XML element | covered: `payload_content.feature` |
| The documented JSON payload with variablePrefix and variableSuffix | covered: `payload_content.feature` |
| The documented JSON payload with curly braces | covered: `payload_content.feature` |
| Sibling order, attributes, comments, CDATA and entities survive | covered (assumed): `payload_content.feature` |
| A RaiseFault XML payload is sent as written | covered (assumed): `payload_content.feature` |
| The payload is the same from the YAML form of the bundle | covered (gateway-only): `payload_content.feature` |
| The payload is the same after YAML and back to XML | covered (gateway-only): `payload_content.feature` |
| `<AssignVariable><PropertySetRef>` | supported: `properties/{name}.properties` from the proxy, then the environment (Java properties syntax) |
| `<Set><Authentication>` (Google access / ID tokens) | not-supported: refused at deployment by name (scenario above) |
| `<Set><Version>` / `<Copy><Version>` change the HTTP version spoken to the backend | not-supported: the version is kept as the `<message>.version` flow variable only |
| `request.header.NAME.N`, `.values`, `.values.count` read in templates | not-covered: read by `gw-core` built-in variables, outside this branch |

## RaiseFault (`reference/policies/raise-fault-policy`)

Generated from the scenarios: one row per scenario, titled by the behaviour it pins. "assumed" rows are tagged `@assumed` (the page does not state the value); "gateway-only" rows are about this gateway's tooling.

| Behaviour | Status |
|---|---|
| The first sample returns a 404 with no payload | covered: `raise_fault.feature` |
| No further policy runs and the target is not called | covered: `raise_fault.feature` |
| The second sample returns a payload, the status of the response and the fault name in a header | covered: `raise_fault.feature` |
| The fault is raised when the zipcode query parameter is missing | covered: `raise_fault.feature` |
| Without a fault response the fault is steps.raisefault.RaiseFault with status 500 | covered: `raise_fault.feature` |
| ShortFaultReason false keeps the long fault string | covered: `raise_fault.feature` |
| ShortFaultReason true shortens the fault string to the policy name | covered: `raise_fault.feature` |
| fault.name is RaiseFault, fault.type and fault.category are empty strings and the failed variable is true | covered: `raise_fault.feature` |
| A disabled RaiseFault raises nothing | covered: `raise_fault.feature` |
| By default an unresolved variable is ignored and the fault response is returned | covered: `raise_fault.feature` |
| True ignores an unresolved variable | covered: `raise_fault.feature` |
| False makes an unresolved variable fail the fault response | covered (assumed): `raise_fault.feature` |
| A variable assigned in the fault response is read later in the policy and by a fault rule | covered: `raise_fault.feature` |
| Add/Headers adds a header from a message template, and an empty Headers adds none | covered: `raise_fault.feature` |
| Copy/Headers copies a named header, or all of them when empty | covered: `raise_fault.feature` |
| Copy/Headers copies the second value of a header by index | covered: `raise_fault.feature` |
| Copy/StatusCode copies the status code of the response to the error message | covered: `raise_fault.feature` |
| Remove/Headers removes a named header and the second value of another | covered: `raise_fault.feature` |
| An empty Remove/Headers removes all the headers | covered: `raise_fault.feature` |
| Set/Headers sets a header from a message template, and an empty Headers sets none | covered: `raise_fault.feature` |
| Set/Payload sets a text payload with its content type, and Set/StatusCode the status | covered: `raise_fault.feature` |
| Set/Payload sets a JSON payload | covered: `raise_fault.feature` |
| Set/Payload inserts variables with variablePrefix and variableSuffix, or with curly braces | covered: `raise_fault.feature` |
| Set/ReasonPhrase sets the reason phrase of the fault response | covered (assumed): `raise_fault.feature` |
| Query parameters and a verb mean nothing on a fault response | covered: `raise_fault.feature` |
| A fault response with PropertySetRef is deployed | covered (gateway-only): `raise_fault.feature` |
| migrate-check reports the policy of the element reference as supported | covered (gateway-only): `raise_fault.feature` |

## JSONToXML (`reference/policies/json-xml-policy`)

Generated from the scenarios: one row per scenario, titled by the behaviour it pins. "assumed" rows are tagged `@assumed` (the page does not state the value); "gateway-only" rows are about this gateway's tooling.

| Behaviour | Status |
|---|---|
| The documented sample converts the request the backend receives | covered: `json_to_xml.feature` |
| Without a Source the policy converts the request in a request flow | covered: `json_to_xml.feature` |
| Without a Source the policy converts the response in a response flow and sets its Content-Type | covered: `json_to_xml.feature` |
| A message whose Content-Type is not application/json is skipped | covered: `json_to_xml.feature` |
| A Content-Type of application/json with a charset is converted | covered (assumed): `json_to_xml.feature` |
| A string variable is converted into the string OutputVariable | covered: `json_to_xml.feature` |
| An OutputVariable that does not exist yet becomes a new message | covered (assumed): `json_to_xml.feature` |
| By default the output starts with the XML declaration | covered: `json_to_xml.feature` |
| OmitXmlDeclaration false keeps the XML declaration | covered: `json_to_xml.feature` |
| OmitXmlDeclaration true leaves the XML declaration out | covered: `json_to_xml.feature` |
| The documented namespace example | covered: `json_to_xml.feature` |
| Other names for the namespace block, the default node and the separator | covered (assumed): `json_to_xml.feature` |
| The documented ObjectRootElementName example | covered (assumed): `json_to_xml.feature` |
| Another ObjectRootElementName names the root element | covered: `json_to_xml.feature` |
| Without ObjectRootElementName the root element is Root | covered (assumed): `json_to_xml.feature` |
| The documented AttributeBlockName example | covered: `json_to_xml.feature` |
| The documented AttributePrefix example | covered: `json_to_xml.feature` |
| Another AttributeBlockName and AttributePrefix | covered: `json_to_xml.feature` |
| The documented array example | covered: `json_to_xml.feature` |
| Other array element names | covered: `json_to_xml.feature` |
| Without the array options the elements are Array and Item | covered (assumed): `json_to_xml.feature` |
| By default the output is not indented (the documented example) | covered: `json_to_xml.feature` |
| Indent false does not indent | covered: `json_to_xml.feature` |
| Indent true puts each element on its own line (the documented example) | covered (assumed): `json_to_xml.feature` |
| The documented TextNodeName example | covered (assumed): `json_to_xml.feature` |
| Without TextNodeName the property stays an element (the documented example) | covered (assumed): `json_to_xml.feature` |
| The documented NullValue example gives an empty element | covered: `json_to_xml.feature` |
| Without NullValue the documented payload keeps its text | covered: `json_to_xml.feature` |
| A NullValue other than the text keeps the text | covered: `json_to_xml.feature` |
| By default the null value is NULL | covered: `json_to_xml.feature` |
| A JSON null gives an empty element | covered (assumed): `json_to_xml.feature` |
| The documented InvalidCharsReplacement example | covered: `json_to_xml.feature` |
| Another replacement string | covered: `json_to_xml.feature` |
| Without InvalidCharsReplacement the name is not changed | covered (assumed): `json_to_xml.feature` |
| An empty JSON payload raises ExecutionFailed | covered: `json_to_xml.feature` |
| A malformed JSON payload raises ExecutionFailed | covered: `json_to_xml.feature` |
| A message Source with a string OutputVariable raises InCompatibleTypes | covered: `json_to_xml.feature` |
| A string Source with a message OutputVariable raises InCompatibleTypes | covered: `json_to_xml.feature` |
| A Source that is neither a message nor a string raises InvalidSourceType | covered: `json_to_xml.feature` |
| A string Source without an OutputVariable raises OutputVariableIsNotAvailable | covered: `json_to_xml.feature` |
| A Source that is not defined raises SourceUnavailable with the documented fault string | covered: `json_to_xml.feature` |
| The response as Source in a request flow is out of scope and raises SourceUnavailable | covered: `json_to_xml.feature` |
| The documented fault rule sees jsontoxml.JSON-to-XML-1.failed and fault.name ExecutionFailed | covered: `json_to_xml.feature` |
| The documented fault rule sees fault.name SourceUnavailable | covered: `json_to_xml.feature` |
| The conversion is the same from the YAML form of the bundle | covered (gateway-only): `json_to_xml.feature` |
| migrate-check reports a fully configured JSONToXML as supported | covered (gateway-only): `json_to_xml.feature` |
| migrate-check names an option the gateway does not know | covered (gateway-only): `json_to_xml.feature` |

## XMLToJSON (`reference/policies/xml-json-policy`)

Generated from the scenarios: one row per scenario, titled by the behaviour it pins. "assumed" rows are tagged `@assumed` (the page does not state the value); "gateway-only" rows are about this gateway's tooling.

| Behaviour | Status |
|---|---|
| The documented sample converts the response and sets its Content-Type | covered: `xml_to_json.feature` |
| Without a Source the policy converts the request in a request flow | covered: `xml_to_json.feature` |
| Without a Source and an OutputVariable the policy converts the response in a response flow | covered: `xml_to_json.feature` |
| A message whose Content-Type is not application/xml is not converted | covered: `xml_to_json.feature` |
| A Content-Type of text/xml with a charset is converted | covered (assumed): `xml_to_json.feature` |
| A string variable is converted into the string OutputVariable | covered: `xml_to_json.feature` |
| An OutputVariable that does not exist yet becomes a new message | covered (assumed): `xml_to_json.feature` |
| A policy with neither Options nor Format is refused with EitherOptionOrFormat | covered: `xml_to_json.feature` |
| An unknown Format is refused with UnknownFormat | covered: `xml_to_json.feature` |
| Options and Format together are refused | covered: `xml_to_json.feature` |
| The refusal of Options with Format names both elements | covered (gateway-only): `xml_to_json.feature` |
| NamespaceBlockName without the other two namespace elements is refused | covered: `xml_to_json.feature` |
| RecognizeNumber true keeps a number a number (the documented example) | covered: `xml_to_json.feature` |
| RecognizeNumber false gives a string (the documented example) | covered: `xml_to_json.feature` |
| By default a number becomes a string | covered: `xml_to_json.feature` |
| A recognized number keeps its original format | covered: `xml_to_json.feature` |
| RecognizeBoolean true keeps a boolean (the documented example) | covered: `xml_to_json.feature` |
| RecognizeBoolean false gives a string (the documented example) | covered: `xml_to_json.feature` |
| By default a boolean becomes a string | covered: `xml_to_json.feature` |
| RecognizeNull true turns an empty value into null (the documented example) | covered: `xml_to_json.feature` |
| RecognizeNull false turns an empty value into an empty object (the documented example) | covered: `xml_to_json.feature` |
| By default an empty value becomes an empty object | covered: `xml_to_json.feature` |
| NullValue replaces a recognized null (the documented example) | covered: `xml_to_json.feature` |
| NullValue has no effect unless RecognizeNull is true | covered: `xml_to_json.feature` |
| By default namespaces are left out (the documented example) | covered: `xml_to_json.feature` |
| The three namespace options keep the namespaces (the documented example) | covered: `xml_to_json.feature` |
| Other names for the namespace block, the default node and the separator | covered: `xml_to_json.feature` |
| TextAlwaysAsProperty false: a single text child is the value (the documented example) | covered: `xml_to_json.feature` |
| TextAlwaysAsProperty true: a single text child is a property (the documented example) | covered: `xml_to_json.feature` |
| TextAlwaysAsProperty false: text beside a child element is a property (the documented example) | covered: `xml_to_json.feature` |
| TextAlwaysAsProperty true: every text is a property (the documented example) | covered: `xml_to_json.feature` |
| By default TextAlwaysAsProperty is false and TextNodeName is the blank string | covered: `xml_to_json.feature` |
| AttributeBlockName and AttributePrefix together (the documented example) | covered: `xml_to_json.feature` |
| Only AttributeBlockName (the documented example) | covered: `xml_to_json.feature` |
| Only AttributePrefix (the documented example) | covered: `xml_to_json.feature` |
| Neither attribute option (the documented example) | covered: `xml_to_json.feature` |
| A prefix and a suffix wrap the JSON (the documented example) | covered: `xml_to_json.feature` |
| A prefix alone can give invalid JSON (the documented example) | covered: `xml_to_json.feature` |
| A suffix alone is added after the JSON | covered: `xml_to_json.feature` |
| Neither a prefix nor a suffix (the documented example) | covered: `xml_to_json.feature` |
| By default no level is stripped (the documented SOAP example) | covered: `xml_to_json.feature` |
| StripLevels 4 removes the four parent levels (the documented SOAP example) | covered: `xml_to_json.feature` |
| StripLevels 0 strips nothing | covered: `xml_to_json.feature` |
| StripLevels 3 leaves the first element with several children (the documented forecast example) | covered: `xml_to_json.feature` |
| StripLevels 4 strips the first element with several children (the documented forecast example) | covered: `xml_to_json.feature` |
| A StripLevels beyond the first element with several children changes nothing more | covered: `xml_to_json.feature` |
| By default a repeated element becomes an array (the documented example) | covered: `xml_to_json.feature` |
| By default a single element becomes a single value (the documented example) | covered: `xml_to_json.feature` |
| A Path makes a single element an array (the documented example) | covered: `xml_to_json.feature` |
| unwrap="false" is the default and keeps the element | covered: `xml_to_json.feature` |
| unwrap="true" removes the elements from the output (the documented example) | covered: `xml_to_json.feature` |
| Format xml.com: RecognizeNull, TextNodeName #text, AttributePrefix @ | covered: `xml_to_json.feature` |
| Format xml.com names mixed text #text | covered: `xml_to_json.feature` |
| Format yahoo: RecognizeNumber, TextNodeName content | covered: `xml_to_json.feature` |
| Format yahoo names mixed text content | covered: `xml_to_json.feature` |
| Format google: TextNodeName $t, NamespaceSeparator $, TextAlwaysAsProperty | covered: `xml_to_json.feature` |
| Format badgerFish: text as $, attributes with @, namespaces in @xmlns | covered: `xml_to_json.feature` |
| An empty XML payload raises ExecutionFailed | covered: `xml_to_json.feature` |
| A malformed XML payload raises ExecutionFailed | covered: `xml_to_json.feature` |
| A message Source with a string OutputVariable raises InCompatibleTypes | covered: `xml_to_json.feature` |
| A string Source with a message OutputVariable raises InCompatibleTypes | covered: `xml_to_json.feature` |
| A Source that is neither a message nor a string raises InvalidSourceType | covered: `xml_to_json.feature` |
| A string Source without an OutputVariable raises OutputVariableIsNotAvailable | covered: `xml_to_json.feature` |
| A Source that is not defined raises SourceUnavailable with the documented fault string | covered: `xml_to_json.feature` |
| The response as Source in a request flow is out of scope and raises SourceUnavailable | covered: `xml_to_json.feature` |
| The faults answer with status 500 | covered (assumed): `xml_to_json.feature` |
| The documented fault rule sees xmltojson.XMLtoJSON-1.failed and fault.name ExecutionFailed | covered: `xml_to_json.feature` |
| The documented fault rule sees fault.name SourceUnavailable | covered: `xml_to_json.feature` |
| The conversion is the same from the YAML form of the bundle | covered (gateway-only): `xml_to_json.feature` |
| migrate-check reports a fully configured XMLToJSON as supported | covered (gateway-only): `xml_to_json.feature` |
| migrate-check names an option the gateway does not know | covered (gateway-only): `xml_to_json.feature` |

## AccessEntity (`reference/policies/access-entity-policy`)

Generated from the scenarios: one row per scenario, titled by the behaviour it pins. "assumed" rows are tagged `@assumed` (the page does not state the value); "gateway-only" rows are about this gateway's tooling.

| Behaviour | Status |
|---|---|
| The developer profile is found from the API key in a query parameter | covered: `access_entity.feature` |
| An API product is found by app name, narrowed by the developer id | covered: `access_entity.feature` |
| An API product is found from the consumer key alone | covered: `access_entity.feature` |
| A developer is found by email and the profile has the documented elements in order | covered: `access_entity.feature` |
| A developer is found by developer id | covered: `access_entity.feature` |
| A developer is found by the id of one of their apps | covered: `access_entity.feature` |
| A developer is found by a consumer key of one of their apps | covered: `access_entity.feature` |
| An app is found by app id and the profile has the documented elements in order | covered: `access_entity.feature` |
| An app name alone gives the first app of that name | covered: `access_entity.feature` |
| An app is found by app name and developer email | covered: `access_entity.feature` |
| An app is found by app name and developer id | covered: `access_entity.feature` |
| An app is found by one of its consumer keys | covered: `access_entity.feature` |
| An API product is found by name and the profile has the documented elements in order | covered: `access_entity.feature` |
| The environments, proxies and scopes of a product are listed one element each | covered (assumed): `access_entity.feature` |
| An API product is found by app id | covered: `access_entity.feature` |
| An API product is found by app name and developer email | covered: `access_entity.feature` |
| An API product is found by a consumer key | covered: `access_entity.feature` |
| Without a secondary identifier the first of the app's products is given | covered: `access_entity.feature` |
| An API product is found by app id and API resource | covered (assumed): `access_entity.feature` |
| An API product is found by app name and API resource | covered (assumed): `access_entity.feature` |
| An API product is found by consumer key and API resource | covered (assumed): `access_entity.feature` |
| A consumer key profile has the documented elements in order | covered: `access_entity.feature` |
| OutputFormat XML is the default and may be written out | covered: `access_entity.feature` |
| OutputFormat JSON stores the profile as JSON | covered (assumed): `access_entity.feature` |
| An entity that does not exist sets no variable and raises no fault | covered (assumed): `access_entity.feature` |
| A profile stays cached for 180 seconds after it was accessed | covered: `access_entity.feature` |
| A profile is read again once the 180 seconds have passed | covered (assumed): `access_entity.feature` |
| An entity type that is not in the supported list is InvalidEntityType | covered: `access_entity.feature` |
| A policy without an entity type is refused | covered: `access_entity.feature` |
| A policy without an entity identifier is refused | covered: `access_entity.feature` |
| An entity identifier without a ref is refused | covered: `access_entity.feature` |
| A secondary identifier without a type is refused | covered: `access_entity.feature` |
| More than one secondary identifier is refused | covered: `access_entity.feature` |
| An identifier type the page does not list for the entity type is refused by name | covered (gateway-only): `access_entity.feature` |
| A secondary identifier the page does not list for the identifier is refused by name | covered (gateway-only): `access_entity.feature` |
| The authorizationcode entity type is refused | covered (gateway-only): `access_entity.feature` |
| The `appgroupname` entity type (`appgroup` too, the page's prose name), found by `appgroupname`, `appid` or `consumerkey`; profile rooted at `<AppGroup name="...">` with the REST resource's fields | covered: `access_entity_appgroup.feature` (profile shape @assumed) |
| The consumerkey_scope entity type is refused | covered (gateway-only): `access_entity.feature` |
| The requesttoken entity type is refused | covered (gateway-only): `access_entity.feature` |
| The verifier entity type is refused | covered (gateway-only): `access_entity.feature` |
| The `appgroupname` secondary identifier with `appname` | covered: `access_entity_appgroup.feature` |
| The Identifiers element, for several entities at once, is refused | covered (gateway-only): `access_entity.feature` |
| migrate-check reports a policy the gateway supports in full | covered (gateway-only): `access_entity.feature` |
| Entity types `authorizationcode`, `consumerkey_scope`, `requesttoken`, `verifier` | not-supported: refused at deployment by name (the gateway has no such records) |
| `<OutputFormat>JSON</OutputFormat>` (hybrid only) | covered (assumed): the JSON shape is not on the page |
| `InvalidEntityType` deployment error | covered: `access_entity.feature` |

## KeyValueMapOperations (`reference/policies/key-value-map-operations-policy`)

Generated from the scenarios: one row per scenario, titled by the behaviour it pins. "assumed" rows are tagged `@assumed` (the page does not state the value); "gateway-only" rows are about this gateway's tooling.

| Behaviour | Status |
|---|---|
| A key is put with two literal values and the second is read back by index | covered: `key_value_map_operations.feature` |
| The map is named by a flow variable | covered: `key_value_map_operations.feature` |
| The URL shortener puts two values from variables at API proxy scope and gets the first back | covered: `key_value_map_operations.feature` |
| A value is assigned to a variable with the private. prefix | covered: `key_value_map_operations.feature` |
| The top movie is picked by index and its director is looked up with the result | covered: `key_value_map_operations.feature` |
| A key from organization.name gets the proxy and environment names as its values | covered: `key_value_map_operations.feature` |
| Without mapIdentifier and MapName the map named kvmap is used | covered: `key_value_map_operations.feature` |
| MapName may hold the map name as a literal | covered: `key_value_map_operations.feature` |
| MapName falls back to its literal when the flow variable is empty | covered: `key_value_map_operations.feature` |
| mapIdentifier together with MapName is refused | covered: `key_value_map_operations.feature` |
| A map named with MapName that does not exist is not created and the policy fails | covered (assumed): `key_value_map_operations.feature` |
| The default scope is the environment | covered: `key_value_map_operations.feature` |
| The organization scope | covered: `key_value_map_operations.feature` |
| An entry written at apiproxy scope is not found at environment scope | covered: `key_value_map_operations.feature` |
| An entry written at policy scope is read at policy scope and not at apiproxy scope | covered: `key_value_map_operations.feature` |
| A scope that is not one of the four documented values is refused | covered (gateway-only): `key_value_map_operations.feature` |
| Several parameters are joined with a double underscore | covered: `key_value_map_operations.feature` |
| A composite key is built from two variables | covered: `key_value_map_operations.feature` |
| A put whose key variable is null writes the documented empty-key entry | covered: `key_value_map_operations.feature` |
| Index 1 is the first value | covered: `key_value_map_operations.feature` |
| Without an index every value is assigned | covered (assumed): `key_value_map_operations.feature` |
| A missing key or an index past the last value leaves the variable unset | covered (assumed): `key_value_map_operations.feature` |
| Put with override false leaves an existing entry alone and writes a missing one | covered: `key_value_map_operations.feature` |
| Put overrides an existing entry by default | covered: `key_value_map_operations.feature` |
| Delete removes the entry | covered: `key_value_map_operations.feature` |
| Several operations in one policy run in the order written | covered: `key_value_map_operations.feature` |
| Initial entries overwrite differing values and are added alongside the other keys | covered: `key_value_map_operations.feature` |
| Initial entries are written for a deployment, not on every request | covered: `key_value_map_operations.feature` |
| InitialEntries with MapName is refused | covered: `key_value_map_operations.feature` |
| A variable reference inside InitialEntries is refused | covered: `key_value_map_operations.feature` |
| The documented caching example | covered: `key_value_map_operations.feature` |
| A change through the management API may be served stale until the cached value expires | deliberately different: the gateway clears the map's cache on every write, so the change is seen at once (`kvm_management_cache.feature`) |
| A put keeps the value cached for the put policy's own expiry time | deliberately different, for the same reason |
| Without ExpiryTimeInSecs a value is cached for 300 seconds; -1 and 0 also mean 300 | covered at policy level: `gw-policies/tests/mediation/key_value_map_operations.rs` (not observable end to end, see above) |
| An empty mapIdentifier is UnsupportedOperationException with status 500 | covered: `key_value_map_operations.feature` |
| A failed policy sets keyvaluemapoperations.{policy_name}.failed | covered (assumed): `key_value_map_operations.feature` |
| An index of zero is InvalidIndex | covered: `key_value_map_operations.feature` |
| A negative index is InvalidIndex | covered: `key_value_map_operations.feature` |
| An initial entry without a Key is KeyIsMissing | covered: `key_value_map_operations.feature` |
| An initial entry whose Key has no Parameter is KeyIsMissing | covered: `key_value_map_operations.feature` |
| An initial entry without a Value is ValueIsMissing | covered: `key_value_map_operations.feature` |
| A policy without Get, Put or Delete is refused | covered: `key_value_map_operations.feature` |
| A Get without assignTo is refused | covered: `key_value_map_operations.feature` |
| migrate-check reports the deprecated ExclusiveCache element as not acted on | covered (gateway-only): `key_value_map_operations.feature` |
| `<InitialEntries>` written when the proxy is deployed, before it takes traffic (values in the policy overwrite those in the map, as documented; if the write fails it is retried the first time the policy runs) | covered: `key_value_map_operations.feature` |
| `KeyValueMapStoreFailed` for a `<MapName>` map that does not exist | covered (assumed): the page names no fault for it |
| The cache is per runtime node; a `PUT` refreshes only the node that served it | not-covered: one shared cache per gateway instance |

## XMLThreatProtection (`reference/policies/xml-threat-protection-policy`)

Generated from the scenarios: one row per scenario, titled by the behaviour it pins. "assumed" rows are tagged `@assumed` (the page does not state the value); "gateway-only" rows are about this gateway's tooling.

| Behaviour | Status |
|---|---|
| The documented policy lets a document within every limit through | covered: `xml_threat_protection.feature` |
| The documented policy rejects a document over one of its limits | covered: `xml_threat_protection.feature` |
| migrate-check lists the documented policy as supported | covered (gateway-only): `xml_threat_protection.feature` |
| A document within <Element>10</Element> reaches the backend | covered: `xml_threat_protection.feature` |
| A document over <Element>10</Element> is rejected with ExecutionFailed | covered: `xml_threat_protection.feature` |
| The fault string for <Element>10</Element> names the limit and the line | covered (assumed): `xml_threat_protection.feature` |
| A document within <Attribute>10</Attribute> reaches the backend | covered: `xml_threat_protection.feature` |
| A document over <Attribute>10</Attribute> is rejected with ExecutionFailed | covered: `xml_threat_protection.feature` |
| The fault string for <Attribute>10</Attribute> names the limit and the line | covered (assumed): `xml_threat_protection.feature` |
| A document within <NamespacePrefix>10</NamespacePrefix> reaches the backend | covered: `xml_threat_protection.feature` |
| A document over <NamespacePrefix>10</NamespacePrefix> is rejected with ExecutionFailed | covered: `xml_threat_protection.feature` |
| The fault string for <NamespacePrefix>10</NamespacePrefix> names the limit and the line | covered (assumed): `xml_threat_protection.feature` |
| A document within <ProcessingInstructionTarget>10</ProcessingInstructionTarget> reaches the backend | covered: `xml_threat_protection.feature` |
| A document over <ProcessingInstructionTarget>10</ProcessingInstructionTarget> is rejected with ExecutionFailed | covered: `xml_threat_protection.feature` |
| The fault string for <ProcessingInstructionTarget>10</ProcessingInstructionTarget> names the limit and the line | covered (assumed): `xml_threat_protection.feature` |
| A document within <NodeDepth>5</NodeDepth> reaches the backend | covered: `xml_threat_protection.feature` |
| A document over <NodeDepth>5</NodeDepth> is rejected with ExecutionFailed | covered: `xml_threat_protection.feature` |
| The fault string for <NodeDepth>5</NodeDepth> names the limit and the line | covered (assumed): `xml_threat_protection.feature` |
| A document within <AttributeCountPerElement>2</AttributeCountPerElement> reaches the backend | covered: `xml_threat_protection.feature` |
| A document over <AttributeCountPerElement>2</AttributeCountPerElement> is rejected with ExecutionFailed | covered: `xml_threat_protection.feature` |
| The fault string for <AttributeCountPerElement>2</AttributeCountPerElement> names the limit and the line | covered (assumed): `xml_threat_protection.feature` |
| A document within <NamespaceCountPerElement>2</NamespaceCountPerElement> reaches the backend | covered: `xml_threat_protection.feature` |
| A document over <NamespaceCountPerElement>2</NamespaceCountPerElement> is rejected with ExecutionFailed | covered: `xml_threat_protection.feature` |
| The fault string for <NamespaceCountPerElement>2</NamespaceCountPerElement> names the limit and the line | covered (assumed): `xml_threat_protection.feature` |
| A document within <ChildCount>3</ChildCount> reaches the backend | covered: `xml_threat_protection.feature` |
| A document over <ChildCount>3</ChildCount> is rejected with ExecutionFailed | covered: `xml_threat_protection.feature` |
| The fault string for <ChildCount>3</ChildCount> names the limit and the line | covered (assumed): `xml_threat_protection.feature` |
| A document within <Text>15</Text> reaches the backend | covered: `xml_threat_protection.feature` |
| A document over <Text>15</Text> is rejected with ExecutionFailed | covered: `xml_threat_protection.feature` |
| The fault string for <Text>15</Text> names the limit and the line | covered (assumed): `xml_threat_protection.feature` |
| A document within <Attribute>10</Attribute> reaches the backend | covered: `xml_threat_protection.feature` |
| A document over <Attribute>10</Attribute> is rejected with ExecutionFailed | covered: `xml_threat_protection.feature` |
| The fault string for <Attribute>10</Attribute> names the limit and the line | covered (assumed): `xml_threat_protection.feature` |
| A document within <NamespaceURI>10</NamespaceURI> reaches the backend | covered: `xml_threat_protection.feature` |
| A document over <NamespaceURI>10</NamespaceURI> is rejected with ExecutionFailed | covered: `xml_threat_protection.feature` |
| The fault string for <NamespaceURI>10</NamespaceURI> names the limit and the line | covered (assumed): `xml_threat_protection.feature` |
| A document within <Comment>10</Comment> reaches the backend | covered: `xml_threat_protection.feature` |
| A document over <Comment>10</Comment> is rejected with ExecutionFailed | covered: `xml_threat_protection.feature` |
| The fault string for <Comment>10</Comment> names the limit and the line | covered (assumed): `xml_threat_protection.feature` |
| A document within <ProcessingInstructionData>10</ProcessingInstructionData> reaches the backend | covered: `xml_threat_protection.feature` |
| A document over <ProcessingInstructionData>10</ProcessingInstructionData> is rejected with ExecutionFailed | covered: `xml_threat_protection.feature` |
| The fault string for <ProcessingInstructionData>10</ProcessingInstructionData> names the limit and the line | covered (assumed): `xml_threat_protection.feature` |
| Attributes that define namespaces are not counted as attributes | covered: `xml_threat_protection.feature` |
| Namespaces are counted on the element that defines them, not on its children | covered: `xml_threat_protection.feature` |
| By default every kind of child is counted | covered: `xml_threat_protection.feature` |
| includeComment="false" leaves comments out of the count | covered: `xml_threat_protection.feature` |
| includeElement="false" leaves elements out of the count | covered: `xml_threat_protection.feature` |
| includeProcessingInstruction="false" leaves processing instructions out of the count | covered: `xml_threat_protection.feature` |
| includeProcessingInstructions="false", as the attribute table spells it, does the same | covered: `xml_threat_protection.feature` |
| includeText="false" leaves text out of the count | covered: `xml_threat_protection.feature` |
| The line breaks and indentation between child elements are not counted as text | covered (assumed): `xml_threat_protection.feature` |
| A policy with no limits lets any well-formed document through | covered: `xml_threat_protection.feature` |
| Every limit written as -1 lets the same document through | covered: `xml_threat_protection.feature` |
| A limit of 0 is enforced as written | covered (assumed): `xml_threat_protection.feature` |
| A payload with another Content-Type is not screened | covered: `xml_threat_protection.feature` |
| A payload sent as text/xml is not screened either | covered: `xml_threat_protection.feature` |
| A charset parameter after application/xml does not stop the screening | covered (assumed): `xml_threat_protection.feature` |
| A request without a payload passes | covered (assumed): `xml_threat_protection.feature` |
| Without <Source> the request is screened | covered: `xml_threat_protection.feature` |
| <Source>response</Source> screens the response | covered: `xml_threat_protection.feature` |
| <Source>message</Source> screens the request in the request flow | covered: `xml_threat_protection.feature` |
| <Source>message</Source> screens the response in the response flow | covered: `xml_threat_protection.feature` |
| A payload that is not a valid XML document is rejected with InvalidXMLPayload | covered: `xml_threat_protection.feature` |
| The InvalidXMLPayload fault string carries the parser's reason | covered (assumed): `xml_threat_protection.feature` |
| A payload with a document type declaration is rejected with ExecutionFailed | covered (assumed): `xml_threat_protection.feature` |
| <Source>response</Source> in the request flow is out of scope: SourceUnavailable | covered: `xml_threat_protection.feature` |
| A <Source> that is not request, response or message is SourceUnavailable | covered: `xml_threat_protection.feature` |
| A <Source> that names a variable which is not a message is NonMessageVariable | covered: `xml_threat_protection.feature` |
| The fault strings of SourceUnavailable and NonMessageVariable name the source | covered (assumed): `xml_threat_protection.feature` |
| The error response has the documented shape | covered: `xml_threat_protection.feature` |
| The documented fault rule runs on fault.name and xmlattack.XPT-SecureRequest.failed | covered: `xml_threat_protection.feature` |
| The variable is set for the other runtime errors too | covered: `xml_threat_protection.feature` |
| continueOnError="true" lets the flow continue after the policy fails | covered: `xml_threat_protection.feature` |
| enabled="false" turns the policy off | covered: `xml_threat_protection.feature` |
| A limit that is not a whole number is refused at deployment | covered (gateway-only): `xml_threat_protection.feature` |
| A <ChildCount> attribute that is not true or false is refused at deployment | covered: `xml_threat_protection.feature` |
| An element the policy does not read is named by migrate-check | covered: `xml_threat_protection.feature` |
| The policy works the same from the YAML form of the bundle | covered: `xml_threat_protection.feature` |

## RegularExpressionProtection (`reference/policies/regular-expression-protection`)

All scenarios are in `regular_expression_protection.feature`. "(assumed)" marks a row whose scenario is
tagged `@assumed` because the page does not state the expected value.

| Behaviour | Status |
|---|---|
| A value that matches any `<Pattern>` raises a fault and the call does not reach the backend | covered: `regular_expression_protection.feature` |
| `<URIPath>`: the request URI path is screened | covered: `regular_expression_protection.feature` |
| `<QueryParam name>`: the named query parameter is screened (percent-decoded) | covered: `regular_expression_protection.feature` |
| `<Header name>`: the named request header is screened | covered: `regular_expression_protection.feature` |
| `<Header name>`: the named response header is screened on the response | covered: `regular_expression_protection.feature` |
| `<FormParam name>`: the documented `REP-Formparam` sample | covered: `regular_expression_protection.feature` |
| `<FormParam>` has an effect only with `Content-Type: application/x-www-form-urlencoded` | covered: `regular_expression_protection.feature` |
| `<Variable name>`: the named variable is screened | covered: `regular_expression_protection.feature` |
| A policy with only `<Variable>` deploys (the `NothingToEnforce` message does not list `Variable`) | covered (assumed): `regular_expression_protection.feature` |
| Several `<Pattern>` elements: one match is enough | covered: `regular_expression_protection.feature` |
| An absent query parameter, header or form parameter is not screened | covered (assumed): `regular_expression_protection.feature` |
| Patterns follow `java.util.regex`; matching is case sensitive | covered: `regular_expression_protection.feature` (the gateway uses the Rust `regex` engine; Java-only constructs such as look-around and back-references are refused as `InvalidRegularExpression`, no scenario) |
| The documented `(?i)` pattern matches `DELETE`, `delete`, `Delete` | covered: `regular_expression_protection.feature` |
| The five documented exclusion patterns (SQL injection, server-side include, XPath abbreviated, XPath expanded, JavaScript injection), XML-encoded | covered: `regular_expression_protection.feature` |
| A pattern in CDATA and the same pattern XML-encoded behave alike | covered: `regular_expression_protection.feature` |
| The documented JavaScript include sample (`JSONPayload`, `$`, CDATA pattern) | covered (assumed: spaces around the pattern inside the CDATA are dropped): `regular_expression_protection.feature` |
| `<JSONPayload escapeSlashCharacter>`, default `true` | covered (assumed: both values match the same input): `regular_expression_protection.feature` |
| `<JSONPayload>/<JSONPath>/<Expression>` and `<Pattern>`: every selected value is screened | covered: `regular_expression_protection.feature` |
| A JSONPath filter expression screens only the items it selects (the same JSONPath engine as ExtractVariables) | covered (assumed): `regular_expression_protection.feature` |
| `<JSONPayload>` applies only when the Content-Type is a JSON type | covered: `regular_expression_protection.feature` |
| `<XMLPayload>/<Namespaces>/<Namespace prefix>` and `<XPath>/<Expression>` with a prefix | covered: `regular_expression_protection.feature` |
| `<XMLPayload>` applies only when the Content-Type is an XML type (`application/xml`, `text/xml`) | covered: `regular_expression_protection.feature` |
| With `<XMLPayload>` and `<JSONPayload>` only the one for the Content-Type applies | covered: `regular_expression_protection.feature` |
| `<Type>nodeset</Type>` with `//*/@*` screens every attribute value | covered: `regular_expression_protection.feature` |
| `<Type>string</Type>` with `//*/@*` screens a single value | covered: `regular_expression_protection.feature`; which value (the first in document order) is assumed |
| `<Type>` defaults to `string` | covered (assumed for which of several values): `regular_expression_protection.feature` |
| `<Type>boolean</Type>` | covered (assumed: the text `true` / `false`): `regular_expression_protection.feature` |
| `<Type>` `int`, `long`, `float`, `double` | covered (assumed: the text screened): `regular_expression_protection.feature` |
| `<Expression>` with a flow variable (`$request.header.age`), the page's example | covered: `xpath_variables.feature`; ExtractVariables `<XPath>` too (covered, @assumed); a `$` with no name is refused (`@gateway-only`) |
| XPath 1.0 axes `parent`, `ancestor`, `following`, `preceding`, `namespace` | not-supported: refused at deployment by `gw_kit::XPath`; not-covered |
| `<Source>` defaults to `message`: the request on the request flow | covered: `regular_expression_protection.feature` |
| `<Source>` defaults to `message`: the response on the response flow | covered: `regular_expression_protection.feature` |
| `<Source>request</Source>` on the response flow screens the request | covered: `regular_expression_protection.feature` |
| `<Source>` not available: `SourceMessageNotAvailable` and its message | covered: `regular_expression_protection.feature` |
| `<Source>` not a message: `NonMessageVariable` and its message | covered: `regular_expression_protection.feature` |
| `<IgnoreUnresolvedVariables>` default `false`: `VariableResolutionFailed` and its message | covered: `regular_expression_protection.feature` |
| `<IgnoreUnresolvedVariables>true`: the variable counts as an empty string | covered: `regular_expression_protection.feature` |
| `ThreatDetected` fault name | covered: `regular_expression_protection.feature` |
| `ThreatDetected` message `Regular Expression Threat Detected in {0}: regex: {1} input: {2}` | covered (assumed: `{0}` is the element name): `regular_expression_protection.feature` |
| `ExecutionFailed` and its message | covered (assumed cause: an unparsable JSON / XML payload): `regular_expression_protection.feature` |
| `InstantiationFailed` | not-supported: never raised, a policy that cannot be built is refused at deployment |
| Error code prefix (`steps.regexprotection`) and HTTP status (400 for `ThreatDetected`, 500 otherwise) | covered (assumed: the page states neither): `regular_expression_protection.feature` |
| Example error response | not on the page; the default fault body is pinned in the assumed 400 scenario |
| `fault.name Matches "ThreatDetected"` in a fault rule | covered: `regular_expression_protection.feature` |
| `regularexpressionprotection.{policy}.failed = true` | covered: `regular_expression_protection.feature` |
| `continueOnError="true"` | covered: `regular_expression_protection.feature` |
| `enabled="false"` | covered: `regular_expression_protection.feature` |
| `async`, `<DisplayName>` accepted | covered: `regular_expression_protection.feature` (element reference policy) |
| The element reference policy deploys as written | covered: `regular_expression_protection.feature` |
| Deployment error `CannotBeConvertedToNodeset` | covered: `regular_expression_protection.feature` |
| Deployment error `DuplicatePrefix` | covered: `regular_expression_protection.feature` |
| Deployment error `EmptyJSONPathExpression` | covered: `regular_expression_protection.feature` |
| Deployment error `EmptyXPathExpression` | covered: `regular_expression_protection.feature` |
| Deployment error `InvalidRegularExpression` | covered: `regular_expression_protection.feature` |
| Deployment error `JSONPathCompilationFailed` | covered: `regular_expression_protection.feature` |
| Deployment error `NONEmptyPrefixMappedToEmptyURI` | covered: `regular_expression_protection.feature` |
| Deployment error `NoPatternsToEnforce` (element, XPath, JSONPath) | covered: `regular_expression_protection.feature` |
| Deployment error `NothingToEnforce` | covered: `regular_expression_protection.feature` |
| Deployment error `XPathCompilationFailed` (syntax, undeclared prefix) | covered: `regular_expression_protection.feature` |
| The GitHub `regex-protection` sample (SQL injection in a query parameter, generic 400) | not-covered: the page only links it; the query parameter and SQL pattern scenarios cover its mechanism |
| `<URIPath>` / `<QueryParam>` / `<FormParam>` with `<Source>response` | not-covered: the page calls them request values and does not say what a response source does |
| A `<Type>` outside the documented values is refused | covered (`@gateway-only`): `regular_expression_protection.feature` |
| A `<QueryParam>` without its required `name` is refused | covered (`@gateway-only`): `regular_expression_protection.feature` |
| `migrate-check` reports a policy with `XMLPayload` as supported; YAML conversion | covered (`@gateway-only`): `regular_expression_protection.feature` |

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
| `target_host` (host of the URL sent to), `target_response_code` (`null` when the target was never reached, error statuses included otherwise) | covered |
| `client_received_start_timestamp` (from `client.received.start.timestamp`, milliseconds since the epoch) | covered (present only) |
| `total_response_time` from the client's first byte | partial: measured from when the request's headers are read (the HTTP server does not report the first byte) to the end of PostClientFlow |
| `target_ip` (from `target.ip`, the address the backend answered from; `target_ip.feature` covers the variable) | written, not-covered |
| `target_basepath`, `target_error`, `policy_error`, `ax_cache_*`, `ax_ua_*`, `ax_resolved_client_ip`, `proxy_client_ip`, `x_apigee_mintng_*`, `access_token`, `environment group`, date dimensions | not-supported |

## Prometheus metrics (gateway-only)

No Apigee counterpart; `metrics.feature` and `metrics_store_errors.feature`
(`@gateway-only`) pin `/metrics` on the management listener without the admin
token: `gateway_requests_total` (proxy, status), `gateway_request_duration_seconds`,
`gateway_policy_executions_total` and `gateway_policy_duration_seconds` (policy, result),
`gateway_target_duration_seconds` (target endpoint), `gateway_faults_total` (fault
name), `gateway_requests_in_flight`, `gateway_snapshot_reloads_total`,
`gateway_store_errors_total` (store).

## Management API: keystores and aliases (`reference/apis/apigee/rest/v1/organizations.environments.keystores`, `....keystores.aliases`, `Alias`)

Scenarios are in `management_keystores.feature`, `management_keystore_aliases.feature` and
`management_keystores_tls.feature`. A keystore is one `EntityKind::Keystore` record holding its
aliases (`gw_domain::entities::Keystore`), the record the runtime reads.

| Behaviour | Status |
|---|---|
| `keystores.create`: body `Keystore`, returns it; `name` query parameter overrides the body | covered |
| `Keystore.name` pattern `[\w[:space:].-]{1,255}` | covered (status 400 `@assumed`) |
| `keystores.list` returns a `ListValue` of names; `get` returns `name` and `aliases[]`; `delete` returns the keystore | covered |
| Errors for an unknown keystore or environment, a taken name | covered, `@assumed` (404, 409; the pages list no errors) |
| `aliases.create` `format=keycertfile`: `keyFile`, `certFile` (with its chain) in `multipart/form-data`; `keyFile` left out for a truststore | covered |
| `password` for an encrypted key (PKCS #8 `ENCRYPTED PRIVATE KEY`; also the deprecated `_password` query parameter) | covered: `management_alias_encrypted_key.feature`; a wrong or missing password `@assumed` (400); OpenSSL's traditional encrypted PEM is refused by name |
| `format=pkcs12`: the file in `file`, `password`; a key makes `KEY_CERT`, certificates alone `CERT` | covered: `management_alias_pkcs12.feature`; a file the password does not open `@assumed` (400) |
| `format=selfsignedcert`: a key and certificate made from `CertificateGenerationSpec`; the alias in the body or the query | covered: `management_alias_self_signed.feature`; the spec's fields (`keySize`, `sigAlg`, `subject`, `subjectAlternativeDNSNames`, `certValidityInDays`) and defaults (SHA256withRSA, 2048, 365 days) are `@assumed`: the reference page does not show the spec |
| `format` required; `alias` required for keycertfile | covered (status `@assumed`) |
| `ignoreExpiryValidation`: an expired certificate is refused unless true | covered |
| `ignoreNewlineValidation`: a chain without a newline between certificates is refused unless true | covered |
| `Alias`: `alias`, `type` (`KEY_CERT`, `CERT`), `certsInfo.certInfo[]` with `version`, `isValid` (`Yes`/`No`), `subjectAlternativeNames` | covered |
| `CertInfo` `subject`, `issuer`, `expiryDate`, `validFrom`, `sigAlgName`, `publicKey`, `basicConstraints`, `serialNumber` | not-covered (written: Java signature names, the key algorithm name, `CA:true/false`, the serial in decimal; formats `@assumed` in `STATUS.md`) |
| `aliases.get`, `aliases.list` (`ListValue` of names), `aliases.delete` (returns the `Alias`) | covered |
| `aliases.getCertificate`: the certificate in PEM form | covered (the body being the PEM text is `@assumed`) |
| `aliases.csr`: a PKCS #10 request for the alias's key | covered; refused for an alias without a key (`@assumed`, 400) |
| `aliases.update`: a new certificate, `ignoreExpiryValidation` required | covered (the certificate as the request body is `@assumed`; a `file` form field is also taken) |
| Uploaded keystores serve a target's `SSLInfo` (`TrustStore`, `KeyStore`, `KeyAlias`) | covered: `management_keystores_tls.feature` |

## Management API: references (`reference/apis/apigee/rest/v1/organizations.environments.references`)

Scenarios are in `management_references.feature` and `management_references_tls.feature`. Stored as
the `EntityKind::Reference` record (`gw_domain::entities::Reference`) the runtime reads for `ref://`.

| Behaviour | Status |
|---|---|
| `create` returns the `Reference` (`name`, `description`, `resourceType`, `refers`) | covered |
| `get`; `list` as a JSON array of names; `delete` returns the reference | covered |
| `update` has PUT semantics: the body replaces the whole reference | covered |
| `refers` must be a keystore of the environment; `resourceType` `KeyStore` or `TrustStore`; `name` `[\w\s-.]+`; `refers` required | covered (status 400 `@assumed`) |
| `refers` of "the given resourceType" | not-supported: keystores and truststores are one kind of record here, so the type is not compared |
| Unknown reference 404, taken name 409 | covered, `@assumed` |
| A changed reference is used by the next call without a redeployment | covered: `management_references_tls.feature` |

## Management API: paging and expand (`reference/apis/apigee/rest/v1/...`/list)

| Behaviour | Status |
|---|---|
| `apiproducts`: `startKey` (included), `count` (limit 1000) | covered: `management_paging.feature` |
| `apiproducts`: `expand=true` gives whole products; without it the names | covered: `management_expand_products.feature` (the unexpanded shape `{"name"}` is `@assumed`) |
| `apiproducts`: `attributename`, `attributevalue`, `space` | not-covered: not read |
| `developers`: `startKey` (an email, included) with `count` (limit 1000); `startKey` needs `count`; `expand` not with either | covered: `management_paging_developers.feature` (statuses `@assumed`) |
| `developers`: `expand`; unexpanded as `{"email"}` | covered (the unexpanded shape `@assumed`) |
| `developers`: `ids`, `app` (not with `startKey` / `count`) | covered |
| `developers`: `includeCompany` | accepted: there are no company developers here, so it changes nothing |
| `developers/{d}/apps`: `startKey` (an app name) with `count`, at most 100 per call unless `count` (limit 1000); `expand`; `shallowExpand` | covered: `management_paging_developers.feature` (unexpanded `{"appId"}` and shallow = without credentials `@assumed`) |
| `keyvaluemaps/{map}/entries`: `pageSize` (default 100), `pageToken`, `nextPageToken` left out on the last page | covered: `management_page_tokens.feature` |
| `envgroups`: `pageSize` (default 25), `pageToken`, `nextPageToken` | covered: `management_page_tokens.feature` |
| `envgroups/{g}/attachments`: `pageSize` (default 25), `pageToken`, `nextPageToken` | covered: `management_attachment_paging.feature` |
| A page token this API did not give out | covered, `@assumed` (400) |

## Management API: developer apps, keys and attributes (`reference/apis/apigee/rest/v1/organizations.developers.apps`, `...apps.keys`, `...keys.apiproducts`, `...attributes`)

Scenarios are in `management_developer_apps.feature`, `management_app_keys.feature` and
`management_attributes.feature`.

| Behaviour | Status |
|---|---|
| `apps.create`: a key for the `apiProducts`, `keyExpiresIn` (ms), `callbackUrl`, `attributes`; the app and key `approved` | covered |
| `int64` fields (`createdAt`, `lastModifiedAt`, `issuedAt`, `expiresAt`) as strings, for apps, keys and developers | covered |
| `apps.update`: attributes replaced; a new API product gets a new key; the name and scopes cannot change | covered (refusing a change is `@assumed`, 400) |
| `generateKeyPairOrUpdateDeveloperAppStatus`: `action=approve/revoke` answers 204; a revoked app's keys stop working | covered |
| Without `action`: a new key pair, attributes and callback URL replaced | covered |
| `apps.get`, `apps.delete` | covered |
| `apps.list` | see the paging table |
| `keys.create`: starts `approved` whatever `status` says, no API products; letters, numbers, `_`, `-` only | covered (status of a refusal `@assumed`) |
| `keys.updateDeveloperAppKey`: adds API products, replaces attributes, sets scopes; `action` approves or revokes and returns the key | covered |
| `keys.replaceDeveloperAppKey`: replaces the scopes | covered |
| Scopes "must already be defined for the API product" | not-supported: not checked |
| `keys.get`, `keys.delete` | covered |
| `keys.apiproducts.updateDeveloperAppKeyApiProduct` (`approve` / `revoke`, empty object); `keys.apiproducts.delete` (returns the key) | covered |
| Attributes of developers, apps and API products: list, replace all (POST), get, update, delete one | covered |
| Developers hold at most 18 custom attributes | covered (status `@assumed`, 400) |
| "Attributes are cached for 180 seconds" | not-covered: attribute writes are seen at once |

## Management API: environments and deployment lists (`reference/apis/apigee/rest/v1/organizations.environments`, `...deployments/list`)

Scenarios are in `management_environments.feature` and `management_deployment_lists.feature`.

| Behaviour | Status |
|---|---|
| `create` answers a finished `Operation`; `name` query parameter; name pattern `^[.\p{Alnum}-_]{1,255}$` | covered (status of a bad name `@assumed`) |
| Every `Environment` field kept (`properties`, `deploymentType`, `nodeConfig`, ...); `createdAt`, `state` output only | covered |
| `update` (PUT) and `updateEnvironment` (POST): the whole environment; properties left out are removed | covered |
| `deploymentType`, `apiProxyType` cannot be changed | covered (refusal `@assumed`, 400) |
| A property set by update is in service at once (`features.SSLInfo.Enforce`) | covered |
| `modifyEnvironment` (PATCH, `updateMask=nodeConfig`) answers an `Operation` | covered; another mask field is refused (`@assumed`) |
| `delete` answers an `Operation` | covered |
| `getDebugmask`, `getTraceConfig`, `getAddonsConfig`, IAM and security-actions methods | not-supported (no route) |
| `deployments.list` (organization) and `environments.deployments.list` with `sharedFlows` | covered |
| `apis.deployments.list`, `sharedflows.deployments.list`, `environments.apis.deployments.list`, `apis.revisions.deployments.list` (and the shared flow forms) | covered (the shared flow forms of the last two by the same code, no scenario) |
| `deployments:generateDeployChangeReport`: a `DeploymentChangeReport` with `routingConflicts` (a base path another deployment in a group of the environment claims), `routingChanges` (traffic a longer base path or a new revision takes) and `validationErrors`; nothing is recorded | covered: `management_deploy_change_report.feature`; a violation's `type` and `subject` are `@assumed` |
| `deployments:generateUndeployChangeReport`: the base paths that would lose their deployment | covered: `management_deploy_change_report.feature` |
| `shouldSequenceRollout` | always false: the gateway swaps snapshots at once, it has no sequenced rollout |

## Management API: debug sessions (`reference/apis/apigee/rest/v1/organizations.environments.apis.revisions.debugsessions`, `....data`)

Scenarios are in `management_debug_sessions.feature`. A session records through the gateway's
`TraceObserver`, in the process that serves the management call.

| Behaviour | Status |
|---|---|
| `create`: `DebugSession` with defaults `validity` 10, `count` 10, `tracesize` 5120; `timeout` query parameter, the body's wins | covered |
| Ranges: `validity` and `count` 1..15, `tracesize` 0..5120 | covered (status `@assumed`, 400) |
| A session without a name gets one | covered, `@assumed` |
| `filter`: a flow condition; only the requests it holds for are recorded, evaluated against the request as the client sent it; `deleteData` keeps it | covered; a filter that is not a condition `@assumed` (400) |
| `tracesize` | accepted and shown; payloads are not captured, so it limits nothing |
| `validity` | accepted and shown; it has no effect here |
| `get`; `list` (`sessions[]` of `id`, `timestampMs`; `pageSize` default 25, `pageToken`) | covered (`createTime` and `timestampMs` are the creation time, `@assumed`) |
| `data.list` (transaction ids, `limit`); at most `count` requests are traced | covered |
| `data.get`: `completed`, `point[]` with a `RequestMessage`, points per flow and step, a `ResponseMessage` | covered (the point ids `StateChange`, `FlowInfo`, `Execution`, `Condition`, `Error` and their properties are `@assumed`; no headers, variables or timestamps) |
| `deleteData` empties the session, which goes on recording | covered |
| The session's `timeout` ends it | not-covered by a scenario (the management API keeps real time) |
| Requests of other environments or revisions of the same proxy | not-supported: a session records the proxy by name |
| A revision not deployed in the environment | covered, `@assumed` (404) |

## Management API: caches and resource files (`reference/apis/apigee/rest/v1/organizations.environments.caches`, `...resourcefiles`)

Scenarios are in `management_caches.feature` and `management_resource_files.feature`.

| Behaviour | Status |
|---|---|
| `caches.list`: the `<CacheResource>` names of the proxies and shared flows deployed in the environment | covered (what a cache is here is `@assumed`) |
| `caches.delete`: `{}`, and the cache's entries are gone | covered; an unknown cache is 404 (`@assumed`) |
| `resourcefiles.create`: `type`, `name`; the file as the body or a `multipart/form-data` field | covered; an undocumented type is 400 (`@assumed`) |
| `resourcefiles.get` (the contents), `list` (`resourceFile[]`, `type` filter), `listEnvironmentResources`, `update`, `delete` | covered |
| The `name` pattern `[a-zA-Z0-9:/\!@#$%^&{}[]()+-=,.~'\` ]{1,255}` | not-covered: only the length is checked |
| Environment resource files used by policies (`jsc://` not in the bundle), the bundle's own file first, a change in service at once | covered: `environment_resource_files.feature` |

## Management API: AppGroups (`reference/apis/apigee/rest/v1/organizations.appgroups`, `...apps`, `...apps.keys`, `...keys.apiproducts`)

Scenarios are in `management_app_groups.feature` and `management_app_group_apps.feature`. One
`EntityKind::AppGroup` record per group holds its apps and keys.

| Behaviour | Status |
|---|---|
| `appgroups.create`: `appGroupId`, `organization`, `status` `active`, `createdAt` as a string | covered; the name characters `A-Z0-9._-$ %` (status of others `@assumed`) |
| `appgroups.list`: `appGroups`, `totalSize`, `pageSize` / `pageToken`, `filter` on `status`, `channelId`, `channelUri` | covered (`status` filter) |
| `appgroups.update`: replaces the group; `action=active|inactive` | covered |
| `appgroups.get`, `appgroups.delete` | covered |
| `getBalance`, `getMonetizationConfig`, `updateMonetizationConfig` | not-supported (no route) |
| `apps.create` (a key for the API products), `get`, `list` (`appGroupApps`), `delete` | covered |
| `apps.update`: attributes replaced, a key for a new API product, the name cannot change; `action=approve|revoke` | covered (refusing a rename `@assumed`) |
| `keys.create` (approved, no API products), `get`, `delete` | covered |
| `keys.updateAppGroupAppKey`: `action`, `apiProducts` appended, `appGroupAppKey.scopes` / `.attributes` replaced | covered |
| `keys.apiproducts.updateAppGroupAppKeyApiProduct` (`{}`), `keys.apiproducts.delete` (the key) | covered |
| AppGroup app keys accepted by VerifyAPIKey (each app mirrored as an `App` record with `appGroup` set, so its keys are in the key index) | covered: `app_group_keys.feature` |
| A revoked AppGroup app, a deleted one, an inactive AppGroup: the key is refused | covered, @assumed: `app_group_keys.feature` |
| AppGroup app keys as OAuthV2 client ids | same lookup as VerifyAPIKey (`Consumer`); no scenario of its own |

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
| `<SecretKey encoding>` (`hex`, `base16`, `base64`, `base64url`, default UTF-8) and `<Id>` (`kid`) | covered: `jwt_encrypted.feature` (`hex`, `base16`, `base64`, `Id`) |
| `<PasswordKey>` `<SaltLength>` (default 8) and `<PBKDF2Iterations>` (default 10000) | covered: `jwt_encrypted.feature`; values below 8 and 1000 refused at deployment (`@assumed`, not pinned) |
| `<DirectKey>` `<Value encoding>` (default base64), exactly the content algorithm's key length | covered: `jwt_encrypted.feature` (`hex`, default base64; wrong length: `EncryptionFailed`, `@assumed`) |
| `<Compress>`: `zip` `DEF`; only on an encrypted JWT | covered: `jwt_encrypted.feature` (signed + Compress refused, `@assumed`) |
| VerifyJWT variables of a decrypted JWT (`claim.*`, `decoded.claim.*`, `header.*`, `decoded.header.*`, `valid`, `is_expired`) | covered: `jwt_encrypted.feature` |
| Claims of a decrypted JWT checked as for a signed one (`TokenExpired`, `JwtSubjectMismatch`) | covered: `jwt_encrypted.feature` |
| DecodeJWT on an encrypted JWT: the unencrypted header only | covered: `jwt_encrypted.feature` |
| Faults `InvalidSaltLength`, `InvalidIterationCount`, `WrongKeyType`, `InvalidCurve`, `InvalidPrivateKey`, `InvalidPublicKey` | covered: `jwt_encrypted.feature` |
| `InvalidSecretKey` for an AES key of the wrong length; `InvalidToken` for a JWE that does not decrypt; `FailedToDecode` for a signed JWT given to an encrypted VerifyJWT | covered: `jwt_encrypted.feature` (`@assumed`) |
| `InvalidPasswordKey`, `InvalidJsonFormat`, `EncryptionFailed` (other causes) | not-covered |
| Tokens encrypted by another implementation (python-jwcrypto) | covered: `jwt_encrypted.feature` |
| migrate-check lists an encrypted GenerateJWT / VerifyJWT pair as supported | covered: `jwt_encrypted.feature` (`@gateway-only`) |
| GenerateJWT `<CriticalHeaders>` (list or `ref`) writes the `crit` header | covered: `gw-policies/tests/security/jwt_critical.rs` |
| VerifyJWT: a `crit` name not in `<KnownHeaders>` (list or `ref`) fails with `UnhandledCriticalHeader`; `<IgnoreCriticalHeaders>true` skips the check | covered: `jwt_critical.rs` (signed tokens; the same check runs on a decrypted JWT's header) |
| VerifyJWT `<TimeAllowance>` (literal, `ref`, `ref` with fallback) for `exp`, `nbf` and `iat` | covered: `gw-policies/tests/security/jwt_verify_times.rs` |
| VerifyJWT `iat` in the future fails unless `<IgnoreIssuedAt>true`; fault `TokenNotYetValid` | covered: `jwt_verify_times.rs` (fault name `@assumed`: the page names none) |
| VerifyJWT `<MaxLifespan>` (literal, `ref`, `useIssueTime`): `exp - nbf` (or `iat`) over the limit, or a missing claim, fails with `InvalidToken` | covered: `jwt_verify_times.rs` (fault name `@assumed`: the page says only "throws a fault") |
| Nested signed-then-encrypted JWTs | not-supported (GenerateJWT has no element for an inner JWS payload) |

## Variable writes and message sources

One rule for every policy that writes a variable a bundle names (AssignMessage's
`<AssignVariable>`, JavaScript, BasicAuthentication, KVM `assignTo`), and one for every
`<Source>` (`gw_kit::set_variable`, `gw_kit::MessageRef`).

| Behaviour | Status |
|---|---|
| BasicAuthentication `<AssignTo>` naming `request.formparam.*` sets the form parameter (variables reference: Read/Write) | covered: `message_variables.feature` |
| A `<Source>` with spaces around the name names that message | covered: `message_variables.feature` (`@assumed`) |
| `response.*` written before the response exists is a plain variable (scope "Target response") | covered: `gw-kit/tests/request.rs` |

## OASValidation (`reference/policies/oas-validation-policy`)

Scenarios are in `oas_validation*.feature`; unit tests in `gw-policies/tests/validation/`.
What the policy does not check is listed in `STATUS.md` (Known gaps, Policies).

| Behaviour | Status |
|---|---|
| `<OASResource>oas://name.json|.yaml|.yml</OASResource>` from `resources/oas`, parsed at deployment | covered: `oas_validation.feature` |
| `<OASResource>` as a message template (`{oas.resource.url}`) | covered: `oas_validation_faults.feature` |
| Deployment errors `ResourceDoesNotExist`, `BadResourceURL` (not `oas://`, not JSON or YAML), `ResourceCompileFailed` (not parsable, not OpenAPI 3.0) | covered: `oas_validation.feature` |
| A `$ref` outside the document refused at deployment | covered (assumed): `oas_validation.feature` |
| Patterns: an invalid one in the recommended subset refused at deployment; a lookahead applied at runtime; an invalid one outside the subset detected only at runtime | covered: `oas_validation.feature`, `oas_validation_parameters.feature` (the runtime fault: assumed) |
| Request path minus the proxy base path matched; the specification's servers base path ignored; verb matched | covered: `oas_validation_paths.feature` |
| Concrete paths before templated ones | covered (assumed): `oas_validation_paths.feature` |
| `fault.reason` of the page's example: `POST operation not allowed on path '/persons/13'.` | covered: `oas_validation_paths.feature`, `oas_validation_faults.feature` |
| Required path, query, header and cookie parameters; values against type, enum, minimum/maximum, format, pattern, array items | covered: `oas_validation_parameters.feature` |
| `<AllowUnspecifiedParameters>` `Header`, `Query`, `Cookie`: default true; false refuses parameters not in the specification | covered: `oas_validation_parameters.feature` (transport headers and apiKey names exempt: assumed) |
| Operation-level security (apiKey in header or query, http); document-level security not enforced | covered: `oas_validation_parameters.feature` |
| Request body: existence when required (whatever `ValidateMessageBody`); schema validated only with `ValidateMessageBody` true and Content-Type `application/json`; other types pass | covered: `oas_validation_body.feature` |
| Schema keywords of the page's table: `$ref`, `additionalProperties` (boolean), `allOf` (ignored when `additionalProperties` is false: implemented, not covered), `anyOf`, `oneOf`, `not`, discriminator, `enum`, exclusive bounds, `format`, `items`, min/max of every kind, `multipleOf`, `nullable`, `pattern`, `properties`, `required`, `type`, `uniqueItems` | covered: `oas_validation_body.feature`, `gw-policies/tests/validation/oas_schema.rs` |
| Response: matched by the target path; status or `default` response; required headers present and matching; body with `ValidateMessageBody` | covered: `oas_validation_response.feature` (optional headers: assumed) |
| `<Source>` `request` (default), `response`, `message` | covered: `oas_validation_response.feature`, `oas_validation_faults.feature` |
| `steps.oasvalidation.Failed` 400 (request), 500 (response); `SourceMessageNotAvailable` 500; `NonMessageVariable` 500 | covered: `oas_validation_*.feature` |
| `fault.category` `Step`, `fault.subcategory` `OASValidationFailure`, `fault.name`, `OASValidation.{policy}.failed` | covered: `oas_validation_faults.feature` |
| `continueOnError="true"` continues the flow | covered: `oas_validation_faults.feature` |

## Not yet tabled

AccessControl `<IgnoreTrueClientIPHeader>`: read and checked as a boolean; True-Client-IP
is not evaluated whatever it says, as the page notes for Apigee (covered:
`gw-policies/tests/security/access_control.rs`).

No scenario and no table yet; the session that touches one adds it: BasicAuthentication
(beyond the row above),
AccessControl, CORS, HMAC,
JSONThreatProtection, AssertCondition, the management API resources without a section above.

## Apigee Maven plugins (their READMEs and samples on GitHub, not `docs.cloud.google.com`)

### `rust-gateway apply` (apigee-config-maven-plugin: README, `samples/`)

| Behaviour | Status |
|---|---|
| Multi-file layout `org/`, `env/<env>/`, `api/<proxy>/`; suffixed files (`kvms-targets.json`) | covered in part: `compat.feature` and the consumer scenarios use `examples/config/apigee`; suffix matching is `@assumed` in `STATUS.md` |
| Single-file `edge.json`: `orgConfig`, `envConfig.<env>`, `apiConfig.<proxy>` | covered: `apply_config.feature` |
| `apiProducts`, `developers`, `developerApps` (grouped by developer email) | covered: `apply_config.feature` |
| Management API `GET apiproducts` with `startKey` and `count` | covered: `management_paging.feature` |
| `importKeys`: a list of keys per developer, each naming its app | covered: `apply_config.feature` |
| `kvms` with entries at organization, environment and proxy scope | covered: `apply_config.feature` |
| `targetServers`, `flowhooks` (`flowHookPoint`, or `name` as in the `edge.json` sample) | covered: `apply_config.feature` |
| `keystores`, `aliases` (`format: keycertfile`, `certFilePath`, `keyFilePath`, `password`) and `references`, in that order | covered: `apply_config.feature`; applying twice replaces an existing alias (`@assumed`) |
| `aliases` in the `selfsignedcert` (the entry sent as the `CertificateGenerationSpec`) and `pkcs12` (`filePath`, `password`) formats | covered: `apply_config.feature`; applying twice `@assumed` |
| `resourcefiles` (`{name, type, file}`), `appGroups`, `appGroupApps` (grouped by AppGroup), `importAppGroupAppKeys` | covered: `apply_config.feature`; applying twice succeeds (`@assumed`) |
| `caches` | not-supported: Apigee X has no method that creates a cache; reported by name as not applied (`apply_config.feature`, `@assumed`) |
| `reports`, `ratePlans`, `spaces`, `apiCategories`, `apiDocs` | not-supported: listed as not applied (`apply_config.feature`) |
| `-Dapigee.config.options` as `--options`: `create` leaves what exists, `update` replaces it, `delete` deletes what is listed, `sync` deletes and recreates, `none` does nothing | covered: `apply_options.feature`; without the option `apply` updates (the plugin does nothing), `@gateway-only` |
| `exportAppKeys` | not-supported |
| `-Dapigee.kvm.override`, `-Dapigee.app.ignoreAPIProducts` | not-supported |

### `rust-gateway deploy` with `config.json` (apigee-deploy-maven-plugin: README step 3, sample `config.json`)

| Behaviour | Status |
|---|---|
| Root `configurations`: an array of configurations, each named like a profile | covered: `maven_config_json.feature` |
| `policies`, `proxies`, `targets`: a file `name` and `tokens` of `xpath` and `value` | covered: `maven_config_json.feature` |
| The value replaces what the xpath selects (element text; `[@name='..']` predicates) | covered: `maven_config_json.feature`; attributes, `[n]` and `text()` in `crates/gw-bundle/tests/tokens.rs` (unit tests) |
| No configuration for the profile; a rule that matches nothing | covered: `maven_config_json.feature` (`@assumed`), unit tests |
| XPath beyond the subset (`//`, wildcards, functions) | not-supported: refused by name (unit tests) |
| The plugin's other options (`override`, `async`, `clean`, `inactive`, `promote`, `googleTokenEmail`) | not-supported: `deploy` always imports a new revision and deploys it with `override=true` |

## Gateway-only tooling (no Apigee counterpart; `@gateway-only`)

| Behaviour | Status |
|---|---|
| A change reloads only what depends on it; bundles are parsed once per revision | covered: `reload.feature` |
| The periodic version check reports changes the feed lost | not-covered by a scenario: `crates/gw-control/tests/version_check.rs` |
| Key value map entries written through the management API reach the policy at once | covered: `kvm_management_cache.feature` (`@assumed`: Apigee allows a stale read) |
| A map changed on another instance is dropped from the read cache | not-covered by a scenario: `crates/gateway/tests/kvm_feed.rs` |
| Two processes on one data directory see each other's changes; version checks hold | covered: `shared_data_directory.feature`; `crates/gw-store/tests/file_shared.rs` |
| A Redis in cluster mode is refused | not-covered by a scenario: `crates/gw-store/tests/redis_cluster.rs` |
| Named management tokens with roles | covered: `management_tokens.feature` |
| `validate` fails what a deployment refuses; `convert` leaves no stale files | covered: `cli_tools.feature` |
| `<Authentication><AwsSigV4>` on a target endpoint: exact signatures (AWS's example keys, fixed clock), session token, environment credentials, per-server signing behind a load balancer, `AwsSigV4CredentialsMissing`, the streaming refusal, a Google token refused by name, `migrate-check` | covered: `target_aws_sigv4.feature`; the signer against AWS's signing test suite in `crates/gw-domain/tests/sigv4_suite.rs` |
| The secret key and the session token appear in no log, analytics record, debug transaction or response | covered: `aws_sigv4_secrets.feature` |

## Management API timestamps (`management_clock.feature`)

| Behaviour | Status |
|---|---|
| A developer's createdAt and lastModifiedAt are the time it was written, by the gateway's clock | covered: `management_clock.feature` |
| An API product's createdAt is the time it was created | covered: `management_clock.feature` |
