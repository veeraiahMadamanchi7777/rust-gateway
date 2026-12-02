# Development plan

What is left to do, in the order to do it, written so that each phase can be handed to
one Claude Code session on a local machine. There are two kinds of phase:

- **R1 to R5** fix what the independent design review found ([REVIEW.md](REVIEW.md)).
  They come first: R1 is defects, R2 to R4 change contracts that later features build on.
- **A to E** build the missing features listed in [STATUS.md](STATUS.md) ("Known gaps").

New to the code? Read [TOUR.md](TOUR.md) first. When a phase is finished, delete it from
this file and update STATUS.md.

**Start here: phase R1.** It is small, changes no documented behaviour, needs no decision
from you, and fixes two confirmed defects.

## Before you start

- **Base.** Everything up to and including phases 1 and 2 (encrypted JWT, the OAuth review
  and scope check) is on `claude/maintainability-cleanup`. Merge that branch into `main`
  first and branch every phase from `main`.
- **Tools.** Rust 1.97 or later, a C compiler (QuickJS, for the JavaScript policy),
  `redis-server` on the `PATH` (the cluster scenarios use it when present), Python 3 for
  `tools/` and `corpus/`.
- **Disk.** A full build of the workspace with tests takes about 20 GB in `target/`.
- **Baseline.** `./scripts/check-all.sh` on the base prints: tests exit 0, 599 unit and
  integration tests, `1294 scenarios (1294 passed)` and `137 scenarios (137 passed)`,
  `fmt: ok`, `file sizes ok`, `function sizes and complexity ok`. It takes about five
  minutes after the first build. Counts only ever go up.
- **One known flaky test.** `binary::sigterm_stops_the_binary_cleanly` (gateway e2e)
  sometimes fails with `exit: Some(ExitStatus(unix_wait_status(15)))`. Phase R1 fixes the
  cause. Until then, rerun once if it is the only failure.

## Rules for every phase

These are the project's standing rules ([BDD.md](BDD.md), [MIGRATION.md](MIGRATION.md),
[PARALLEL.md](PARALLEL.md)); the prompts below repeat them in short.

1. **Scenario first.** Each behaviour starts as a Gherkin scenario that fails for the right
   reason, citing the Apigee page its expected values come from (`# Apigee: ...`) or tagged
   `@assumed` with a one-line reason. Expected values come from Apigee's documentation
   (docs.cloud.google.com/apigee/docs), never from the code.
2. **Nothing existing is weakened.** No existing test or scenario is edited, deleted or
   re-tagged to make a change pass. If one breaks, stop that item, revert it and report.
3. **Sizes.** No `.rs` file over 200 lines, no function over 40.
4. **Shared crates** (`gw-core`, `gw-kit`, `gw-domain`) have one owner at a time. Run one
   phase at a time and it is the owner. If you run two sessions at once, only one may touch
   them. Their contracts are no longer frozen: the review traced several findings to
   working around `gw-core` instead of changing it, so a phase that needs a signature in
   `gw-core` to change changes it, and says so in its report.
5. **One item, one commit.** `./scripts/check-all.sh` passes before every commit. Update
   `crates/gw-policies/src/supported/`, CONFORMANCE.md and STATUS.md with the item.
6. **Stop cleanly.** A session that runs short stops with everything that passes committed
   and a note of where it stopped.

## How to run a phase

In the repository, on a new branch from `main`, start Claude Code with Opus
(`claude --model opus`) and paste the phase's prompt. Review the session's final report,
run `./scripts/check-all.sh` yourself, then merge. The prompts are independent of each
other; the order below is the recommended one.

**Common preamble** (the prompts refer to it; paste it first):

