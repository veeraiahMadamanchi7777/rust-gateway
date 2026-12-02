# Status

What the gateway does today, what is still missing, and what was assumed where
Apigee's documentation is silent. It describes the current state only; how it
got here is in the git history. Coverage per policy and per management API
method, scenario by scenario, is in [CONFORMANCE.md](CONFORMANCE.md).

## Crates

| Crate | What |
|---|---|
| `gw-core` | Contracts: values, elements, messages, faults, context (with `RequestInfo` and the read-only variables), `Policy`, registry and `DeployContext`, ports, `LocalState` (per-instance state in `Services.local`). |
| `gw-expr` | Conditions, message templates, path and glob patterns. |
| `gw-bundle` | Bundle model, XML/YAML loading, directory/zip sources, zip packing, validation, conversion, deploy-time token replacement. |
| `gw-domain` | The records several crates agree on: developers, apps, API products, keys, OAuth tokens (kept in the `TokenStore`), keystores, aliases, references, TLS stores, target servers (`TargetServer`, used by the runtime and ServiceCallout), the key value map record (`kvm_record`), the control-plane records (`records`: environments, groups, bundles, revisions, deployments, flow hooks); one typed repository over the entity store (`repo`) that the management API, the loader and the policies share; `SslInfo` (TLS settings of targets and ServiceCallout); the consumer record cache and the KVM read cache keys (`kvm_cache`). |
| `gw-kit` | Shared building blocks, grouped by job: `config`, `message`, `faults`, `traffic`, `crypto`, `time`, `xml`. |
| `gw-store` | Memory, file and Redis adapters behind the ports. |
| `gw-policies` | The policies; `register_all` registers them; `supported` lists what each one reads. |
| `gw-runtime` | Listener, router, flow engine, fault rules, targets, shared flows, flow hooks, observers, `FeedSubscriber`. |
| `gw-control` | `StoreLoader` (the store-backed `SnapshotLoader`), `BuildCheck`, `VersionCheck`. |
| `gw-mgmt` | The management REST API (axum). |
| `gw-import` | `import`: another gateway's export (Kong decK, or the generic form) to Apigee bundles, config files and `REPORT.md`; the neutral model, the jump mechanism, the emitter. |
| `gateway` | `rust-gateway validate / convert / run / deploy / apply / migrate-check / import`; wiring; the end-to-end tests and most behaviour scenarios. |
| `gw-bdd` | Dev-only: the Cucumber harness (`GatewayWorld`) and the shared step library. See `BDD.md`. |
| `gw-testkit` | Dev-only: mock backend, test CA, fake clock, in-memory services. |

## Runtime

- Apigee's flow order, fault rules (both directions and the default rule), route rules,
  target endpoints with load balancing and health monitors, target servers, shared flows,
  FlowCallout, the four flow hooks, PostClientFlow.
- Every instance loads its snapshot from the stores before it accepts traffic and follows
  the change feed afterwards. A change reloads only the record it names
  (`SnapshotLoader::apply_scoped`, forwarded by the metrics' `CountedLoader`;
  `gw_runtime::Rebuild`); parsed bundles are cached per
  revision record; `DeploymentBuilder::rebuild` keeps what the change did not touch. A
  resync reloads everything. `gw_control::VersionCheck` compares record versions every
  `version_check_seconds` (default 30, 0 = off) and yields a change the feed lost.
