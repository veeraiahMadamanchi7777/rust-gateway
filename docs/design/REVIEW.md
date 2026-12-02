# Independent design review

A second opinion on the design as built, written by a reviewer who was given the code and
the documents but none of the reasoning behind them. It is a snapshot at commit `5ad5916`
and is not kept current: when a finding is fixed, the fix is recorded in
[PLAN.md](PLAN.md) (phases R1 to R4 come from this review), not here.

Status of the findings: finding 1 has been confirmed by reading the code a second time;
the others are the reviewer's reading and should be confirmed before they are acted on.
Paths are relative to `crates/` unless they start with `docs/`. Nothing was built or run.

## Verdict

1. The layering is real and mostly sound: normal dependencies are acyclic, match DESIGN.md,
   and policies genuinely do not know the runtime.
2. What looks odd is one recurring thing: the contracts in `gw-core` are too thin, and
   "frozen", so everything that needed more went around them: flow variables used as an
   internal bus, process-global statics, default trait methods, a bare closure hook.
3. That pattern has already produced one live defect: the per-record rebuild is dead in the
   running gateway (finding 1).
4. The clean-up merged names, not designs: `MessageReach`, `ResponseFrom`, `FaultSpec`'s
   three raise methods and `gw-domain` are each two things under one name.
5. None of it needs a rewrite. Six of the top eight findings are small or medium and do not
   change behaviour.

## What is sound

- **Dependency direction.** The graph from the `Cargo.toml` files (below) has no normal-dependency
  cycle and matches DESIGN.md's crate layout. `gw-policies` has no path to `gw-runtime`.
- **Immutable snapshot + `ArcSwap`** (`gw-runtime/src/deployment/mod.rs:63-78`): a request keeps
  the `Arc<Environment>` it matched; no lock on the request path. Simple and correct.
- **One step pipeline** (`gw-runtime/src/engine/step_runner.rs`, 56 lines) runs flows, fault
  rules, shared flows and hooks. `engine/exchange.rs:117-131` reads as Apigee's flow order.
- **Ports with optimistic versions** (`gw-core/src/ports/entity_store.rs:6-15`, `Expected`).
- **The consumer record cache** (`gw-domain/src/entity_cache/mod.rs`): the epoch rule that
  refuses to store a read that began before an invalidation is careful, and it is stated in
  the module doc as rules, not left implicit.
- **Faults as data** (`fault_catalog!`): 140 fault constants, one never raised
  (`UNHANDLED_CRITICAL_HEADER`). Messages and statuses are in one place per family.
- **`ElementReader`** (`gw-kit/src/config/reader.rs`, 87 lines) is used by every policy and
  gives uniform config errors. This is the kit piece that most clearly pays for itself.
- **STATUS.md is honest.** Its known-gap list is specific and I found it accurate except
  where noted under "documents disagree".
- **Module docs.** Almost every file opens with a paragraph saying what it is for. That is
  what makes 733 small files navigable at all.

### The dependency graph as built

Normal dependencies (workspace crates only):

```
gw-core
gw-expr      -> core
gw-bundle    -> core, expr
gw-domain    -> core, expr
gw-store     -> core
gw-kit       -> core, expr
gw-testkit   -> core, store
gw-policies  -> core, expr, domain, kit, store
gw-runtime   -> core, expr, bundle, domain
gw-control   -> core, bundle, runtime
gw-mgmt      -> core, bundle, domain, control, runtime
gateway      -> core, bundle, domain, store, kit, control, mgmt, policies, runtime
gw-bdd       -> core, bundle, domain, store, kit, testkit, runtime, policies, gateway
```

Dev-dependencies that close a loop: `gw-store -> gw-testkit -> gw-store`;
`gw-runtime -> gw-bdd -> gateway -> gw-runtime`; `gateway -> gw-bdd -> gateway`;
`gw-control -> gw-policies, gw-kit, gw-store`. Cargo allows these and, because the project
keeps tests out of `src/`, no crate is compiled twice. They matter in two ways only: see
finding 13 (where scenarios live) and finding 5 (why CORS code is in `gw-kit`).

---

## Findings, most important first

### 1. The per-record rebuild never runs in the real gateway

**Evidence.**
- `gw-runtime/src/feed.rs:17-38`: `SnapshotLoader` has `load_all`, `apply` (default: reload
  all) and `apply_scoped` (default: call `apply`, return `Rebuild::Everything`).
- `feed.rs:123`: the subscriber calls `self.loader.apply_scoped(..)`.
- `gw-runtime/src/observe/metrics/loader.rs:21-33`: `CountedLoader` overrides `load_all` and
  `apply` only.
- `gateway/src/instance.rs:144-145`: the loader given to `FeedSubscriber` is
  `observe.loader(loader.clone())`, that is, a `CountedLoader`.

