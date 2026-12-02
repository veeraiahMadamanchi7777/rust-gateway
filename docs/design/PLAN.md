# Development plan

What is left to do, in the order to do it, written so that each phase can be handed to
one Claude Code session on a local machine. There are two kinds of phase:

- **R5** finishes what the independent design review found ([REVIEW.md](REVIEW.md)).
  (R1, the confirmed defects, R2, the internal signals, R3, the token store, and R4, the
  deployment context for policies, are done.)
- **A to E** build the missing features listed in [STATUS.md](STATUS.md) ("Known gaps").

New to the code? Read [TOUR.md](TOUR.md) first. When a phase is finished, delete it from
this file and update STATUS.md.

**Start here: phase R5.**

## Before you start

- **Base.** Everything up to and including phases 1 and 2 (encrypted JWT, the OAuth review
  and scope check) is on `claude/maintainability-cleanup`. Merge that branch into `main`
  first and branch every phase from `main`.
- **Tools.** Rust 1.97 or later, a C compiler (QuickJS, for the JavaScript policy),
  `redis-server` on the `PATH` (the cluster scenarios use it when present), Python 3 for
  `tools/` and `corpus/`.
- **Disk.** A full build of the workspace with tests takes about 20 GB in `target/`.
- **Baseline.** `./scripts/check-all.sh` after R5.6 to R5.10 prints: tests exit 0,
  624 unit and integration tests, `1446 scenarios (1446 passed)` (one run since R5.6),
  `fmt: ok`, `file sizes ok`, `function sizes and complexity ok`. It takes about five
  minutes after the first build. Counts only ever go up.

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

## Phase R5: tidy what the review called uneven (3 to 4 hours, in any order)

None of these changes behaviour unless the row says so. One commit each.

| # | Item | REVIEW.md | Behaviour |
|---|---|---|---|
| R5.3 | Faults, the rest: the catalog's `failed = "..."` family and `gw_kit::Refusal` exist and the security policies, RegularExpressionProtection and ExtractVariables use them. Left, to do after merging `claude/phase-a` (which edits these files): `traffic/*`, `jwt`, `oauth_v2` / `security/faults.rs` (VerifyAPIKey), and the `(FaultSpec, String)` pairs of ServiceCallout, XMLThreatProtection, JSONToXML, XMLToJSON; then drop `FaultSpec::fail`. `from_code` stays: `gw-kit/tests/fault_catalog.rs` uses it | 7 | none |
| R5.5 | Duplicates, the rest (JSONPath, the `Environment` constructor, `gw_bundle::TokenPath` and `roxmltree` are done): the load-balancing algorithms shared by targets and ServiceCallout (the two differ on ties under LeastConnections and on weight 0, so sharing them changes ServiceCallout's choice: a scenario per difference first), and the four in-memory fake `EntityStore`s folded into `gw-testkit` | 10 | ServiceCallout's choice in edge cases |
| R5.7 | Layout, the rest (the conventions are in TOUR.md; `GatewayConfig`, `Environment`'s shared-flow methods, `SKIP_TO_RESPONSE` and ExtractVariables' `deploy_error` are moved): after merging `claude/phase-a`, which edits these directories, move `security/jwt/jwe_*` into `jwt/jwe/`, split `gw-mgmt/src/resources/` into `apps/` and `keystores/`, put `GenerateJwt`, `DeploymentBuilder` and `StoreLoader` each in one module directory | 12 | none |
| R5.9 | The rest (`MessageReach`, `ResponseFrom` and `parse_exact` are collapsed to one rule each): make `MessageContext.response` an `Option`, so "the response exists" is no longer guessed from a default message. It touches about 140 uses, many in files `claude/phase-a` edits: do it after that merge | 8 | only an all-default response written early |
| R5.10 | The rest (`HttpError::Tls` / `TooBig` and `AssignVariable` sharing the resource `Arc` are done): the management API using the `Clock` port (`gw_domain::records::now_millis`, `gw-mgmt/src/ids.rs`, `alias_info.rs`, `alias_pem.rs`, `debug_store.rs`) so scenario time moves `createdAt` and certificate checks; after merging `claude/phase-a`, which edits the alias and debug files | 14 | none |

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
| B7 | Version check covers consumer records and KVMs (or the caches have a shorter safety TTL). R5.4 did only the single list (`EntityKind::feeds`); the four feed followers in `gateway/src/instance.rs` are still separate | `gw-control/src/version_check.rs`, `gw-domain/src/entity_cache` | gateway-only; decide the cost first: listing every key record every 30 s is expensive |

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
