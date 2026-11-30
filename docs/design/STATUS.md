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
  `deployStartTime`, `state`. Operations come back already `done`. Paging parameters
  are accepted and ignored: every list returns everything.
- Not built: environments other than create/list/get/delete, caches, references,
  keystores, app groups, `generateDeployChangeReport`, trace sessions over the API.

## `rust-gateway apply`: verified and assumed

From the Apigee Maven config plugin README and its `samples/EdgeConfig/resources/edge`
files: `org/apiProducts.json`, `org/developers.json` (arrays), `org/developerApps.json`
(an object keyed by developer email holding arrays of apps), `org/kvms.json`,
`env/<env>/kvms.json` and `api/<proxy>/kvms.json` (arrays of `{name, entry: [{name,
value}]}`), `env/<env>/targetServers.json` (array), `env/<env>/flowhooks.json` (array
of `{flowHookPoint, sharedFlow}`). Suffixed files such as `kvms-targets.json` are read
like the plain ones (the plugin's matching rule is not documented; assumed).

Assumed: the shape of `org/importKeys.json` (`{email: {app: [{consumerKey,
consumerSecret, apiProducts}]}}`; the plugin has no sample). Not loaded:
`references.json`, `keystores.json`, `aliases.json`, `caches.json`, `appGroups*.json`,
`reports.json`, the single-file `edge.json`, and the deploy plugin's `config.json`
token replacement. apigeecli's export/import folder layout is not documented, so it is
not supported.

## Known gaps

Reported by the earlier sessions; none fixed here unless marked.

- Runtime: connect timeout is not per target; HTTPS to backends is untested and
  `SSLInfo` beyond `enabled` is ignored; graceful shutdown is not graceful (listeners
  are aborted); `LocalTargetConnection` `Path` is untested.
- Quota: `Distributed` and `Synchronous` are ignored (the counter store decides);
  the rolling window is approximate. ResetQuota cannot reach product-based quotas.
- OAuthV2: no authorization code or implicit grants, no `InvalidateToken`,
  `ValidateToken` or JWT access tokens. (`<GenerateResponse>` faults are honoured: the
  runtime sends a fault's own response.)
- JWT: signed tokens only, no JWE.
- RegularExpressionProtection and ExtractVariables: `XMLPayload` unsupported.
- AccessEntity: developer, app, API product and consumer key only.
- ServiceCallout: `LocalTargetConnection`, `SSLInfo` and `LoadBalancer` unsupported.
- MessageLogging: Syslog over TLS and Cloud Logging unsupported.
- JavaScript: `httpClient` and `crypto` unfinished; the policy is behind the
  `javascript` feature (`cargo build --features javascript`).
- `validate` did not check policy kinds — **fixed**: it now checks them against the
  gateway's registry.
- `convert` leaves stale files in the output directory.

Found in this session:

- The file store's change feed is in-process: two instances sharing one data directory
  do not see each other's changes. Use Redis for several instances.
- Every change that affects the snapshot reloads every deployed bundle from its zip
  (no per-record reload, no parse cache).
- KVM entries written through the management API bypass the KeyValueMapOperations read
  cache, so a policy may serve a cached value until its `ExpiryTimeInSecs` passes.
- Management API lists are not paged, and `expand` / `count` / `startKey` are ignored.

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
  `@gap-quota-distributed-synchronous` (Quota `Distributed`, `Synchronous`),
  `@gap-target-sslinfo` (target `SSLInfo`, and the `keepalive.timeout.millis`
  property), `@gap-extractvariables-xmlpayload` (ExtractVariables `XMLPayload`).
- Found by `migrate-check` while building the tables (not acted on, so reported):
  ExtractVariables `IgnoreUnresolvedVariables`; `CacheLookupTimeoutInSeconds`
  (checked, never applied); a disabled Syslog `SSLInfo` block; GenerateJWT / VerifyJWT
  options such as `CriticalHeaders`, `KnownHeaders`, `IgnoreIssuedAt`, `MaxLifespan`;
  OAuthV2 `ExternalAuthorization`, `StoreToken`, `ReuseRefreshToken`,
  `RFCCompliantRequestResponse`; AccessControl `IgnoreTrueClientIPHeader`;
  AssignMessage `Set/Version`, `AssignVariable/PropertySetRef`; MessageLogging
  `BufferMessage` and file rotation; ServiceCallout properties other than
  `success.codes` are accepted without a report.
- The table matches by element name, not full path (see `MIGRATION.md`).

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
- **`apply`** reads the single-file `edge.json` and, in both forms, `keystores`,
  `aliases` (`format: keycertfile`), `references`, `resourcefiles`, `caches`,
  `appGroups`, `appGroupApps` and `importAppGroupAppKeys`. Verified against the config
  plugin's README and samples (`samples/APIandConfig/HelloWorld/edge.json`,
  `samples/EdgeConfig/resources/edge/**`): `importKeys` is `{email: [{name,
  consumerKey, consumerSecret, apiProducts}]}` (the shape assumed earlier was wrong; it
  is still read); the `edge.json` sample names a flow hook's point `name` and writes
  `continueOnError` as a string. Assumed: relative file paths are tried from the
  current directory, then from the configuration's directory; `caches.json` is the 1.x
  plugin's file and goes to a gateway-only `POST .../caches`; `apiConfig.<proxy>.kvms`
  mirrors `api/<proxy>/kvms.json`. Not applied, and listed as such when present:
  `reports`, `ratePlans`, `spaces`, `apiCategories`, `apiDocs`, alias formats `pkcs12`
  and `selfsignedcert` (an error). The plugin's `-Dapigee.config.options`
  (create / update / delete / sync) are not modelled: `apply` always creates or updates.
- Contract additions: `gw_core::ports::EntityKind::{Keystore, KeystoreAlias, Cache,
  AppGroup, ResourceFile, MgmtToken}`; `gw_runtime::{Rebuild,
  SnapshotLoader::apply_scoped, DeploymentBuilder::rebuild}`; `gw_kit::kvm_cache`;
  `gw_bundle::{apply_tokens, TokenReport, XPath}`; `gw_control::{VersionCheck,
  StoreLoader::content, StoreLoader::bundles_parsed}`; `gw_store::StoreConfig::file_poll_ms`,
  `FileEntityStore::{poll, watch}`; `gateway::{validate, convert, apply::{Applied,
  Config}}`, `deploy::Args::{config, profile}`, `GatewayConfig::version_check_seconds`,
  `Instance::loader`.