So in `rust-gateway run`, `apply_scoped` resolves to the trait default, which calls
`CountedLoader::apply -> StoreLoader::apply` (`gw-control/src/loader/mod.rs:112-114`, which
throws the `Rebuild` away) and returns `Rebuild::Everything`. The spec is updated per record
and the bundle cache works, but `DeploymentBuilder::rebuild` then recompiles every proxy of
every environment and restarts what compilation starts (health monitors, per-policy state).
`gw-control`'s tests and `examples/reload_timing.rs` use `StoreLoader` directly, which is why
nothing fails and why STATUS.md's 38 ms figure does not describe the shipped wiring.

**Why it matters.** STATUS.md ("`DeploymentBuilder::rebuild` keeps what the change did not
touch") is untrue for the binary. More important is the cause: a trait that grew by default
methods silently loses behaviour in any decorator. `Counted<dyn EntityStore>`
(`observe/metrics/stores.rs:113-134`) has the same hole for `get_within`; it is harmless only
because `policy_ports.rs:31-36` happens to put the cache outside the counter.

**Recommendation.** Make `apply_scoped` the only change method on `SnapshotLoader` (delete
`apply`; a loader that cannot scope returns `Everything` itself). Forward it in
`CountedLoader`. Add one test through `gateway::Instance` that deploys proxy B and asserts
proxy A's compiled `Arc` is unchanged. More generally: no default bodies on port methods that
decorators must forward.

**Cost:** small. **Behaviour:** none visible; reloads get cheaper and health monitors stop
restarting on unrelated changes. I did not run it; confirm with the test above first.

### 2. Flow variables are the gateway's internal bus, and bundles can write to it

**Evidence.**
- Policy to runtime: `gateway.skip_to_response` (`gw-core/src/flow_signals.rs:7`), read back
  as text compared with `"true"` (`gw-runtime/src/engine/skip.rs:9-15`).
- Runtime to observers and to a policy: `gateway.flow.stage`, a string literal in four places
  and not in `flow_signals.rs` (`engine/exchange.rs:61`, `observe/timing.rs:60`,
  `observe/trace.rs:89`, `gw-policies/src/extension/javascript/variables.rs:83`).
- Correlation: observers key process-wide sharded maps on the `messageid` variable
  (`observe/timing.rs:58-104`); target latency is inferred from the stage string changing.
- Isolation: quota and spike-arrest counter keys are scoped by reading
  `organization.name`, `environment.name`, `apiproxy.name` back out of the variables
  (`gw-policies/src/traffic/inputs.rs:27-31`), although `Services` already holds org and env.
- Policy to wiring: CORS leaves its decision in `cross_origin_resource_sharing.*` for the
  response hook (`gw-kit/src/net/cors_headers.rs`).
- Nothing protects these names: `MessageContext::set` (`gw-core/src/context.rs:60-62`) and
  `set_variable` accept any name, and an explicitly set variable shadows a built-in
  (`context.rs:89-97`).

**Why it is a problem.** In Apigee these variables are read-only. Here an `AssignVariable` or
a JavaScript `context.setVariable` on `apiproxy.name` moves a proxy's quota counters into
another proxy's key space; on `messageid` it orphans the entry in `timing.rs` (it is removed
only by the same id in `finish`, so it leaks); on `gateway.skip_to_response` it skips the
target. None of that is exotic input: it is one line in a bundle. It is also why
`FlowObserver` (`gw-core/src/observer.rs:7-12`, four events, no request start, no target
events) looks minimal: the missing events are smuggled through variables.

**Recommendation.** Give `MessageContext` a small typed, read-only `RequestInfo` (org, env,
proxy, revision, endpoint, message id, stage) set by the runtime, plus a typed
`respond_now()` flag. Built-in names resolve from it and `set_variable` refuses them (Apigee
has a fault for this; ExtractVariables already declares `IMMUTABLE_VARIABLE`). Add
`request_started` and target events to `FlowObserver` and let observers key on the typed id.

**Cost:** medium. **Behaviour:** changes for bundles that overwrite read-only variables
(they would now get a fault or be ignored, as on Apigee); otherwise none.

### 3. OAuth tokens live in the configuration store

**Evidence.**
- `gw-domain/src/entities/mod.rs:15-17`: access tokens, refresh tokens (`refresh:` prefix) and
  authorization codes (`code:` prefix) are all `EntityKind::AccessToken` records.
- Every `EntityStore` put is published on the change feed (`gw-store/src/memory/entity.rs:64`,
  `file/entity.rs:128`, Redis likewise). `gateway/src/instance.rs:56-73` runs four feed
  subscribers per instance; all four receive and discard every token write.
- The port has no TTL (`gw-core/src/ports/entity_store.rs`), and I found no code that deletes
  an expired token or code. STATUS.md does not list this.
- `RevokeOAuthV2` by app or end user lists and decodes every token record of the organization
  on the request path (`gw-domain/src/entities/tokens.rs:85-109`,
  `gw-policies/src/security/oauth_info/revoke.rs:94,104`).

