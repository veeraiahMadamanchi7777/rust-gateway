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
- OAuthV2: all documented operations are implemented with scenarios (authorization
  code, implicit, password, client credentials, refresh, `VerifyAccessToken`,
  `InvalidateToken`, `ValidateToken`, JWT access tokens), plus GetOAuthV2Info,
  SetOAuthV2Info, DeleteOAuthV2Info and RevokeOAuthV2. The OAuth session stopped before
  writing its final report, so behaviours its scenarios mark `@assumed` (for example the
  default lifetime of an authorization code) have not been reviewed.
- JWT: signed tokens only, no JWE (not reached by the OAuth and JWT session).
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
  AccessControl `IgnoreTrueClientIPHeader`;
  AssignMessage `Set/Version`, `AssignVariable/PropertySetRef`; MessageLogging
  `BufferMessage` and file rotation; ServiceCallout properties other than
  `success.codes` are accepted without a report.
- The table matches by element name, not full path (see `MIGRATION.md`).