- Targets: backend TLS from `<SSLInfo>` and target server `sSLInfo` (keystores,
  truststores and references from the environment's records), `Enforce`, `CommonName`
  `wildcardMatch`, `features.SSLInfo.Enforce`, `UseTargetServerSSLInfo`; per-target
  timeouts, `api.timeout`, `success.codes`, the retain properties,
  `allow.tls.session.resumption`, `use.proxy.host.header.with.target.uri`;
  `LocalTargetConnection` with templates; `X-Forwarded-For`; `X-Apigee-*` dropped.
- Gateway-only: `<Authentication><AwsSigV4>` on target endpoints and ServiceCallout signs
  the call with AWS Signature Version 4 (static keys from flow variables, normally
  `private.` ones read from an encrypted KVM, or the process's `AWS_*` variables); each
  attempt signed last, per server behind a load balancer; a missing key is the fault
  `AwsSigV4CredentialsMissing` (a gateway-only catalog entry, 500); refused with
  `request.streaming.enabled`. The signer (`gw_domain::sigv4`) passes 37 of the 38
  header-signed cases of AWS's signing test suite. A Google token in `<Authentication>`
  is refused by name. Nothing of it has been run against AWS
  (MIGRATION-KITS.md, "G3 as built").
- Bodies: request bodies forwarded, payload size limits, URL and header size limits.
  Streaming follows the endpoint properties: with `request.streaming.enabled` or
  `response.streaming.enabled` the body passes unread and policies see an empty body;
  otherwise the body is buffered up to the limit. A streamed request is not retried on
  another target server; PostClientFlow and observers see the response without a
  streamed body.
- A policy that has put a complete response in place (a ResponseCache hit, a CORS
  preflight) calls `MessageContext::respond_now`; the rest of the request flow and the
  target are skipped.
- Read-only variables: the runtime records the organization, environment, proxy,
  revision, endpoint, message id and flow stage in a typed `RequestInfo` and seals the
  context before the first policy runs. The variables the Apigee reference marks read only
  (`gw_core::is_read_only`) then keep their values: AssignMessage `<AssignVariable>`
  raises `SetVariableFailed`, JavaScript `setVariable` / `removeVariable` throw,
  ExtractVariables raises `ImmutableVariable`, other policies leave them alone. Quota,
  ResetQuota and SpikeArrest key their counters from `RequestInfo`. Observers get
  `request_started`, `target_started` and `target_responded` events.
  The CORS response headers are added to every response, error responses included, by
  a response finalizer the security policies register (`PolicyRegistry::on_response`);
  the runtime runs every registered finalizer before a response is sent.
- Graceful shutdown: SIGTERM and SIGINT stop accepting, requests in flight (and their
  PostClientFlow) finish within `shutdown_grace_seconds`.
- Observers: metrics (`/metrics` on the management listener, no token), access log,
  analytics log (`analytics_log: true`, one JSON record per request with Apigee's
  analytics fields), debug sessions' trace.

## Policies

- Traffic: Quota (`Distributed`, `Synchronous`, `AsynchronousConfiguration`; exact
  rolling window on stores with a window log, memory and Redis; a rejected request is not
  counted), ResetQuota, SpikeArrest (smoothing at no finer than one millisecond, per instance;
  `UseEffectiveCount` counts shared through the counter store), the cache
  policies (`CacheLookupTimeoutInSeconds`, `UseResponseCacheHeaders`).
- Security: VerifyAPIKey and OAuthV2 (every documented operation: authorization code,
  implicit, password, client credentials, refresh, `VerifyAccessToken`, `InvalidateToken`,
  `ValidateToken`, JWT access tokens), GetOAuthV2Info, SetOAuthV2Info, DeleteOAuthV2Info,
  RevokeOAuthV2, VerifyJWT / GenerateJWT / DecodeJWT (signed tokens, and encrypted
  tokens (JWE) with every documented key and content encryption algorithm), HMAC,
  BasicAuthentication, AccessControl, CORS, JSONThreatProtection, XMLThreatProtection,
  RegularExpressionProtection (including `XMLPayload`).
- Consumer records: VerifyAPIKey and VerifyAccessToken read the key index, app, developer
  and API products through a per-instance cache (`gw_domain::entity_cache`). A write
  through the instance drops the record before it returns; a change from another instance
  drops it when the feed delivers it; a resync empties it; a read that began before an
  invalidation is not kept. `<CacheExpiryInSeconds>` (default 180) bounds the age, capped
  by `entity_cache_seconds` (default 180, 0 = off). Token records are not cached. Missing
  records are cached too; at most 100 000 entries.
- Mediation: KeyValueMapOperations (with a read cache that management API writes and the
  change feed invalidate), AssignMessage, RaiseFault, ExtractVariables (including `XMLPayload`),
  JSONToXML, XMLToJSON, AccessEntity (every documented identifier of developer, app,
  API product and consumer key).
- Extension: JavaScript (the documented object model, including `httpClient` and
  `crypto`; engines reused per worker thread; the `javascript` feature is on by default),
  ServiceCallout (`LoadBalancer`, `LocalTargetConnection`, `SSLInfo`, fire-and-forget
  without `<Response>`), MessageLogging (buffered, written by a background task; Syslog
  over TCP and TLS, file), FlowCallout, AssertCondition.
- Validation: OASValidation against an OpenAPI 3.0 document in `resources/oas` (JSON or
  YAML, parsed and checked at deployment): path below the base path and verb, parameters,
  operation-level security, request and response bodies (in-crate schema validator),
  response headers; the documented faults and fault variables. Gaps below.
- XPath 1.0 (`gw_kit::XPath`): the full expression grammar, the `child`, `descendant`,
  `descendant-or-self`, `self` and `attribute` axes, namespace prefixes declared by the
  policy, the core function library.

## Management API

- Timestamps (`createdAt`, `lastModifiedAt`, key `issuedAt`, deployment start), certificate
  expiry checks, self-signed `notBefore` and debug session timeouts read the gateway's
  `Clock` port, like the data plane.

- Apigee's paths and shapes (verified against the Apigee REST reference): proxy and shared
  flow import, revisions, deploy and undeploy, deployment lists; environments (update,
  properties, `Operation` answers); environment groups and attachments; flow hooks; target
  servers; KVMs and entries; API products, developers, developer apps and keys with their
  attributes, statuses and products; AppGroups with their apps and keys; keystores and
  aliases (`keycertfile` PEM, encrypted PKCS #8 keys with `password`, `pkcs12`,
  `selfsignedcert`); references (`refers` must name a keystore of the environment); caches
  (list, delete); environment resource files; debug sessions (with `filter`);
  `generateDeployChangeReport` and `generateUndeployChangeReport` (validation errors,
  base path conflicts and routing changes per environment group; nothing is recorded).
- Paging: `startKey` / `count` and `expand` on API products, developers and developer apps;
  `pageSize` / `pageToken` on key value map entries, environment groups and their
  attachments, AppGroups and their apps, and debug sessions.
- Gateway-only: management tokens with roles (`/gatewaytokens`, `read-only`, `deployer`,
  `admin`, stored hashed as `MgmtToken` records; 403 `PERMISSION_DENIED`); the configured
  admin token; `/metrics`.

## Stores

- `file` (one instance, or several processes sharing the directory): puts and deletes hold
  an advisory lock on `<data dir>/entities/.lock`; each process scans the directory every
  `store.file_poll_ms` (default 1000, 0 = off) and announces what another process wrote or
  deleted.
- `redis` for several instances: records, blobs, the change feed (pub/sub), counters and
  caches. Redis must run with persistence, since it then holds the API keys.
- `memory` for tests. Counter stores provide `increment_within` and the window log
  (`window_add`, `window_take`) used by Quota.
- OAuth access tokens, refresh tokens and authorization codes are kept in a `TokenStore`
  (`gw_core::ports`), not with the records, and are not announced on the change feed. They
  follow the `records` backend: memory, files under `<data dir>/tokens`, or Redis keys with
  a TTL and one index set per app and per end user (RevokeOAuthV2 reads only those). A token
  is purged `store.token_purge_seconds` (default three days, Apigee's) after it expires; an
  access token issued with a refresh token is kept as long as the refresh token.
- **Migration:** tokens issued before the token store existed were `AccessToken` records in
  the entity store; they are no longer read, so clients holding one must get a new token.
  The old records are left in place and can be deleted.

## Tooling

- `validate` checks a bundle, its policy kinds against the registry, and reports as errors
  what `migrate-check` finds unsupported; it warns about files the gateway does not load.
- `migrate-check` lists what in an Apigee bundle the gateway does not act on, from the
  per-policy tables in `crates/gw-policies/src/supported/`.
- `convert` turns XML bundles into YAML and back; it refuses a non-empty output directory
  (`--force` clears it) and never converts a bundle over itself.
- `deploy` imports and deploys a bundle directory or zip through the management API, and
  applies the Maven deploy plugin's `config.json` for `--profile` while packaging.
- `apply` loads the Maven config plugin's files (`org/`, `env/<env>/`, `api/<proxy>/` JSON
  files, or the single-file `edge.json`): API products, developers, apps, imported keys,
  KVMs, target servers, flow hooks, keystores, aliases, references, resource files,
  AppGroups and their apps and keys. `--options` is the plugin's `apigee.config.options`:
  `create`, `update` (the default here), `delete`, `sync`, `none`.
- `import kong|generic <export> --out <dir>` translates a Kong decK dump (services, routes,
  upstreams, consumers and their keys; the `cors`, `key-auth`, `rate-limiting` plugins;
  `pre-function` and `post-function` copied into the report) or the generic form into
  bundles, config files and `REPORT.md`, and exits 1 when something was not translated.
  Not yet: regular-expression route paths, Kong's other plugins
  (`MIGRATION-KITS.md`).
- `import mulesoft` (`gw-import/src/mulesoft/`) translates Flex Gateway local-mode YAML
  and API Manager JSON (an API with its policies, SLA tiers, contracts and applications)
  into bundles, config files and `REPORT.md`; 13 policy jumps, the rest named with the
  reason (MIGRATION-KITS.md, "K3a and K3b: done"). The MuleSoft key names are assumed
  from memory of MuleSoft's documentation, which the build environment could not reach.
- `import aws` (MIGRATION-KITS.md phase K2a) reads an AWS API Gateway OpenAPI export and
  the AWS CLI's output: resources and methods to conditional flows, HTTP and mock
  integrations, stages and stage variables, custom domains and base path mappings, API
  keys and usage plans, JWT and Cognito authorizers, CORS, gateway responses, request
  validators (G1), and Lambda proxy integrations as signed Lambda invocations (G3; or to a
  function URL the user gives), with the keys in the encrypted KVM `aws-credentials` the
  config output holds empty (`--lambda-endpoint` for LocalStack). Lambda custom and AWS
  service integrations (VTL, or an invocation role: HTTP API service integrations), a
  template's function ARN known only once deployed, Lambda authorizers, `AWS_IAM`,
  resource policies, VTL beyond pass-through and stage caching are reported as not
  translated.
- Release profile (fat LTO, one codegen unit, unwinding panics) and a distroless
  `Dockerfile` (about 57 MB). Benchmarks and their results: `benches/README.md`.
- Behaviour scenarios (`BDD.md`) with the shared harness in `gw-bdd`; `@known-gap`
  scenarios are reported but not required to pass.

## Not planned

- **JavaCallout** (running Java classes from a bundle) will not be built: the gateway does
  not embed a JVM. A bundle that uses one is refused by `validate` and `migrate-check` as an
  unknown policy kind. Custom logic goes in the JavaScript policy, which stays.

## Known gaps

AWS Signature Version 4 (G3)

- Static keys only: no instance or container role (EC2/ECS metadata), no web identity
  token (EKS), no STS `AssumeRole`; an AWS integration's `credentials` role is reported,
  not translated. HTTP API service integrations (`integrationSubtype`) all have one, so
  none is translated (a decision is needed: MIGRATION-KITS.md, "G3 as built").
- No presigned URLs (the query-string form), no S3 signing rules (S3's single URI
  encoding and `UNSIGNED-PAYLOAD`), no streamed request body (refused at deployment).
- Nothing has been run against AWS from the build environment: the signer matches AWS's
  published test suite and the gateway sends what the scenarios check to a mock backend.
- Lambda invocations made by imported bundles: header names reach the event in lower case,
  bodies are text, several values of one response header become one line.

Runtime

- Transport properties not applied (listed in `CONFORMANCE.md`):
  `compression.algorithm` on the proxy endpoint, `allow.*.without.content.length`,
  `HTTPHeader.*`, the query charset property.
- A connect timeout behind a load balancer answers 503, never the 504 Apigee's page says
  it "may" return.
- Indexed message variables are read only: writing `request.queryparam.type.2` sets a
  query parameter named `type.2`. `request.header.h` still gives the whole first header
  line, not the text up to the first comma the variables reference describes.
- Resource files at organization scope (Apigee Edge only) are not read.
- Reload, measured with the shipped wiring (`CountedLoader` around `StoreLoader`;
  `cargo run --release -p gw-control --example reload_timing -- 1000`, file stores, a
  4-core cloud VM): with 1000 proxies a redeploy of one proxy takes 50 to 90 ms, a flow
  hook change about 60 ms and a target server change about 200 ms (it recompiles the
  environment); with 200 proxies about 13, 12 and 33 ms. Most of a redeploy is cloning
  the spec in `FeedSubscriber::on_change`.
- The version check does not cover revision records or consumer records: if the feed loses
  a change without a resync, a stale consumer record can be used for up to the cache TTL.

Policies

- Quota: ResetQuota in a shared flow does not check that the Quota policy it names exists
  (`InvalidRLPolicy` is checked against the API proxy's own Quota policies only).
- ResponseCache: attachment limits are not implemented. `InvalidCacheResourceReference` and
  `CacheNotFound` are not applicable: a cache exists as soon as a policy names it, and there
  is no Message Processor whose cache could be missing.
- JWT: nested signed-then-encrypted JWTs are not generated.
- The API-key benchmark slowdown is parked;
  what was measured is in `benches/README.md`.
- XPath: the other axes, `id()` and `lang()` are refused when the
  policy is deployed.
- AccessEntity: authorization code, request token, verifier and
  `consumerkey_scope` are refused by name.
- ServiceCallout: Google `<Authentication>` is refused; properties other than
  `success.codes` are accepted without a report.
- MessageLogging: Cloud Logging is refused by name. Syslog's `<SSLInfo>` reads
  `TrustStore`, `KeyStore`, `KeyAlias` and `ClientAuthEnabled` from the environment's
  records, resolved once per deployment by the first request that logs; its `Ciphers`,
  `Protocols`, `CommonName` and `IgnoreValidationErrors` are not applied (reported).
  Without a `TrustStore`, TLS trusts the web roots, `SSL_CERT_FILE` and
  `message_logging::trust_also`. `BufferMessage` and file rotation are Apigee Edge
  elements the current page does not document; they are not acted on. Lines are dropped
  when the buffer of 2500 is full.
- JavaScript: `crypto.wsSecRsaSign` / `wsSecRsaValidate`, E4X syntax. `crypto.dateFormat`
  takes UTC, GMT offsets, the short US IDs and every region ID of the built-in tz database;
  an unknown ID is an error, where Java falls back to GMT.
  The policy's `<SSLInfo>` applies to every `httpClient` call to an `https` URL, resolved
  per request against the environment's records.
- Not acted on and reported by `migrate-check`: a disabled Syslog `SSLInfo` block.
- Property sets are read by AssignMessage `<PropertySetRef>` only; `propertyset.{name}.{key}`
  flow variables are not resolved.
- Every `supported` table is written as element paths from the policy root, so an element
  read in one place is reported where it appears anywhere else (see `MIGRATION.md`).
- OASValidation does not check, and lets through without saying so at runtime: bodies of
  any content type but `application/json` (the page says so for requests; `hal+json` and
  `x-www-form-urlencoded`, listed as supported, are therefore not validated either);
  `additionalProperties` given as a schema; `readOnly` / `writeOnly`; the formats
  `binary`, `byte`, `password` and any format not on the page's list; parameters described
  by `content` instead of `schema`; object parameters in `form` style with `explode`
  (each property its own parameter); security schemes of type `oauth2` or
  `openIdConnect`, and `apiKey` in a cookie; response codes written as ranges (`2XX`); a
  response status with neither an entry nor `default`; a JSON content type whose
  `content` map has no `application/json` entry. The page says Apigee refuses to deploy a
  specification using a feature it does not support; this gateway deploys it and ignores
  the feature. Patterns use `fancy-regex` (Rust syntax close to ECMA 262: `\d` and `\w`
  are Unicode-aware, and conditionals such as `(?(1)c|d)`, which the page says fail in
  Apigee at runtime, may be applied).

Management API

- Aliases: OpenSSL's traditional encrypted PEM keys (`Proc-Type: 4,ENCRYPTED`) are refused
  (PKCS #8 encrypted keys are read). `selfsignedcert` takes the field names and defaults of
  Apigee's `CertificateGenerationSpec` as assumed (the reference page does not show it):
  RSA (2048 to 8192 bits) or ECDSA P-256/P-384 keys; SHA256withRSA, 2048 bits, 365 days.
- Debug sessions: a session records the proxy by name in the process that serves the call;
  its `filter` is evaluated against the request as the client sent it.
- `generateDeployChangeReport` treats an environment in no group as its own group (named
  `""`), and reports a deploy-time build failure as a `DEPLOYMENT` violation.
- Lists other than the paged ones above return everything.
- The version check (`version_check_seconds`) watches the records the snapshot is built
  from (`EntityKind::feeds() == Feeds::Snapshot`); the consumer record cache and the KVM
  read cache have no such safety net (a lost feed message is bounded by their TTLs).

Stores

- File store shared by processes: the directory needs working advisory locks; two writes by
  another process to one record within the same modification-time tick may be announced as
  one; counters and caches stay per process.
- Redis Cluster is not supported (connecting to one fails with a message saying so).

Tooling

- `apply` does not apply `reports`, `ratePlans`, `spaces`, `apiCategories`, `apiDocs`
  (listed when present) nor `caches` (Apigee X cannot create one); `caches.json` and
  `reports.json` are not loaded. Without `--options` apply updates (the plugin does
  nothing); `delete` leaves the environments themselves and keys go with their apps.
  apigeecli's export/import folder layout is not documented and not supported.
- Proxy endpoint properties outside Apigee's reference (such as `allow.http10`) are not
  judged by `migrate-check`.
- Analytics: `total_response_time` is measured from when the request's headers are read,
  not the client's first byte.

## Assumed, not verified against Apigee

AWS (the documentation was not reachable from the build environment)

- The Lambda proxy event (payload 1.0 and 2.0) and the reading of the function's result,
  including 502 `{"message": "Internal server error"}` for a malformed result, a function
  error and an Invoke API error (`import_aws_lambda_invoke.feature`, `@assumed`).

Management API (the reference pages are missing or silent)

- Undeploy is `DELETE` on the deploy path and returns `{}`; shared flow paths mirror the
  proxy paths and are listed under `sharedFlows`.
- Target server and KVM lists hold names; the entries list is wrapped in
  `keyValueEntries` with `nextPageToken`; unexpanded lists hold only the name, email or
  `appId`.
- The `Deployment` fields are `environment`, `apiProxy`, `revision`, `deployStartTime`,
  `state`; operations come back already `done`.
- Keystores: the `CertInfo` formats (`subject` and `issuer` as `CN=..`, Java signature
  names, `publicKey` as the key algorithm, `basicConstraints` as `CA:true`, the serial in
  decimal), the errors (404, 409, 400), and the bodies of `getCertificate`, `csr` and
  `update` (PEM text).

Tooling

- `apply`: suffixed files such as `kvms-targets.json` are read like the plain ones; relative
  file paths are tried from the current directory, then from the configuration's directory;
  `apiConfig.<proxy>.kvms` mirrors `api/<proxy>/kvms.json`. `importKeys` follows the
  plugin's sample (`{email: [{name, consumerKey, consumerSecret, apiProducts}]}`); the
  older shape `{email: {app: [...]}}` is still read.
- `deploy` with `config.json`: the XPath subset (absolute element paths, `[@attr='v']`,
  `[n]`, a final `@attr` or `text()`; anything else is an error); a rule that matches
  nothing is a warning; no configuration for the profile deploys the bundle unchanged.

Runtime (tagged `@assumed` in the scenarios)

- Without a `TrustStore` the backend must chain to a public CA, and the host name is always
  checked unless `IgnoreValidationErrors` is true. Apigee is laxer on both.
- A keystore, alias or reference that does not exist fails the call (503
  `SslHandshakeFailed`) rather than the deployment.
- Statuses: 503 for a failed handshake, 413 and 502 for `TooBigBody`; a payload limit
  outside 10M..30M refuses the deployment; the status and codes for URL and header size
  limits.
- `CommonName` `wildcardMatch`: a leading `*.` matches a wildcard certificate for that
  domain.
- Read-only variables (`read_only_variables.feature`): writing one with `<AssignVariable>`
  raises `SetVariableFailed`; JavaScript `setVariable` / `removeVariable` on one throw;
  other policies (BasicAuthentication, KVM `assignTo`, HMAC `<Output>`, GenerateJWT
  `<OutputVariable>`, FlowCallout parameters, ...) leave it unchanged without a fault
  (`MessageContext::set_named`). The pages mark the variables read only but say nothing of what a write does.
  `gateway.*` is reserved the same way.
- A `<Source>` with spaces around the message name names that message (the text is
  trimmed, as for every element); every policy that writes a variable a bundle names follows
  one rule (`gw_kit::set_variable`), BasicAuthentication included.

Policies

- RegularExpressionProtection: the error code prefix `steps.regexprotection` and the
  statuses (400 for `ThreatDetected`, 500 otherwise).
- OASValidation: the reasons other than the page's `POST operation not allowed on path
  '...'.` follow the same `[ERROR - ...: []]` shape with this gateway's wording; a `$ref`
  outside the document refuses the deployment; concrete paths match before templated ones;
  an invalid pattern outside the recommended subset raises `Failed` when used; with
  `<Header>false</Header>` the transport headers (`Host`, `Content-Length`, `User-Agent`,
  `Accept-Encoding`, `Connection`, ...), `Cookie` and the headers OpenAPI 3.0 forbids as
  parameters (`Accept`, `Content-Type`, `Authorization`) are never unspecified, and the
  names apiKey security schemes read count as defined; an optional response header may be
  absent; a response is matched by the path of `target.url` (the proxy path when there is no
  target), and a named message variable by its own path; a template naming a specification
  that does not exist raises `Failed`; the wording of `SourceMessageNotAvailable` and
  `NonMessageVariable`.
- KeyValueMapOperations: `KeyValueMapStoreFailed` for a map named by `<MapName>` that does
  not exist (the page documents only `UnsupportedOperationException`).
- AccessEntity: `EntityStoreFailed` for a store failure (the reference lists no runtime
  errors).
- JavaScript: the time limit's fault code; which errors are
  `ScriptExecutionFailedLineNumber` and `ScriptSecurityError`; `print()` output kept in
  `javascript.{policy}.print`; a `Request` body argument.
- MessageLogging: the unformatted syslog layout and the ALERT/ERROR/WARN priorities.
- ServiceCallout: `expectedcn`.
- OAuthV2: its `@assumed` scenarios were reviewed against the pages. GetOAuthV2Info and
  SetOAuthV2Info on a revoked token are documented and now cited; seven remain undocumented,
  each with its reason in the scenario: an authorization code's default lifetime, single use,
  binding to its app and the place of `state` in the redirect; the expiry fault of a JWT access
  token and the error when revoking one;
  `CacheExpiryInSeconds` 0 refused at deployment, and a literal over 180 deployed and used
  as 180.
- OAuthV2: InvalidateToken on a refresh token issued with a JWT access token fails with
  `invalid_refresh_token` (401); the page says only "a runtime error will occur".
- Quota: `second` on a distributed quota is refused with `InvalidQuotaTimeUnit`; a
  `SyncIntervalInSeconds` under 10 is used as 10 (the page sets both limits, names no error).
- ResponseCache: a response over 256 KB is sent and not cached; a key over 2 KB is neither
  looked up nor stored (the pages give the limits only).
- VerifyJWT: a future `iat` fails with `TokenNotYetValid`; a `MaxLifespan` breach or a
  missing `exp` / `nbf` fails with `InvalidToken` (the page names no fault for either).
- OAuthV2: a token none of whose scopes the app still recognizes fails VerifyAccessToken with
  `InvalidAPICallAsNoApiProductMatchFound` (401), checked after `<Scope>` and the product
  match (`security/oauth/working-scopes#summary` says the call fails but names no fault).
- GetOAuthV2Info and SetOAuthV2Info: an invalid or revoked token gets 500
  `invalid_access_token`, as the policy pages' runtime errors say;
  `reference/policies/oauth-http-status-code-reference` gives 404 for the same error.