**Why it is a problem.** `gw-core/src/ports/mod.rs:5-8` splits state into "records every
instance must agree on" and "hot per-request state". Tokens are hot, high-volume and
short-lived, and were put in the first group. With the file store each token is a JSON file
written under the directory lock; with Redis each is a pub/sub message to every instance;
in both the set only grows.

**Recommendation.** A `TokenStore` port (put with expiry, get, delete, list by app / end
user), backed by Redis keys with TTL and a memory/file adapter that sweeps. At minimum: an
expiry on token writes and no feed publication for `AccessToken`.

**Cost:** medium to large. **Behaviour:** none for clients; storage layout changes.

### 4. The `Policy` contract has no deploy-time context, so policies keep global state

**Evidence.**
- `gw-core/src/policy.rs:64`: `PolicyFactory = fn(&PolicyDef) -> ..`. A factory sees its own
  XML and nothing else: not the org, not the services, not sibling policies.
- `gw-policies/src/traffic/quota/registry.rs:8`: `static BUILT: Mutex<Option<HashSet<String>>>`,
  written by the Quota factory (`quota/mod.rs:38`) and read by ResetQuota
  (`reset_quota.rs:64`). It is process-wide, never cleared, not per proxy, and is also
  filled by `validate`, `migrate-check` and `BuildCheck`'s trial builds, including ones that
  are then refused.
- A second registry of the same fact, per instance, filled lazily on a Quota's first request
  through a `OnceLock` (`quota/mod.rs:35,96-102,124`; `traffic/node.rs:25-56`).
- `gw-kit/src/traffic/per_instance.rs:5-10`: "the gateway is recognised by its counter
  store": a static `Vec` of `(Weak<dyn CounterStore>, Arc<T>)` scanned under a mutex, because
  `Services` has nowhere to hang per-instance state. `Node::of` runs on every counted
  request (`quota/counting.rs:39`).
- `gw-policies/src/traffic/node.rs:8,23,37` names `gw_store::memory::MemoryCounterStore`,
  against `gw-store/src/lib.rs:2-4` ("nothing outside this crate names a concrete store").
  This is the only reason `gw-policies` depends on `gw-store`.
- `gw-policies/src/extension/message_logging/tls.rs:13`: a static `EXTRA_ROOTS` as a test hook.

**Recommendation.** `fn(&PolicyDef, &DeployContext)` where `DeployContext` carries org, env,
proxy name and a per-instance registry; add `local_counters: Arc<dyn CounterStore>` to
`Services`. `PerInstance`, `BUILT`, the `OnceLock` and the `gw-store` dependency all go away,
and ResetQuota's "not checked per proxy" gap (STATUS.md) closes as a side effect.

**Cost:** medium (every factory signature changes mechanically). **Behaviour:** ResetQuota
becomes correct per proxy; nothing else.

### 5. The response hook is an ad hoc mechanism for one policy

**Evidence.**
- `gw-runtime/src/deployment/mod.rs:24`: `ResponseHook = Arc<dyn Fn(&mut MessageContext)>`,
  one slot, run at `engine/exchange.rs:103`.
- It must be registered by hand in four places: `gateway/src/policy_ports.rs:40`,
  `gw-runtime/tests/support/harness.rs:48`, `gw-control/tests/support/mod.rs:143`,
  `gw-control/examples/reload_timing.rs:107`. Commit `6dc2dcf` exists because one was missed.
  Forgetting it fails silently (no CORS headers).
- The function lives in `gw-kit/src/net/cors_headers.rs`, a "group" of one 30-line file, and
  `gw-policies/src/security/cors/mod.rs:42-44` wraps it. It is in the kit only so that
  `gw-runtime`'s tests can reach it without depending on `gw-policies`.
- The hook is not an observer (it mutates) and not a policy (it is not in the bundle), so it
  is a third kind of extension point next to `FlowObserver` and `PolicyRegistry`.

**Why.** A second need (say, a security header, or `Server-Timing`) has to wrap or overwrite
the closure. And a rule that "CORS headers go on error responses" is CORS policy behaviour
that is enforced by whoever assembles the builder.

**Recommendation.** Let policies own it: `PolicyRegistry::on_response(fn(&mut MessageContext))`
registered by `gw_policies::security::register`, and have `DeploymentBuilder::new(registry, ..)`
take the finalizers from the registry it already receives. `with_response_hook`, the `net`
group and the four manual registrations disappear.

**Cost:** small. **Behaviour:** none.

### 6. `gw-domain` holds half the shared records, and three things that are not records

**Evidence.**
- Duplicate record: `gw-runtime/src/target/server.rs:10-56` (`TargetServer`) and
  `gw-domain/src/target_server.rs:11-51` (`TargetServerRecord`) parse the same resource; the
  `flag` and `port` helpers are character-for-character copies (`server.rs:25-40`,
  `target_server.rs:22-37`). The runtime already depends on `gw-domain`.
