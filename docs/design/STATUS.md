# Status

What is built, what was verified against Apigee's documentation and
tooling, what was assumed, and the known gaps. Kept current at the end of
every session.

## Built

| Crate | What |
|---|---|
| `gw-core` | Contracts: values, elements, messages, faults, context, `Policy`, registry, ports. |
| `gw-expr` | Conditions, message templates, path and glob patterns. |
| `gw-bundle` | Bundle model, XML/YAML loading, directory/zip sources, zip packing, validation, conversion. |
| `gw-kit` | Shared building blocks, including `entities` (the consumer records) and `cors_headers`. |
| `gw-store` | Memory, file and Redis adapters behind the ports. |
| `gw-policies` | About 30 policies; `register_all` registers them. |
| `gw-runtime` | Listener, router, flow engine, fault rules, targets, shared flows, flow hooks, observers, `FeedSubscriber`. |
| `gw-control` | Control-plane records, `StoreLoader` (the store-backed `SnapshotLoader`) and `BuildCheck`. |
| `gw-mgmt` | The management REST API (axum). |
| `gateway` | `rust-gateway validate / convert / run / deploy / apply / migrate-check`; the end-to-end tests; the behaviour scenarios (`tests/features`). |
| `gw-bdd` | Dev-only: the Cucumber harness (`GatewayWorld`) and the shared step library. See `BDD.md`. |

## Contract additions (integration session)

- `gw_core::ports::EntityKind::Environment` and `EntityKind::EnvGroupAttachment`.
- `gw_runtime::FeedSubscriber::follow(stream)`: follow a stream subscribed before bootstrap.
- `gw_kit::RefOrValue::{parse, literal_value, has_reference, is_empty}`; `ValueSource` is gone.
- `gw_kit::entities` (moved from `gw_policies::security::entities`): consumer records in
  Apigee's management API shape, an app's keys nested under `credentials`, plus a
  `KeyIndex` record per consumer key (`EntityKind::Credential`) kept in step by `save_app`.
- `gw_kit::apply_cors_response_headers`, called by the runtime on every response.
- `gw_bundle::{zip_directory, zip_bundle}`.

## Management API: verified and assumed

Read from the Apigee REST reference (docs.cloud.google.com/apigee/docs/reference/apis/apigee/rest):

- Verified: proxy import is `POST .../apis?action=import&name=` with the zip in multipart
  field `file` (a raw zip body is accepted too) and returns an `ApiProxyRevision`;
  `GET apis` returns `{"proxies": [...]}`; `GET apis/{api}/revisions` a bare array;
  deploy is `POST .../environments/{env}/apis/{api}/revisions/{rev}/deployments` with
  `override` and returns a `Deployment`; env group create, patch (`updateMask`) and
  attachment create return an `Operation`; env group and attachment lists are wrapped in
  `environmentGroups` / `environmentGroupAttachments`; `GET flowhooks` is the bare array
  of the four hook points, attach is `PUT`, detach `DELETE`; KVM list is a bare array and
  entry create takes one `{name, value}`; `apiProduct`, `developer` and `app` wrap the
  product, developer and app lists; developer status and app status are `POST` with
  `action=active|inactive` / `approve|revoke`; key create is `POST .../keys` with
  `consumerKey`, `consumerSecret`, `expiresInSeconds`; `POST .../keys/{key}` takes
  `action=approve|revoke` or a body whose `apiProducts` are added; key products are
  approved or revoked with `POST .../keys/{key}/apiproducts/{product}?action=`.
- Assumed (pages missing or silent): undeploy is `DELETE` on the deploy path and returns
  `{}`; shared flow paths mirror the proxy paths, listed under `sharedFlows`; target
  server and KVM lists hold names; the entries list is wrapped in `keyValueEntries` with
  `nextPageToken`; the `Deployment` fields are `environment`, `apiProxy`, `revision`,
  `deployStartTime`, `state`. Operations come back already `done`. Paging: see
  Known gaps.