```
You are working in this repository, an Apigee-compatible API gateway in Rust. Read first:
README.md, docs/design/DESIGN.md, docs/design/BDD.md, docs/design/MIGRATION.md,
docs/design/PARALLEL.md, docs/design/STATUS.md and docs/design/PLAN.md ("Rules for every
phase" is binding). Work sequentially, one item at a time, in the order given. For each
item: read the Apigee page, write the scenarios first and see them fail for the right
reason, make the smallest change, update the supported tables, CONFORMANCE.md and
STATUS.md, run ./scripts/check-all.sh, commit. Never edit an existing test or scenario to
make it pass: if one breaks, revert the item and report it. Where Apigee's pages are
silent, tag the scenario @assumed with the reason and list it in your report. If an item
turns out to need a decision the documentation does not settle, skip it and report the
question instead of guessing. Do not open a pull request. Final report: each item done /
partial / skipped with its commit; the final check-all output; every @assumed you added;
every question for the owner.
```

---

## Phase R1: defects found by the review (about 1 hour) — start here

No decision needed; no documented behaviour changes.

| # | Item | Where | What to do |
|---|---|---|---|
| R1.1 | Per-record reload never runs in the shipped gateway: `CountedLoader` does not forward `apply_scoped`, so every change rebuilds every proxy and restarts health monitors (REVIEW.md finding 1) | `crates/gw-runtime/src/observe/metrics/loader.rs`, `gw-runtime/src/feed.rs` (`SnapshotLoader`) | First a test through `gateway::Instance`: deploy proxy B and assert proxy A's compiled `Arc` is unchanged; see it fail. Then make `apply_scoped` the only change method on `SnapshotLoader` (remove `apply`; a loader that cannot scope returns `Rebuild::Everything` itself) and forward it in `CountedLoader`. |
| R1.2 | The same hole in the counted entity store: `get_within` is not forwarded | `gw-runtime/src/observe/metrics/stores.rs` | Forward it; make `EntityStore::get_within` a required method, or keep the default and add a test that the decorator forwards it. |
| R1.3 | Graceful stop race: SIGTERM/SIGINT handlers are installed after the listeners are up, so an early signal kills the process (the flaky e2e test) | `crates/gateway/src/run.rs` | Install the handlers before `Instance::start`. The existing test `binary::sigterm_stops_the_binary_cleanly` is the check: run it 30 times. |
| R1.4 | `messageid` overwritten by a bundle leaks an entry in the observers' timing map (part of finding 2, the part that is a leak) | `gw-runtime/src/observe/timing.rs` | Confirm with a test first. Key the timing entry on an id the runtime holds, not on the variable read back. |
| R1.5 | Re-measure the reload timings with the shipped wiring and correct STATUS.md | `crates/gw-control/examples/reload_timing.rs`, `docs/design/STATUS.md` | The 9 ms and 38 ms figures were measured without the wrapper. |

Prompt: `Phase R1 of docs/design/PLAN.md, items R1.1 to R1.5 in order. For each: confirm
the defect with a failing test before changing code; if you cannot reproduce it, do not
change code, and report that.`

## Phase R2: internal signals out of the variable space (2 to 3 hours)

REVIEW.md finding 2. The runtime, the observers and some policies talk to each other
through ordinary flow variables (`gateway.skip_to_response`, `gateway.flow.stage`,
`messageid`, `apiproxy.name`, `organization.name`, `environment.name`,
`cross_origin_resource_sharing.*`), and a bundle's AssignMessage or JavaScript can
overwrite them: writing `apiproxy.name` moves a proxy's quota counters into another
proxy's key space; writing `gateway.skip_to_response` skips the target.

Decision first: **should a bundle be able to overwrite Apigee's read-only variables?**
Apigee says no. Recommended: no. That changes behaviour only for bundles that do it.

1. Scenarios: an AssignVariable and a JavaScript `context.setVariable` on a read-only
   variable (Apigee: `reference/variables-reference`, the "Read only" column) do not change
   it; say which fault or silence the page documents.
2. `MessageContext` gains a typed, read-only `RequestInfo` (organization, environment,
   proxy, revision, endpoint, message id, stage) set by the runtime; built-in names resolve
   from it; `ctx.set` and `gw_kit::set_variable` refuse them.