- The key value map's cache *keys* moved to `gw-domain/src/kvm_cache.rs`, but the map's
  *record shape* is still written as raw JSON in three crates:
  `gw-policies/src/mediation/key_value_map_operations/record.rs` ("this file is the one place
  that knows the shape"), `gw-mgmt/src/resources/kvm_scope.rs:3`, `gateway/src/apply/kvms.rs:10`.
- The control-plane records (environment, deployment, revision, flow hook, env group) are in
  `gw-control/src/records/`, read by `gw-mgmt`, `gateway` and the loader, so they also fit
  `gw-domain`'s own definition ("records two or more crates must agree on"). The runtime
  cannot see them, so it reads the Environment record as raw JSON
  (`gw-runtime/src/deployment/env_settings.rs:22-32`).
- Three typed-record helper sets over `EntityStore`, each with its own error type:
  `gw_domain::entities::{load, load_from, load_within, load_from_within, save, save_to, ..}`
  (`entities/mod.rs:63-146`, `within.rs`), `gw_mgmt::records::{find, get, list, ..}`
  (`gw-mgmt/src/records.rs`), `StoreLoader::{list, one}` (`gw-control/src/loader/mod.rs:51-77`).
  `gw_domain::entities::key` and `gw_control::records::org_key` are the same function
  (`entities/mod.rs:53`, `records/mod.rs:35`).
- Not records: `entity_cache` is an `EntityStore` decorator (infrastructure);
  `SslInfo` is a config parser plus per-request resolver that needs `gw-expr`
  (`ssl_info.rs:10,61,126`) and is the only reason `gw-domain` depends on `gw-expr`.

**Verdict on the question asked.** `gw-domain/entities` is coherent. The crate as a whole is
"what had to leave `gw-kit` because someone other than a policy needed it", which is a second
grab-bag by construction, though a small one (1,150 lines).

**Recommendation.** Finish the move: all record shapes (control records, KVM, target server)
and one typed repository in `gw-domain`; delete `TargetServer`'s copy. Move `entity_cache` to
where store decorators live (`gw-store`, or beside `Counted` stores). `SslInfo` may stay but
say so in the crate doc ("records, and the TLS settings resolved against them").

**Cost:** medium. **Behaviour:** none.

### 7. Raising a fault is done three ways, with eight private "pending fault" types

**Evidence.**
- `gw-kit/src/faults/fault_spec.rs`: two constructors (`new` :21, `from_code` :38, a `const`
  string split) and three raise methods (`fault` :69, `raise` :80, `fail` :86). The difference
  between `raise` and `fail` is only where the `<family>.<policy>.failed` variable's family
  comes from.
- The family is a per-policy constant in every caller (`const FAMILY` in eight files; four
  string literals), never per fault, yet it is passed at each of about 22 call sites.
- Policies that fit neither set the variable by hand: `"JWT.failed"`
  (`security/jwt/faults.rs:48`), `"assignmessage.failed"` (`mediation/assign_message/faults.rs:24`),
  `"messagelogging.failed"`, and VerifyAPIKey sets two (`security/verify_api_key.rs:36-39`).
- "A fault and its detail, not yet tied to a policy" was invented eight times:
  `jwt/faults.rs:40`, `oauth_v2/faults.rs:44`, `service_callout/mod.rs:53`,
  `extract_variables/faults.rs:43`, `regex_protection/faults.rs:25`,
  `xml_threat_protection/screen.rs:11`, `json_to_xml/mod.rs:63`, `xml_to_json/mod.rs:63`.
- `FaultSpec` doubles as an error enum compared by value:
  `oauth_v2/verify.rs:111` (`Err(spec) if spec == key_faults::MISSING_PRODUCT_ASSOCIATION`),
  with `Err(_)` mapping every other denial to one fault at :114.

**Assessment.** Honest but not designed: `from_code` is the mediation/extension branch's
style and `fault_catalog!` the traffic/security branch's (PARALLEL.md's two policy branches),
kept side by side. Two functions wearing one name.