- Keystores and aliases (management API session, `claude/t1b-management-api`): see
  `CONFORMANCE.md`. Aliases are stored inside the keystore record the runtime reads;
  `EntityKind::KeystoreAlias` is unused. Only `format=keycertfile` with unencrypted PEM
  keys; `pkcs12`, `selfsignedcert` and encrypted keys are refused by name. Assumed: the
  `CertInfo` formats (`subject` and `issuer` as `CN=..`, Java signature names, `publicKey`
  as the key algorithm, `basicConstraints` as `CA:true`, the serial in decimal), errors
  (404, 409, 400), the body of `getCertificate`, `csr` and `update` (PEM text).
- References: create, get, update, delete and list (`CONFORMANCE.md`); `refers` must name a
  keystore of the environment.
- Not built: `generateDeployChangeReport`.

## `rust-gateway apply`: verified and assumed

From the Apigee Maven config plugin README and its `samples/EdgeConfig/resources/edge`
files: `org/apiProducts.json`, `org/developers.json` (arrays), `org/developerApps.json`
(an object keyed by developer email holding arrays of apps), `org/kvms.json`,
`env/<env>/kvms.json` and `api/<proxy>/kvms.json` (arrays of `{name, entry: [{name,
value}]}`), `env/<env>/targetServers.json` (array), `env/<env>/flowhooks.json` (array
of `{flowHookPoint, sharedFlow}`). Suffixed files such as `kvms-targets.json` are read
like the plain ones (the plugin's matching rule is not documented; assumed).

Assumed: the shape of `org/importKeys.json` (`{email: {app: [{consumerKey,
consumerSecret, apiProducts}]}}`; the plugin has no sample). Not loaded
(reported by name): `caches.json`, `reports.json`. apigeecli's export/import folder layout is not documented, so it is
not supported.

## Known gaps

Reported by the earlier sessions; none fixed here unless marked.

- Runtime: connect timeout is not per target; HTTPS to backends is untested and
  `SSLInfo` beyond `enabled` is ignored; graceful shutdown is not graceful (listeners
  are aborted); `LocalTargetConnection` `Path` is untested.
- Quota: `Distributed` and `Synchronous` were ignored, the rolling window was
  approximate, ResetQuota could not reach product-based quotas: **fixed** (operations
  session, below).
- OAuthV2: no authorization code or implicit grants, no `InvalidateToken`,
  `ValidateToken` or JWT access tokens. (`<GenerateResponse>` faults are honoured: the
  runtime sends a fault's own response.)
- JWT: signed tokens only, no JWE.
- RegularExpressionProtection and ExtractVariables: `XMLPayload` unsupported.
- AccessEntity: developer, app, API product and consumer key only.
  are aborted); `LocalTargetConnection` `Path` is untested. **All fixed** (runtime
  hardening session, below).
- Quota: `Distributed` and `Synchronous` are ignored (the counter store decides);
  the rolling window is approximate. ResetQuota cannot reach product-based quotas.
- OAuthV2: all documented operations are implemented with scenarios (authorization
  code, implicit, password, client credentials, refresh, `VerifyAccessToken`,
  `InvalidateToken`, `ValidateToken`, JWT access tokens), plus GetOAuthV2Info,
  SetOAuthV2Info, DeleteOAuthV2Info and RevokeOAuthV2. The OAuth session stopped before
  writing its final report, so behaviours its scenarios mark `@assumed` (for example the
  default lifetime of an authorization code) have not been reviewed.
- JWT: signed tokens only, no JWE (not reached by the OAuth and JWT session).
- RegularExpressionProtection and ExtractVariables: `XMLPayload` unsupported — **fixed** (XML
  session); XPath `$variable` references are still refused.
- AccessEntity: developer, app, API product and consumer key only — **mostly fixed**: every
  documented identifier of those four; AppGroup, authorization code, request token, verifier and
  `consumerkey_scope` are refused by name.
- ServiceCallout: `LocalTargetConnection`, `SSLInfo` and `LoadBalancer` unsupported —
  **fixed** (JavaScript and callouts session); Google `<Authentication>` is refused.
- MessageLogging: Syslog over TLS and Cloud Logging unsupported — **TLS fixed**;
  Cloud Logging is refused by name.
- JavaScript: `httpClient` and `crypto` unfinished — **fixed**; the `javascript`
  feature is on by default.
- `validate` did not check policy kinds — **fixed**: it now checks them against the
  gateway's registry.
- `convert` leaves stale files in the output directory.

Found in this session:

- The file store's change feed is in-process: two instances sharing one data directory
  do not see each other's changes. Use Redis for several instances.
- ~~Every change reloads every bundle~~ fixed: per-record reload with a parse cache
  (control-plane session, below).
- ~~KVM writes bypass the policy's read cache~~ fixed: writes invalidate it
  (control-plane session, below).
- Management API paging: `startKey` / `count` and `expand` on API products, developers and
  developer apps; `pageSize` / `pageToken` on key value map entries and environment groups
  (`CONFORMANCE.md`). Unexpanded lists hold only the name, email or `appId` (assumed, as
  Apigee answers). Other lists return everything.

## BDD foundation session

- Rules for all further work: `BDD.md` (scenario first) and `MIGRATION.md` (Apigee
  bundles unchanged). `compat/` holds Apigee-style bundles deployed unchanged by
  `crates/gateway/tests/features/compat.feature`.
- Contract additions: `gateway::Wiring` and `Instance::start_with` (clock and outbound
  HTTP client chosen by the caller); `Instance::progress` (`FeedProgress::settle`);
  `gw_runtime::FeedSubscriber::applied()`; `gw_testkit::MockBackend::set_delay`;
  `gw_policies::supported` (what each policy reads); `gateway::migrate`.
- `validate` and `deploy` now print a warning for each element the gateway does not
  act on.
- `@known-gap` scenarios (remove the tags when the gap is closed):
  `@gap-target-sslinfo` (target `SSLInfo`, and the `keepalive.timeout.millis`
  property; **closed** by the runtime session), `@gap-extractvariables-xmlpayload` (ExtractVariables
  `XMLPayload`; **closed** by the XML session).
- Found by `migrate-check` while building the tables (not acted on, so reported):
  ExtractVariables `IgnoreUnresolvedVariables`; `CacheLookupTimeoutInSeconds`
  (checked, never applied); a disabled Syslog `SSLInfo` block; GenerateJWT / VerifyJWT
  options such as `CriticalHeaders`, `KnownHeaders`, `IgnoreIssuedAt`, `MaxLifespan`;
  AccessControl `IgnoreTrueClientIPHeader`;
  AssignMessage `Set/Version`, `AssignVariable/PropertySetRef`; MessageLogging
  `BufferMessage` and file rotation; ServiceCallout properties other than
  `success.codes` are accepted without a report.
- The table matches by element name, not full path (see `MIGRATION.md`).

## Operations session (`claude/t1-operations`)

Traffic policies, metrics, the analytics log, the release build, the container
image and the benchmarks.

- **Quota** acts on `Distributed` (no: the count is the instance's own, in memory,
  whatever store is configured), `Synchronous` (yes: the central counter store on every
  request) and `AsynchronousConfiguration` (the node counts locally and exchanges counts
  with the central store every `SyncIntervalInSeconds`, default 10, or after
  `SyncMessageCount` requests). A rejected request is no longer counted (atomic
  `CounterStore::increment_within`). The rolling window is exact on stores that keep a
  window log (`CounterStore::window_add`: memory and Redis); a store without one falls
  back to the old approximation. `ratelimit.<policy>.failed` is set on a violation.
- **ResetQuota** finds the counter of a quota with `SharedName`,
  `UseQuotaConfigInAPIProduct` or `Distributed`, and gives back what is still waiting
  to be reported by an asynchronous one. `InvalidRLPolicy` is raised for a name that no
  Quota policy built in the process has (not checked per proxy).
- **SpikeArrest**: smoothing never uses an interval shorter than one millisecond; a rate
  above 1000ps is whole requests per millisecond. This was the cause of the 2.5% 429s
  in the simple benchmark (see `benches/README.md`). `ratelimit.<policy>.failed` is
  set when the policy throws.
- **Cache policies**: `CacheLookupTimeoutInSeconds` is applied (defaults 30 for
  ResponseCache, 12 for LookupCache); `UseResponseCacheHeaders` reads `Expires`;
  `cachekey` shows the documented key form.
- **Metrics**: `/metrics` on the management listener, no token (gateway-only).
  **Analytics log**: `analytics_log: true`. Both are observers or wrappers; the engine
  is unchanged.
- **Release profile** (fat LTO, one codegen unit, unwinding panics) and a `Dockerfile`
  (distroless, 57 MB), built and run in this session.

Contract additions: `gw_core::ports::{WindowAdd, WindowTotal}`; `CounterStore::
{increment_within, window_add, window_take}` (defaults provided);
`gw_kit::{PerInstance, parse_http_date}`, `RateWindow::add_within`,
`CacheKeyBuilder::shown`; `gw_runtime::observe::{Metrics, MetricsObserver,
AnalyticsLog, metrics::{stores, CountedLoader}}`; `gateway::Observability`,
`Instance::start_observed`, `GatewayConfig::analytics_log`; BDD steps in
`time_millis.rs`, `cluster.rs`, `metrics.rs`, `analytics.rs` (the `@needs-redis` tag).

Known gaps left: Quota `class.total.exceed.count` across intervals, the product's
`quotaCounterScope` per-operation counters, the `second` unit and the 10-second floor
for sync intervals are not enforced; SpikeArrest's per-node division of the rate;
ResponseCache attachment and size limits, `InvalidCacheResourceReference`,
`CacheNotFound`; analytics `total_response_time` is measured from the first flow, not
the client's first byte, and target host/IP/response-code dimensions are not written.
VerifyAPIKey reads the entity store on every request, which dominates the API-key
benchmark — **fixed**: a read cache (Tier 1 leftovers session, below).
## Control-plane session (`claude/t1-control-plane`)

Closes these gaps listed above: per-record reload and the parse cache; the KVM read
cache behind the management API; the file store's in-process feed; `convert`'s stale
files. Details of each:

- **Reload per record.** `StoreLoader::apply_scoped` reads only the record a change
  names and says how much to rebuild (`gw_runtime::Rebuild`); parsed bundles are kept
  per revision record (`loader/cache.rs`); `DeploymentBuilder::rebuild` keeps the
  compiled proxies and environments the change did not touch. Measured with
  `cargo run --release -p gw-control --example reload_timing` (file stores, the weather
  example under 200 names): redeploying one proxy took 117 ms before and 9 ms after;
  a flow hook change 116 ms and 10 ms; a target server change 118 ms and 30 ms (every
  proxy of that environment is compiled again). With 1000 proxies a redeploy takes
  38 ms; most of that is cloning the spec in `FeedSubscriber::on_change`, which is not
  changed here.
- **Periodic version check.** `gw_control::VersionCheck` wraps the feed's stream; every
  `version_check_seconds` (default 30, 0 = off) it compares the versions of the
  records the snapshot is built from with what the feed announced and yields the put
  or delete that was missed. Revision records and consumer records are not checked.
- **KVM read cache.** `gw_kit::kvm_cache` defines the cache keys (`entry_key`) and
  `invalidate(cache, map)`. The policy builds its keys with `entry_key` (its only
  change); the management API calls `invalidate` after every entry or map write; each
  instance calls it for `KeyValueMap` changes on the feed (`gateway::kvm_feed`).
- **File store shared by processes.** Puts and deletes hold an advisory lock on
  `<data dir>/entities/.lock`; each process scans the directory every
  `store.file_poll_ms` (default 1000, 0 = off) and announces what another process wrote
  or deleted. Limits: the directory needs working advisory locks; two writes by another
  process to one record within the same modification-time tick may be announced as one;
  counters and caches stay per process.
- **Redis Cluster** is not supported (the scripts and the client assume one node);
  connecting to a Redis in cluster mode now fails with a message saying so.
- **Management tokens with roles** (gateway-only): `/gatewaytokens`, roles `read-only`,
  `deployer`, `admin`, stored hashed as `MgmtToken` records; 403 `PERMISSION_DENIED`
  when the role does not permit the request. The configured admin token still works.
- **`convert`** refuses a non-empty output bundle directory (`--force` clears it) and
  never converts a bundle over itself. **`validate`** reports as errors what
  `migrate-check` finds unsupported in policies and endpoints (what a deployment
  refuses) and warns about files the gateway does not load.
- **`deploy`** applies the Maven deploy plugin's `config.json` (from `--config`, or
  beside `apiproxy/`) for `--profile` (default: the environment) when it packages the
  bundle. Verified against the plugin's README and its sample `config.json`. Assumed:
  the XPath subset (absolute element paths, `[@attr='v']`, `[n]`, a final `@attr` or
  `text()`; anything else is an error); a rule that matches nothing is a warning; no
  configuration for the profile deploys the bundle unchanged.