3. A typed "respond now" flag replaces `SKIP_TO_RESPONSE`; quota and spike-arrest keys read
   org, env and proxy from `RequestInfo` (`gw-policies/src/traffic/inputs.rs`).
4. `FlowObserver` gains `request_started` and target events; observers stop inferring them
   from `gateway.flow.stage`.

Prompt: `Phase R2 of docs/design/PLAN.md, steps 1 to 4. Read REVIEW.md finding 2 and
confirm each of its claims in the code first. Decision: read-only variables cannot be
overwritten by a bundle.`

## Phase R3: a token store (3 to 4 hours)

REVIEW.md finding 3. Access tokens, refresh tokens and authorization codes are
`EntityStore` records: every issuance is published on the change feed to every instance,
nothing deletes an expired token, and RevokeOAuthV2 by app or end user lists and decodes
every token of the organization on the request path.

Decision first: **how long is a token record kept after it expires?** Recommended: deleted
at expiry (Redis TTL; a sweep for memory and file).

1. A `TokenStore` port in `gw-core`: put with expiry, get, delete, list by app and by end
   user. Adapters in `gw-store` (Redis keys with TTL and index sets; memory and file with a
   sweep). Token writes no longer go on the change feed.
2. Move `gw-domain/src/entities/tokens.rs` and the OAuth policies onto it. Every existing
   OAuth scenario passes unchanged.
3. A migration note in STATUS.md: tokens issued before the change are not read.

Prompt: `Phase R3 of docs/design/PLAN.md. Confirm REVIEW.md finding 3 in the code first.
Decision: <yours>.`

## Phase R4: deployment context for policies (2 to 3 hours)

REVIEW.md finding 4. `PolicyFactory = fn(&PolicyDef)` sees nothing but its own XML, so
Quota keeps a process-wide registry of names (also filled by `validate` and by refused
trial builds), `PerInstance` finds "this gateway" by its counter store's pointer, and
`gw-policies` names `gw_store::memory::MemoryCounterStore`.

1. `fn(&PolicyDef, &DeployContext)`, where `DeployContext` carries organization,
   environment, proxy name and a per-instance registry; every factory changes mechanically.
2. `Services` gains `local_counters`; `PerInstance`, the Quota `BUILT` static and the
   `gw-policies -> gw-store` dependency go away.
3. ResetQuota's `InvalidRLPolicy` is checked per proxy (closes a STATUS.md gap); scenario
   first.

Prompt: `Phase R4 of docs/design/PLAN.md, steps 1 to 3. Confirm REVIEW.md finding 4 first.`

## Phase R5: tidy what the review called uneven (3 to 4 hours, in any order)

None of these changes behaviour unless the row says so. One commit each.