**Recommendation.** Put the family in the catalog
(`fault_catalog! { "steps.jwt", failed = "JWT" => .. }`, with a marker for "no policy name in
the variable"), keep one `raise(ctx, policy, args)`, drop `from_code` and `fail`. Add
`FaultSpec::with(args) -> Refusal` and `Refusal::raise(ctx, policy)` to the kit and delete
the eight local types.

**Cost:** medium, mechanical. **Behaviour:** none if each family string is carried over; the
BDD scenarios on `*.failed` variables would catch a slip.

### 8. `MessageReach` and `ResponseFrom` are behaviour-preservation switches

**Evidence and assessment, one by one.**

- `MessageReach` (`gw-kit/src/message/variable_writer.rs:4-21`). Its own doc says "the
  policies that write variables grew two sets of rules; each keeps its own so that no policy
  changes behaviour". `FlowMessages` has exactly one user, BasicAuthentication
  (`security/basic_authentication.rs:98,114,119`). The variants differ in five unrelated
  ways (named messages, response before it exists, `formparam`/`uri`, status parsing,
  fallback to a plain variable), so the name "reach" describes one of five. Honest, clearly
  documented, not a design. Apigee has one rule for what a variable write does to a message,
  so one of the two is wrong for Apigee. *Cleaner:* a single `set_variable`; if
  BasicAuthentication must differ, a private function in that policy. *Behaviour change:*
  BasicAuthentication `AssignTo`/`User`/`Password` naming `formparam.*`, `uri`, a custom
  message, or `response.*` early.
- `ResponseFrom` (`message_ref.rs:105-111`) and `response_exists` (`:113-115`):
  "the response exists" is computed as `ctx.response != Message::default()`. That is the real
  oddity: `MessageContext.response` is a `Message`, not an `Option<Message>`
  (`gw-core/src/context.rs:14`), so existence is guessed, and a policy that writes an
  all-default response has "not written" it. `ResponseFrom::ResponseFlow` is used only by the
  three threat-protection policies. *Cleaner:* `response: Option<Message>` in the context;
  `get` returns it; the threat policies check `ctx.in_response` themselves if their rule
  really is different. *Behaviour change:* only the degenerate all-default response.
- `parse_exact` (`message_ref.rs:26-33`): differs from `parse` by not trimming and by
  treating `""` as a message named `""`. Its three callers pair it with
  `ResponseFrom::ResponseFlow` every time. It preserves what looks like an accident
  (whitespace in `<Source>`). *Cleaner:* delete it; trim everywhere. *Behaviour change:* a
  `<Source> request </Source>` with spaces now resolves instead of failing.
- `FaultSpec`: finding 7.

**Recommendation.** Keep them until the behaviour is decided against the Apigee pages, but
decide: each is a recorded disagreement between two policies about one Apigee rule. Add a
scenario per difference, tagged with the page, and collapse to whichever the page supports.

**Cost:** small each. **Behaviour:** yes, in the edge cases named.

### 9. Knowledge of "what a change of kind K means" is in five places

**Evidence.** `affects_snapshot` (`gw-runtime/src/feed.rs:41-62`), `apply_change`'s match
(`gw-control/src/loader/apply.rs:29-49`), `ORG_KINDS`/`ENV_KINDS`
(`gw-control/src/version_check.rs:15-27`), `is_cached` (`gw-domain/src/entity_cache/mod.rs:39-44`)
and the `KeyValueMap` test in `gateway/src/kvm_feed.rs:17`. Four subscribers to one feed
(`gateway/src/instance.rs:56-73`); the version check wraps only the snapshot's
(`instance.rs:58`), so the two caches have no safety net (STATUS.md admits the consumer half).
`EntityKind::KeystoreAlias` is listed (`version_check.rs:26`) and never written.
`Rebuild::Bundle { name: String::new() }` is a sentinel for "shared flows only"
(`loader/apply.rs:85-88`).

**Assessment.** Coherent in outline (snapshot, feed, safety net, caches is a sensible design)
but visibly built in layers: each layer added its own list of kinds. Adding an `EntityKind`
today means remembering five lists, and the compiler helps with none (`matches!` and `_ =>`).

**Recommendation.** One function on `EntityKind` returning what it feeds
(`Snapshot(scope) | ConsumerCache | KvmCache | Nothing`), matched exhaustively; one feed
follower in `gateway` that dispatches; the version check in front of that one follower.
Remove `KeystoreAlias` or write it. Give `Rebuild` a `SharedFlows(env)` variant.

**Cost:** medium. **Behaviour:** caches gain the safety net; otherwise none.

### 10. Duplicate implementations that the "no copy-paste" rule did not catch

| What | Where | Note |
|---|---|---|
| JSONPath | `gw-kit/src/message/json_path.rs` (hand-written subset, used only by RegularExpressionProtection) and `serde_json_path` (`gw-policies/src/mediation/extract_variables/json.rs:8`) | The same expression can be accepted by one policy and refused by the other. DESIGN.md says ExtractVariables uses the kit's. |
| Load balancer | `gw-runtime/src/target/balancer/` and `gw-policies/src/extension/service_callout/balancer.rs` (166 lines: round robin, weighted, least connections, max failures again) | Follows from "policies never depend on runtime" with no port for it. |
| Target server record | finding 6 | |
| Environment assembly | `gw-runtime/src/deployment/builder.rs:74-106` and `rebuild.rs:96-138` | About 25 identical lines; `Environment { .. }` is built twice field by field. |
| Fake stores | `gw-testkit`, `gw-policies/tests/common/fakes.rs`, `gw-policies/tests/medext_support/fakes.rs`, `gw-runtime/tests/support/fakes.rs` | Four in-memory `EntityStore`s; `medext_support` is one parallel branch's copy. |
| `XPath` | `gw_bundle::XPath` (`gw-bundle/src/tokens/xpath.rs:22`) and `gw_kit::XPath` | Different jobs (write into an `Element` / query a document); same public name. |
| JOSE and X.509 stacks | `jsonwebtoken` + `josekit` in `gw-kit`; `x509-cert` in `gw-kit`, `x509-parser` + `rcgen` in `gw-mgmt` | `cargo tree -d` shows two generations of the RustCrypto crates (`digest` 0.10/0.11, `der` 0.7/0.8, `elliptic-curve` 0.13/0.14, ..) in one binary. Also `roxmltree` 0.20 in `gw-policies`, 0.21 in `gw-kit` and `gw-bundle`. |

**Recommendation.** Pick one JSONPath (the crate; delete the kit's). Move the balancer
algorithms to `gw-kit` (pure functions over candidates) and use them from both. Extract one
`Environment` constructor. Fold the fakes into `gw-testkit`. Rename `gw_bundle::XPath` to
`TokenPath`. Align `roxmltree`. The JOSE split is defensible short term (see "odd but fine").

**Cost:** small each. **Behaviour:** JSONPath unification changes which expressions
RegularExpressionProtection accepts (it gains filters).

### 11. The `supported/` tables are a second, hand-kept description of every parser

**Evidence.** `gw-policies/src/supported/` (18 files, about 1,000 lines) lists by hand what
each factory reads; `supported/mod.rs:13-15` and MIGRATION.md ask authors to keep them in
step; the only check is that an entry exists (`tests/supported.rs`). Matching is by element
name anywhere (`mod.rs:6`), which MIGRATION.md admits. The layout no longer matches either
the policies or the doc: `traffic.rs`, `security.rs`, `extension.rs`, `jwt.rs`, `oauth.rs`,
and directories `mediation/` and `xml_security/` (MIGRATION.md says four files).

**Why.** `migrate-check` is the project's headline promise ("what is not supported is
reported by name"), and its truth depends on 60-odd lists nobody verifies. Because
`ElementReader` already mediates every read, the list could be derived.

**Recommendation.** A recording `ElementReader` (a `RefCell<BTreeSet<path>>` filled by
`child`/`text`/`attr`), run by the factory during `migrate-check`; unread = everything in
the element not recorded. Keep tables only for "parsed but not acted on". This also fixes
name-versus-path matching.

**Cost:** medium to large. **Behaviour:** `migrate-check` output becomes path-exact.

### 12. The size rules: mostly good, with four specific costs

Good: files are readable in one screen, doc headers are the norm, and `engine/`,
`oauth_v2/` and `xpath/` split along real seams (lexer / parser / eval; one grant per file).
Average file is 80 lines; only 19 of 733 are within 20 lines of the limit, so the limit is
rarely the thing shaping a file.

Costs, with examples:

- **`impl` blocks split across files to fit.** `GenerateJwt` in `security/jwt/generate.rs`
  (186 lines) and `generate_parts.rs`; `DeploymentBuilder` in `deployment/builder.rs` and
  `rebuild.rs`; `StoreLoader` across five files in `gw-control/src/loader/`; `GatewayConfig`
  gets a method in `gateway/src/safety_net.rs`; `Environment` gets `run_shared_flow` in
  `engine/invoker.rs:10`. To learn what a type can do you grep, you do not open its file.
- **File names that describe a slice, not a concept.** `jwt/jwe_keys.rs`,
  `jwe_key_resolve.rs`, `jwe_verify.rs`, `jwe_faults.rs` (a `jwe_` prefix in a flat
  19-file directory, where `gw-kit` uses a `jwe/` folder for the same split);
  `xpath/parser.rs` + `parser_path.rs`; `gw-mgmt/src/resources/app_update.rs`,
  `app_key_update.rs`, `app_list.rs`, `new_key.rs`, `alias_cert.rs`, `alias_form.rs`,
  `alias_info.rs`, `alias_pem.rs` in one flat directory of 46 files.
- **Micro-files.** `mediation/extract_variables/deploy_error.rs` is one 3-line function;
  `gw-core/src/flow_signals.rs` is one constant (and not the only signal, finding 2);
  `gw-kit/src/net/` and `gw-kit/src/faults/` are folders around one file each. 32 files are
  15 lines or fewer.
- **Duplication is cheaper than a shared helper under the limit**: finding 10's
  `environment()`/`partly()` pair is the clear case.

"One concept per file" and DESIGN.md's "one policy per file" (also `gw-policies/src/lib.rs:1`)
are not what the code does, and should not be: OAuthV2 is 19 files, JWT 19, JavaScript 12.
Say "one policy per module".

**Recommendation.** Keep the limits. Add two conventions: an `impl` for a type lives in that
type's module directory (`deployment/builder/{mod,rebuild}.rs`), and a directory over about
12 files gets subfolders (`jwt/jwe/`, `resources/apps/`, `resources/keystores/`).

**Cost:** small, mechanical. **Behaviour:** none.

### 13. `gw-control` is misnamed and points the wrong way; scenarios live in the wrong crate

- `gw-control` contains the control-plane *record shapes* plus `StoreLoader`, `BuildCheck`
  and `VersionCheck`, which are data-plane components (every gateway instance runs them),
  and it depends on `gw-runtime` (`gw-control/Cargo.toml`). So `gw-mgmt -> gw-control ->
  gw-runtime`: the management API cannot be compiled without hyper and the request engine.
  `gw-mgmt` also names `gw_runtime::TraceObserver` directly (`gw-mgmt/src/state.rs:19`).
  *Recommendation:* records to `gw-domain` (finding 6); what remains is a loader, call it
  `gw-loader`; give `gw-mgmt` a small `DebugTrace` trait instead of the concrete observer.
  **Cost:** medium. **Behaviour:** none.
- `gw-runtime/tests/features/` holds 12 feature files that start the whole gateway through
  `gw-bdd` (`gw-runtime/tests/bdd.rs`), which is what creates the
  `gw-runtime -> gw-bdd -> gateway -> gw-runtime` dev loop. They are gateway scenarios; the
  other 74 files are already in `gateway/tests/features/`. *Recommendation:* move them and
  drop the dev-dependency. `cargo test -p gw-runtime` then stops building QuickJS and the
  management API. **Cost:** small.

### 14. Smaller things

- **String-typed error kinds in a port.** `HttpError::tls` / `tls_reason` / `too_big` /
  `is_too_big` encode two error kinds as message prefixes of `Connect` and `Io`
  (`gw-core/src/ports/http_exchange.rs:84-107`). Add the variants. Small; no behaviour change.
- **`FlowInvoker` also calls proxies** (`gw-core/src/ports/flow_invoker.rs:21-34`,
  `call_proxy` with a default that refuses). The name says shared flows. Rename
  (`LocalCalls`) or split.
- **`ctx.services()` returns `Result`** (`gw-core/src/context.rs:47-58`) with an invented
  `internal.ServicesUnavailable` fault, so that tests can build a context without services.
  Every stateful policy starts with `ctx.services()?`. A test convenience in the contract.
- **`AssignVariable` clones the whole resource map** per `<ResourceURL>`
  (`gw-kit/src/message/message_mutator/assign_variable.rs:42`: `Arc::new(resources.clone())`)
  because `MessageMutator::from_element` takes `&Resources` while `PolicyDef.resources` is
  already an `Arc`. Pass the `Arc`.
- **The management API bypasses the `Clock` port**: `gw-control/src/records/mod.rs:44-47`,
  `gw-mgmt/src/ids.rs`, `resources/alias_info.rs:64`, `alias_pem.rs:24` call
  `SystemTime::now()`. Scenario time cannot move `createdAt` or certificate expiry checks.
- **`EntityKind::Credential` holds a `KeyIndex`**, not a credential
  (`gw-domain/src/entities/mod.rs:13`); credentials are inside the `App` record.
- **Two `impl Cors` blocks in one file** separated by a free function
  (`security/cors/mod.rs:46,87`), and a private one-method trait `FlowName` on
  `MessageContext` (`engine/invoker.rs:43-53`) where a function would do.
- **Four bags of the same `Arc`s**: `gw_store::Stores`, `gateway::Wiring`,
  `gw_runtime::Ports`, `gw_core::Services`. Each is defensible; `Ports` and `Wiring` could
  be one.
- **Workspace manifest**: seven crates are `[workspace.dependencies]`, four
  (`gw-control`, `gw-mgmt`, `gw-policies`, `gw-runtime`) are written as paths everywhere.
- **Declared, never raised**: `UNHANDLED_CRITICAL_HEADER`
  (`security/jwt/faults.rs:36`); STATUS.md says `crit` is accepted, so this is known.

---

## Odd but fine

- **`pub use group::*` from `gw-kit`'s root with private group modules** (`gw-kit/src/lib.rs`).
  The groups are filing, not API: callers write `gw_kit::ElementReader`. That is a fair choice
  for a kit of about 60 names and it makes regrouping free. The price is that group names
  carry no weight, which is why some are loose: `crypto` holds `CredentialSource` (reads a
  header), `traffic` holds `PerInstance`, `config` holds `inner_content`, and `JsonPath` is in
  `message` while `XPath` has a group of its own. Not worth fixing on its own.
- **`EntityStore::get_within(key, max_age)`** (`ports/entity_store.rs:25`). A cache parameter
  on a store port looks wrong, but the caller (the policy's `<CacheExpiryInSeconds>`) really
  does choose the staleness per call, and the alternative is a second port. Keep it, but
  make it required (finding 1's lesson) or drop the default.
- **Policies fail open when the counter store is down** (`quota/mod.rs:142-146`). Deliberate
  and commented.
- **Two JOSE libraries.** JWE was added on `josekit` without touching the working JWS path
  on `jsonwebtoken`. Reasonable sequencing; converge when either needs work.
- **`Message` is one struct for requests and responses** with "request only" fields
  (`gw-core/src/message.rs`). It makes `MessageRef` and the mutator simple. It is also why
  "is this a response" is guessed from `verb.is_empty() && status != 0`
  (`message_mutator/mod.rs:104-111`); acceptable.
- **`Arc::new_cyclic` environment with a `Weak` back-pointer in `Services`**
  (`deployment/builder.rs:95`). Looks clever; it is the simplest way to give policies a
  `FlowInvoker` for the snapshot they belong to.
- **`gw-bdd` is a normal workspace crate that depends on `gateway`.** Dev-only by
  convention; fine.
- **`HyperClient` lives in `gw-runtime`, not `gw-store`.** It is an adapter, but it shares
  the target TLS code. Fine.
- **200 `@assumed` scenarios out of about 1,250.** Tagged, reasoned and listed; this is the
  honest way to carry them.

## Where the documents disagree with the code

| Document says | Code |
|---|---|
| DESIGN.md patterns table: `VariableScope`, a chain of `VariableProvider`s | Neither exists. `MessageContext::built_in` is a hard-coded match (`gw-core/src/context.rs:76-86`). |
| DESIGN.md: `QuotaWindow` strategy trait | No such trait; `WindowKind` enum in `gw-kit/src/traffic/rate_window/`. |
| DESIGN.md: `LogSink`, `HttpClient` "(step 2)" among `gw-core::ports` | `LogSink` is in `gw-runtime/src/observe/access_log.rs:7`. |
| DESIGN.md: "Adding a policy is one new file and one `register` line. Nothing else changes." | Also a `supported/` entry (a test fails without it), a feature file and CONFORMANCE.md. |
| DESIGN.md kit table: `JsonPath` used by ExtractVariables | ExtractVariables uses `serde_json_path`. |
| DESIGN.md: "One policy per file"; `gw-policies/src/lib.rs:1` "one per file" | Most policies are directories of 5 to 19 files. |
| DESIGN.md "No copy-paste" | Finding 10. |
| DESIGN.md header: "State of the repo: step 1 is done"; "Adapters go in `gw-store` in step 4"; the video section | The document is still the original plan in future tense with current tables patched in. A reader cannot tell which sentences are history. |
| STATUS.md: a change reloads only the record and `rebuild` keeps what it did not touch | True for `StoreLoader`; not for the shipped wiring (finding 1). |
| STATUS.md Policies: KeyValueMapOperations under "Traffic" | Code and `supported/` have it under `mediation`. |
| MIGRATION.md: tables are `traffic.rs`, `security.rs`, `mediation.rs`, `extension.rs` | Seven modules, two of them directories (finding 11). |
| `gw-store/src/lib.rs:2-4`, `gw-core/src/ports/mod.rs:2-3`: nothing outside `gw-store` names a concrete store | `gw-policies/src/traffic/node.rs:8`. |
| `gw-kit/src/net/cors_headers.rs:1-5`: "the CORS policy and the runtime both call this" | The runtime calls an opaque hook; the gateway registers this function. |
| `gw-core/src/flow_signals.rs`: "flow variables through which policies ask the runtime" | Holds one of the two `gateway.*` variables. |
| PARALLEL.md: contracts in `gw-core` etc. "are frozen" | Still stated as a standing rule after the parallel phase ended; it is the source of findings 1, 4, 5 and 14 (first item). |

## Open questions for the owner

1. Is the "frozen contracts, add a default method" rule still wanted now that the parallel
   sessions are over? Findings 1, 2, 4 and 5 all need a `gw-core` signature to change.
2. Should a bundle be able to overwrite `apiproxy.name`, `messageid`, `organization.name`?
   Apigee says no. If no, finding 2 is a correctness fix, not a tidy-up.
3. Was `CountedLoader` not forwarding `apply_scoped` known? If the per-record rebuild was
   benchmarked only through `gw-control/examples/reload_timing.rs`, the numbers in
   `benches/README.md` and STATUS.md describe a path production does not take.
4. What is the intended lifetime of token records? Is unbounded growth acceptable for the
   file store's target use (single instance), with Redis TTL the real answer?
5. `MessageReach::FlowMessages` and `ResponseFrom::ResponseFlow`: is there an Apigee page
   behind either difference, or were both kept only because tests pinned them?
6. Is `gw-mgmt` ever meant to run as its own process (a control plane without a data
   plane)? If yes, finding 13's dependency on `gw-runtime` matters now; if no, it is cosmetic.
7. Is DESIGN.md meant to be the current design or the historical plan? It cannot be both;
   I would split it into `DESIGN.md` (present tense, checked against code) and `HISTORY.md`.

## Not assessed

- Nothing was compiled or run, so finding 1 is from reading the call chain, not from a
  failing test.
- `gw-bundle`, `gw-expr`, `gw-store` (Redis scripts, file locking) and `gw-mgmt`'s handlers
  were read at the level of `lib.rs`, module layout and a few files, not line by line.
- The JWE cryptography (`gw-kit/src/crypto/jwt_codec/jwe/`) was reviewed for structure only,
  not for cryptographic correctness.
- CONFORMANCE.md (1,304 lines) and the feature files were not checked against the Apigee
  documentation.
- Performance claims in `benches/` were not examined.