- **`apply`** reads the single-file `edge.json`. It applies `keystores`, `aliases`
  (`keycertfile` only; other formats are reported), `references`, `resourcefiles`,
  `appGroups`, `appGroupApps` and `importAppGroupAppKeys` (management API session), and
  reports `caches` by name as not applied (Apigee X has no cache create method). Verified against the config
  plugin's README and samples (`samples/APIandConfig/HelloWorld/edge.json`,
  `samples/EdgeConfig/resources/edge/**`): `importKeys` is `{email: [{name,
  consumerKey, consumerSecret, apiProducts}]}` (the shape assumed earlier was wrong; it
  is still read); the `edge.json` sample names a flow hook's point `name` and writes
  `continueOnError` as a string. Assumed: relative file paths are tried from the
  current directory, then from the configuration's directory; `apiConfig.<proxy>.kvms`
  mirrors `api/<proxy>/kvms.json`. Not applied, and listed as such when present:
  `reports`, `ratePlans`, `spaces`, `apiCategories`, `apiDocs`. The plugin's `-Dapigee.config.options`
  (create / update / delete / sync) are not modelled: `apply` always creates or updates.
- **Lost work.** The session's management API work against the Apigee REST reference
  was never pushed and was lost. Rebuilt since by the management API session
  (`claude/t1b-management-api`): keystores and aliases, references, their `apply`, paging,
  developer apps and keys against the reference, developer, app and API product attributes.
  environments (update, properties, `Operation` answers), deployment lists and debug sessions
  (recorded per process through `gateway::Observability::trace`), caches (list, delete) and
  environment resource files (the runtime does not read them yet), AppGroups with their apps
  and keys (VerifyAPIKey does not accept AppGroup app keys), and `apply` of resource files
  and AppGroups. Caches in the config plugin's files stay reported: Apigee X cannot create one.