| # | Item | REVIEW.md | Behaviour |
|---|---|---|---|
| R5.1 | CORS response headers registered by the policies through the registry (`PolicyRegistry::on_response`); remove `with_response_hook`, its four manual registrations and `gw-kit/src/net` | 5 | none |
| R5.2 | Finish `gw-domain`: one `TargetServer` record (delete the runtime's copy), the KVM record shape, the control-plane records from `gw-control/src/records`, one typed repository instead of three helper sets | 6 | none |
| R5.3 | Faults: the `.failed` family declared in the catalog, one `raise`, one shared "fault with its detail" type instead of eight private ones | 7 | none if each family string is carried over |
| R5.4 | One list of what a change of each `EntityKind` feeds, matched exhaustively; remove `EntityKind::KeystoreAlias`; a `Rebuild::SharedFlows` variant instead of an empty-name sentinel | 9 | caches gain the safety net |
| R5.5 | Duplicates: one JSONPath engine, load-balancing algorithms shared by targets and ServiceCallout, one `Environment` constructor, fake stores folded into `gw-testkit`, `gw_bundle::XPath` renamed, `roxmltree` on one version | 10 | JSONPath: RegularExpressionProtection accepts more expressions |
| R5.6 | Move the 12 gateway scenarios out of `gw-runtime/tests/features` into `gateway`; drop the `gw-runtime -> gw-bdd` dev-dependency | 13 | none |
| R5.7 | Layout conventions: an `impl` lives in its type's module directory; a directory over about 12 files gets subfolders (`jwt/jwe/`, `resources/apps/`) | 12 | none |
| R5.8 | Rewrite DESIGN.md in the present tense, checked against the code (the 15 disagreements listed in REVIEW.md); move the original plan to `HISTORY.md` | documents | none |
| R5.9 | The two-behaviours-under-one-name switches: `MessageReach`, `ResponseFrom`, `parse_exact`. For each difference write a scenario from the Apigee page and collapse to what the page supports; make `MessageContext.response` an `Option` | 8 | yes, in edge cases: report each before changing |
| R5.10 | Smaller items: `HttpError` variants instead of message prefixes, the management API using the `Clock` port, `AssignVariable` cloning the resource map | 14 | none |

Prompt: `Phase R5 of docs/design/PLAN.md, items <numbers>. Read the REVIEW.md finding
named in each row and confirm it in the code first. R5.9: list every behaviour difference
and its Apigee page and stop for my answer before changing code.`

Left for a later decision, not planned: deriving the `supported/` tables from what the
parsers actually read (finding 11), and renaming or splitting `gw-control` (finding 13),
which matters only if the management API should run without the data plane.

---

## Phase A: follow-ups to phases 1 and 2 (about 1 hour)

Small, documented, and they close out the JWT and OAuth work.

| # | Item | Where | Apigee page |
|---|---|---|---|
| A2 | VerifyJWT `IgnoreIssuedAt`, `MaxLifespan`, `TimeAllowance ref` | `crates/gw-policies/src/security/jwt/{verify_claims,time}.rs` | `reference/policies/verify-jwt-policy` |
| A3 | VerifyJWT `KnownHeaders` and the `crit` header; GenerateJWT `CriticalHeaders` (the fault `UNHANDLED_CRITICAL_HEADER` is declared but never raised) | `security/jwt/{verify,generate,jwe_verify}.rs` | same, and `generate-jwt-policy` |
| A4 | InvalidateToken on a refresh token tied to a JWT access token is a runtime error | `security/oauth_v2/` (`token_status`) | `security/oauth/validating-and-invalidating-access-tokens` |
| A5 | OAuthV2 `CacheExpiryInSeconds` limited to 1..180 | `security/cache_expiry.rs` | `reference/policies/oauthv2-policy#cache_expiry` |
| A6 | A refresh asking for a subset or partial overlap of scopes filters them | `security/oauth_v2/refresh.rs` | `security/oauth/working-scopes`, `access-tokens#refreshinganaccesstoken` |

Decisions to make before running it:

- A5: the page gives the range but no error for a value outside it. Either refuse the
  deployment (stricter than today: a bundle with 300 stops deploying) or keep capping at
  runtime and only document it. Recommended: keep capping, mark `@assumed`.
- A6 changes an existing scenario's expectation (`oauth_refresh.feature`, the
  `Invalid Scope` one tagged `@assumed`). That is the one case where an existing scenario
  must change; do it only if you accept the new reading.

Prompt: `Phase A of docs/design/PLAN.md: items A2 to A4, then A5 and A6 as the "Decisions"
paragraph there says (I chose: <your choices>).`

Not in this phase: nested signed-then-encrypted JWTs (Apigee's GenerateJWT has no element
for it).

## Phase B: runtime (2 to 3 hours)