- Contract additions: `gw_core::ports::EntityKind::{Keystore, KeystoreAlias, Cache,
  AppGroup, ResourceFile, MgmtToken}`; `gw_runtime::{Rebuild,
  SnapshotLoader::apply_scoped, DeploymentBuilder::rebuild}`; `gw_kit::kvm_cache`;
  `gw_bundle::{apply_tokens, TokenReport, XPath}`; `gw_control::{VersionCheck,
  StoreLoader::content, StoreLoader::bundles_parsed}`; `gw_store::StoreConfig::file_poll_ms`,
  `FileEntityStore::{poll, watch}`; `gateway::{validate, convert, apply::{Applied,
  Config}}`, `deploy::Args::{config, profile}`, `GatewayConfig::version_check_seconds`,
  `Instance::loader`.

## XML session (`claude/t1-xml`)

- Contract additions: `gw_core::Element::raw` (the inner text of a `<Payload>` holding XML, kept
  by the XML loader, `_raw` in YAML, written back unchanged by `convert`; any `Element { .. }`
  literal needs `..Default::default()`); `gw_kit::{XPath, XmlDoc, XValue, XmlNode}` (an XPath 1.0
  evaluator over `roxmltree`, written here: the full expression grammar, the `child`,
  `descendant`, `descendant-or-self`, `self` and `attribute` axes, namespace prefixes declared by
  the policy, the core function library; refused when compiled: the other axes, `$variables`,
  `id()`, `lang()`); `gw_kit::form::is_form`; `gw_kit::MutateError::SetVariableFailed`. The
  supported-elements tables are one file per policy (`supported/mediation/`,
  `supported/xml_security/`).
- New policy: XMLThreatProtection. New steps: `the inline bundle is converted to YAML ...`,
  `the management API JSON at ... is kept as ...`, `the response header ... has the values ...`,
  `the backend received a request with header ... having the values ...`.
- RegularExpressionProtection: the error code prefix `steps.regexprotection` and the statuses
  (400 for `ThreatDetected`, 500 otherwise) are still assumed: the page lists neither. JSON and
  form bodies are screened only for their Content-Type, as the page says.
- KeyValueMapOperations: `KeyValueMapStoreFailed` is this gateway's (assumed) fault for a map named
  by `<MapName>` that does not exist; the page documents only `UnsupportedOperationException`.
  `<InitialEntries>` are written the first time the policy runs after a deployment, not at the
  deployment itself.
- AccessEntity: `EntityStoreFailed` (a store failure) is not in Apigee's reference, which lists no
  runtime errors.
- Found: query parameter values reach policies percent-encoded (`request.queryparam.*`, in
  `gw-runtime/src/listener/convert.rs`); RegularExpressionProtection decodes them itself.
- Not done here: reading indexed and multi-valued header variables (`request.header.h.2`,
  `.values`, `.values.count`), which are `gw-core` built-ins.

## Runtime hardening session

- Done: graceful shutdown (`ServerHandle::shutdown_gracefully`, `Instance::shutdown`,
  `shutdown_grace_seconds`, SIGTERM and SIGINT in `run`); backend TLS from `<SSLInfo>`
  and target server `sSLInfo`; per-target timeouts, `api.timeout`, `success.codes`, the
  retain properties; `LocalTargetConnection` with templates; request bodies forwarded,
  payload size limits and streaming. Tables in `CONFORMANCE.md`.