| # | Item | Where | Notes |
|---|---|---|---|
| B1 | Indexed and multi-valued header variables: `request.header.h.2`, `.values`, `.values.count`, `.values.string`; the same for `queryparam` and `formparam` counts | `crates/gw-core/src/variables.rs` (shared crate) | `reference/variables-reference` |
| B2 | Query parameter values decoded before policies read them | `crates/gw-runtime/src/listener/convert.rs` | Touches every policy that reads `request.queryparam.*`; RegularExpressionProtection decodes them itself today and must stop. Expect existing scenarios to move: report each before changing anything. |
| B3 | 408 for a slow client request; 504 for a connect or I/O timeout, and the retries behind a load balancer | `gw-runtime/src/listener/accept.rs`, `target/{send,faults}.rs`, `target/balancer` | `reference/endpoint-properties-reference`, `api-platform/deploy/load-balancing-across-backend-servers` |
| B4 | Environment resource files read by the runtime (`jsc://`, `properties` and other types at environment and organization scope, with Apigee's precedence: proxy, environment, organization) | `gw-control` loader, `gw-runtime/src/deployment`, the policies' `Resources` | `api-platform/develop/resource-files` |
| B5 | Transport properties, one commit each: `compression.algorithm`, `supports.http11`, `allow.*.without.content.length`, `ignore.allow.header.for.405`, `HTTPHeader.*`, the query charset | `gw-runtime/src/target/properties.rs` and the listener | `reference/endpoint-properties-reference`; the table in CONFORMANCE.md lists them |
| B6 | The client IP seen by a chained proxy call | `gw-runtime/src/target/local.rs` | `api-platform/fundamentals/connecting-proxies-other-proxies` |
| B7 | Version check covers consumer records (or the consumer cache has a shorter safety TTL); R5.4 may already have done this | `gw-control/src/version_check.rs`, `gw-domain/src/entity_cache` | gateway-only; decide the cost first: listing every key record every 30 s is expensive |

Prompt: `Phase B of docs/design/PLAN.md, items B1 to B6 in order. B2: first list every
existing scenario and test that would change and stop for my answer before changing code.
B7: report the options and their cost only; build nothing.`

## Phase C: policies (4 to 6 hours)

Run it as two sessions, traffic first.

**C-traffic**

| # | Item | Where | Apigee page |
|---|---|---|---|
| C1 | Quota: the `second` unit; the 10-second floor of `SyncIntervalInSeconds`; `class.total.exceed.count` across intervals | `crates/gw-policies/src/traffic/quota/` | `reference/policies/quota-policy` |
| C2 | Quota from an API product: `quotaCounterScope` and per-operation quotas | `traffic/quota/`, `security/product_match.rs`, `gw-domain/src/entities/product.rs` | `quota-policy`, the ApiProduct reference |
| C3 | SpikeArrest: the rate divided by the number of instances (what `UseEffectiveCount` does on Apigee; the element is read today, check what it does first) | `traffic/spike_arrest.rs`, `traffic/node.rs` | `reference/policies/spike-arrest-policy` |
| C4 | ResponseCache: size limits, `InvalidCacheResourceReference`, `CacheNotFound` | `traffic/cache/` | `reference/policies/response-cache-policy`, `api-platform/reference/limits` |
| C5 | KeyValueMapOperations: `<InitialEntries>` written at deployment | `mediation/key_value_map_operations/`, the deployment builder | `reference/policies/key-value-map-operations-policy` |

**C-rest**

| # | Item | Where | Apigee page |
|---|---|---|---|
| C6 | AppGroup app keys in VerifyAPIKey and OAuthV2; AppGroup in AccessEntity | `security/{consumer,product_match,verify_api_key}.rs`, `gw-domain/src/entities`, `mediation/access_entity` | `api-platform/publish/organizing-client-app-ownership` |
| C7 | XPath `$variable` references (ExtractVariables, RegularExpressionProtection) | `crates/gw-kit/src/xml/xpath/` (shared crate) | `reference/policies/extract-variables-policy` |
| C8 | AccessControl `IgnoreTrueClientIPHeader`; AssignMessage `AssignVariable/PropertySetRef` (needs B4's property sets) | `security/access_control.rs`, `gw-kit/src/message/message_mutator/assign_variable.rs` | the two policy pages |
| C9 | MessageLogging: Syslog `KeyStore` / `TrustStore` from the environment's keystores; `BufferMessage`; file rotation | `extension/message_logging/` | `reference/policies/message-logging-policy` |
| C10 | JavaScript: `apigee.edge.flowhook.name`, the policy's `<SSLInfo>` for `httpClient`, IANA time zones in `crypto.dateFormat` | `extension/javascript/`, `gw-kit/src/time/time_zone.rs` | `reference/javascript-object-model` |
| C11 | The `supported` tables match by full element path, not name | `crates/gw-policies/src/supported/`, `crates/gateway/src/migrate/` | MIGRATION.md |

Prompts: `Phase C-traffic of docs/design/PLAN.md, items C1 to C5 in order.` and
`Phase C-rest of docs/design/PLAN.md, items C6 to C11 in order.`

## Phase D: management API, stores and tooling (3 to 5 hours)

| # | Item | Where | Notes |
|---|---|---|---|
| D1 | `generateDeployChangeReport` | `crates/gw-mgmt/src/resources/deployments.rs` | REST reference, `organizations.environments.apis.revisions.deployments` |
| D2 | Paging on the remaining lists | `gw-mgmt/src/resources/*_list.rs` | only where the REST reference documents paging for that list |
| D3 | Debug session `filter` | `gw-mgmt/src/resources/debug_*.rs` | `organizations.environments.apis.revisions.debugsessions` |
| D4 | Aliases: `selfsignedcert`, encrypted PEM keys, then `pkcs12` | `gw-mgmt/src/resources/alias_*.rs` | `rcgen` is already a dependency; pkcs12 needs a new one without OpenSSL |
| D5 | `apply`: the config plugin's `create` / `update` / `delete` / `sync` options | `crates/gateway/src/apply/` | the plugin's README |
| D6 | Analytics: target host, IP and response code; response time from the client's first byte | `gw-runtime/src/observe/` | `api-platform/analytics/analytics-reference` |
| D8 | `ci/docker-k8s-scaling`: merge it, keeping `main`'s Dockerfile and moving the branch's compose, Kubernetes and workflow files to the config path `/etc/rust-gateway/` | repository root | a decision, then a merge |

Prompt: `Phase D of docs/design/PLAN.md, items D1 to D6 in order; D8: <your
decision>.`

## Phase E: the API-key slowdown (cap it at 2 hours)

An investigation, not a build; it needs a quiet machine, so a local run suits it. What was
measured is in `benches/README.md` ("The API-key slowdown ... parked"): about 11% fewer
requests per second on pass-through between `8900fbb` and `9e7634e`, cause unknown.

1. Reproduce with `benches/fixed-rate/alternate.sh` (ten alternating rounds, pinned cores).
2. The experiment not yet tried: `9e7634e` with no observer and no store wrappers at all,
   to tell the code's cost from code-layout effects.
3. Bisect the commits between the two with the same script.
4. Fix only what a measurement proves. Record every result in `benches/README.md`,
   including "no cause found".

Prompt: `Phase E of docs/design/PLAN.md. Change no behaviour. Stop after two hours of
work with the results written up, whatever they are.`

## Not planned

Decide these before anyone spends time on them; each is far larger than an item above.

- **JavaCallout**: decided, not built (STATUS.md).
- **Redis Cluster**: needs the Lua scripts and key layout reworked for hash slots.
- **Cloud Logging** in MessageLogging and **Google authentication** in ServiceCallout:
  both need Google credentials handling.
- **E4X** and `crypto.wsSecRsaSign` / `wsSecRsaValidate` in JavaScript.
- **apigeecli's export/import layout** and `apply` of `reports`, `ratePlans`, `spaces`,
  `apiCategories`, `apiDocs`.
- **The other `@assumed` scenarios** (about 180 outside OAuth): a review like phase 2's,
  policy by policy.

## Choosing what to build first

`corpus/results.json` holds `validate` and `migrate-check` output over a corpus of public
Apigee bundles (`corpus/summarise.py` prints the totals). Sort phases B to D by what real
bundles hit there, and drop items nothing in the corpus uses.