- Contract additions: `gw_core::ports::{Exchange, Answer, ConnectOptions, TlsOptions,
  BodyReader, BodyStream, read_all}` and `HttpClient::exchange` (default: buffer and
  call `send`, so existing clients keep working); `HttpError::{tls, tls_reason, too_big,
  is_too_big}` (carried inside `Connect` and `Io`, no new variant);
  `EntityKind::Keystore`; `gw_kit::entities::{Keystore, KeystoreAlias, Reference,
  TlsStores}`; `gw_runtime::Gateway::handle_stream`, `Handled::body`, `Bodies`,
  `limits`; `DeployError::Endpoint`; `gateway::Instance::{shutdown, entities}`;
  `gw_testkit::{TestCa, Issued, TlsBackend}`; `GatewayWorld::{keep, tls,
  shutdown_took, in_flight_cut_off}`, `Reroute::send_https_to`.
- Keystore records (`gw_kit::entities::keystore`): `EntityKind::Keystore` in
  `Scope::Environment(env)`, named by the keystore, body `{"name", "aliases":
  [{"alias", "certPem", "keyPem"?}]}` with PEM as text (`certPem` is the certificate
  followed by its chain); a truststore is a keystore whose every certificate is
  trusted. `EntityKind::Reference` in the same scope, body Apigee's `Reference`
  (`name`, `description`, `resourceType`, `refers`). Both are loaded with the
  snapshot, so a change is in service once the change feed has delivered it. The
  management API for them belongs to another session; the scenarios write the records
  directly.
- Assumed (tagged `@assumed` in the scenarios): without a `TrustStore` the backend
  must chain to a public CA, and the host name is always checked unless
  `IgnoreValidationErrors` is true. Apigee is laxer on both, so a bundle that relies
  on that needs a `TrustStore` or `IgnoreValidationErrors`. A keystore, alias or
  reference that does not exist fails the call (503 `SslHandshakeFailed`) rather than
  the deployment. Statuses: 503 for a failed handshake, 413 and 502 for
  `TooBigBody`. A payload limit outside 10M..30M refuses the deployment.
- Streaming follows the properties, not the policies: an endpoint with
  `request.streaming.enabled` or `response.streaming.enabled` passes the body on
  unread and its policies see an empty body; an endpoint without it buffers up to its
  limit. A streamed request is not retried on another target server. PostClientFlow
  and observers see the response without a streamed body.
- Known gaps left: the unapplied transport properties listed in `CONFORMANCE.md`
  (`supports.http11`, `compression.algorithm`, `allow.*.without.content.length`,
  `ignore.allow.header.for.405`, `HTTPHeader.*`, the query charset property); 408
  for a slow client request; 504 and Apigee's three retries for a connect timeout
  behind a load balancer; the client IP of a chained call is the original client's;
  proxy endpoint properties outside Apigee's reference (such as `allow.http10`) are
  not judged by `migrate-check`; ServiceCallout does not use `SSLInfo` — **fixed**
  by the JavaScript and callouts session, through `HttpClient::exchange`.
- Gaps closed in a second pass: a name mismatch is no longer excused by
  `IgnoreValidationErrors`; `Enforce` for expired and self-signed certificates;
  `CommonName` `wildcardMatch` (assumed meaning: a leading `*.` matches a wildcard
  certificate for that domain); `features.SSLInfo.Enforce`, read from the
  environment record's `properties.property` list (the management API for
  environments should keep that field); `UseTargetServerSSLInfo`;
  `allow.tls.session.resumption`; `X-Forwarded-For`;
  `use.proxy.host.header.with.target.uri`; `X-Apigee-*` dropped; URL and header
  size limits (status and codes `@assumed`); the shutdown waits for PostClientFlow.
  Contract additions: `TlsOptions::{wildcard_match, no_session_resumption}`,
  `Environment::ssl_enforce`, `TargetContext::tls`.

## JavaScript and callouts session (`claude/t1-javascript-callout`)

- JavaScript: the object model of `reference/javascript-object-model` (context,
  session for the whole request, request and response with `asJSON`, `asXML`,
  `asForm` and `url`, properties, print, crypto with `dateFormat`, httpClient with
  Request, exchanges and callbacks) and the policy page's faults. The JavaScript
  half of the model is in `extension/javascript/prelude/`, the native half in
  `host.rs`.
- Engines are reused: each policy's scripts are checked at deployment; on each
  worker thread an engine (QuickJS runtime, object model, compiled program) is built
  on first use and kept until its policy is dropped. What a script leaves on the
  global object is removed after each run; an engine stopped by `timeLimit` is
  thrown away. `cargo bench -p gw-policies --bench javascript_engine`: about 20 µs
  per execution reused, about 1.3 ms when the engine is built (the old cost of
  every request); 64x.
- The `javascript` feature is on by default in the gateway binary (it already was,
  through gw-policies' defaults). QuickJS needs a C compiler; rquickjs-sys ships its
  bindings, so no libclang. `--no-default-features --features redis` leaves it out.
- ServiceCallout: `LoadBalancer` over the environment's target servers (algorithms,
  `MaxFailures`, `IsFallback`, `RetryEnabled`; the server records are read on the
  first call and the policy is rebuilt when they change), `LocalTargetConnection`,
  `SSLInfo` (the runtime's reader, moved to `gw_kit::SslInfo` unchanged), and no
  `<Response>`: the call is started and the flow does not wait.
- MessageLogging: the line is framed and put in a buffer of 2500 per policy; a
  background task writes it (keeping its TCP or TLS connection), so logging never
  delays or fails a request. Lines are dropped when the buffer is full. Syslog over
  TLS trusts the web roots, `SSL_CERT_FILE` and `message_logging::trust_also`; its
  `KeyStore` and `TrustStore` are not read (reported).
- FlowCallout: `apigee.edge.sharedflow.name` while the shared flow runs.
- Contract additions: `gw_core::ports::FlowInvoker::call_proxy` (default refuses) and
  `LocalProxy`; `gw_kit::{TargetServerRecord, JavaDateFormat, TimeZone, SslInfo}`
  (`SslInfo` moved from gw-runtime, which re-exports it); `TargetServerRecord::ssl`.
- Assumed (tagged in the features): the time limit's fault code; which errors are
  `ScriptExecutionFailedLineNumber` and `ScriptSecurityError`; the unformatted syslog
  layout and the ALERT/ERROR/WARN priorities; `expectedcn`; a `Request` body argument;
  `print()` output kept in `javascript.{policy}.print`.
- Not done: `crypto.wsSecRsaSign` / `wsSecRsaValidate`, the JavaScript policy's
  `<SSLInfo>`, E4X syntax, `apigee.edge.flowhook.name`, Cloud Logging, Google
  authentication in ServiceCallout, time zones beyond UTC, fixed offsets and the US
  zones in `crypto.dateFormat`.

## Management API session (`claude/t1b-management-api`)

- Built against the Apigee REST reference, one scenario per documented method, parameter,
  field and error (tables in `CONFORMANCE.md`): keystores and aliases (PEM `keycertfile`),
  references, paging and `expand`, developer apps and keys, attributes of developers, apps
  and API products, environments (update, properties, `Operation` answers), deployment
  lists, debug sessions, caches, environment resource files, AppGroups with apps and keys;
  `apply` of keystores, aliases, references, resource files and AppGroups.
- `EntityKind::KeystoreAlias` is unused: aliases live inside the keystore record the
  runtime reads. `EntityKind::Cache` is unused: a cache is a `<CacheResource>` of a
  deployed bundle.
- Gaps left: `pkcs12` / `selfsignedcert` aliases and encrypted keys (refused by name); a
  debug session's `filter` (refused), and it records the proxy by name in the process that
  serves the call; the runtime does not read environment resource files; VerifyAPIKey does
  not accept AppGroup app keys; scopes are not checked against the API products.
- Contract additions: `gw_control::records::Environment::more` (every other `Environment`
  field, kept); `gateway::Observability::trace` and `MgmtState::{trace, debug, with_trace}`
  (the trace observer is now among the gateway's observers); `gw_mgmt` dependencies
  `x509-parser`, `rcgen`, `rustls-pki-types`, `base64`, `time`, `gw-runtime`; BDD steps in
  `mgmt_forms.rs`, `mgmt_json_checks.rs`, `debug_data.rs`. Nothing added to `gw-core` or
  `gw-kit`.

## Tier 1 leftovers session (`claude/t1b-jwe-apikey`)

- **Consumer record cache.** VerifyAPIKey and OAuthV2 VerifyAccessToken read the key index,
  app, developer and API products through a per-instance, in-memory cache
  (`gw_kit::entity_cache`, wired in `gateway::policy_ports`). A write through the instance
  (management API, policies) drops the record before it returns; a change from another
  instance drops it when the change feed delivers it (`gateway::entity_feed`); a feed resync
  empties it; a read that began before an invalidation is not kept. The documented
  `<CacheExpiryInSeconds>` (both policies; default 180) bounds the age, capped by
  `entity_cache_seconds` in the gateway configuration (default 180, 0 = off). Token records
  are not cached: a revoked token is refused at once. Missing records are cached too, so the
  cache holds at most 100 000 entries. If the feed loses a change without a resync, a stale
  record can be used for up to the TTL (the periodic version check does not cover consumer
  records).
- Contract additions: `gw_core::ports::EntityStore::get_within` (default: `get`);
  `gw_kit::entity_cache::{EntityCache, CachedEntities, is_cached, CAPACITY}`;
  `gw_kit::entities::{load_within, load_from_within, find_key_within}`;
  `gateway::{entity_feed, policy_ports}`, `FeedProgress::and_applied`,
  `GatewayConfig::entity_cache_seconds`.

Where this session stopped (the owner parked the rest for a shared-crate clean-up):

1. Consumer record cache: **done** and merged into `claude/clever-einstein-2c2ney`, with the
   scenarios for a revoked key, a revoked app, an inactive developer, a product removed from the
   key, a deleted product or app, and two gateways on Redis (`api_key_cache.feature`,
   `api_key_cache_cluster.feature`), and `CacheExpiryInSeconds` on both policies.
2. The API-key slowdown: **parked**; what was measured and what is unknown is in
   `benches/README.md` (no fix made).
3. Encrypted JWT (JWE): **not done**. An uncompiled draft (code, scenarios, CONFORMANCE rows) is
   in `docs/design/drafts/jwe/`.
4. The remaining VerifyJWT / GenerateJWT options (`CriticalHeaders`, `KnownHeaders`,
   `IgnoreIssuedAt`, `MaxLifespan`, `TimeAllowance ref`): **not started**.
5. Review of the OAuth scenarios tagged `@assumed`: **not started** (first notes in
   `docs/design/drafts/jwe/oauth_assumed_review_notes.md`).
