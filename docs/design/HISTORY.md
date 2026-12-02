# History: the original plan

This is the plan the gateway was first built from, kept as it was written (future tense,
steps 0 to 5). It is history, not a description of the code: the current design is
[DESIGN.md](DESIGN.md), the current state [STATUS.md](STATUS.md).

---

## Rust API gateway modelled on Apigee — reuse-first plan

## Context

The goal is unchanged: an API gateway in Rust with Apigee's features and configuration format
(XML bundles plus a YAML equivalent, management API, embedded JavaScript, files + memory with
optional Redis). The feature scope and phase contents approved earlier still stand.

New direction from the user:

1. **No huge files.** Reusability is the main goal.
2. **Build the reusable pieces first**, with clear design patterns, before any feature.
3. **A video** that explains the design and how the code base works.

State of the repo: step 1 is done (`gw-core`, `gw-expr`, size checks), and the storage ports from
step 2 are written. See "Scaling" and "Apigee build and deploy compatibility" below for the two
additions made after the first version of this plan.

## Rules for every file

- **Size:** at most 200 lines per source file and 40 lines per function. Tests live in a sibling
  `tests.rs` or the crate's `tests/` directory, never at the bottom of the file they test.
- **One concept per file.** One policy per file, one load-balancing algorithm per file, one
  validation rule per file.
- **No copy-paste.** Anything needed by two modules moves into `gw-kit` (below) before the second
  use is written.
- **Enforced, not just promised:** `scripts/check-sizes.sh` fails the build over the limits, and
  clippy runs with `too_many_lines` and `cognitive_complexity` as errors. Both run in CI and in
  the verification step of every phase.

## Design patterns and where each is used

| Pattern | Where | What it buys |
|---|---|---|
| **Ports and adapters** | Traits in `gw-core::ports`: `EntityStore`, `BlobStore`, `ChangeFeed`, `CounterStore`, `CacheStore`, `Clock` (built), `HttpClient`, `LogSink` (step 2). Adapters: memory, file, Redis, hyper. | Runtime and policies never name a concrete store or client; tests use fakes; Redis is a drop-in. |
| **Registry + factory** | `PolicyRegistry` maps a policy kind (`"SpikeArrest"`) to a `PolicyFactory`, or to a `DeployedPolicyFactory` that also receives the `DeployContext` (organization, environment, proxy, the bundle's other policies). | Adding a policy is one new file and one `register` line. Nothing else changes. |
| **Strategy** | `Balancer` (round robin, weighted, least connections), `QuotaWindow` (calendar, rolling, flexi), `HealthProbe` (TCP, HTTP), `ElementSource` (XML, YAML), `BundleSource` (directory, zip). | Each variant is a small file behind one trait. |
| **Pipeline (chain of steps)** | One `StepRunner` executes a list of steps. | The same code runs proxy flows, target flows, fault rules, shared flows and flow hooks. |
| **Composite** | `VariableScope`: a chain of `VariableProvider`s, one per namespace (`request.*`, `response.*`, `system.*`, custom). | New variable namespaces plug in without touching the context. |
| **Observer** | `FlowObserver` receives step, flow and fault events. | Trace, metrics and access log are observers; the engine contains no logging code. |
| **Rule objects** | `ValidationRule` trait, one rule per file, run over a loaded bundle. | Validation grows by adding files. |
| **Immutable snapshot + atomic swap** | A deployment is an immutable `Arc<Deployment>` swapped with `arc-swap`. | Hot deploys with no locks on the request path. |
| **Typed reader** | `ElementReader` turns an `Element` into typed fields with uniform errors (file, element path, reason). | Every policy parses its config the same way in a few lines. |

## Reusable kit (`gw-kit`) — built before any policy

Each item is used by at least two features, which is why it is shared. The kit is grouped
into folders by job (`crates/gw-kit/src/<group>/`); every public name is importable from the
crate root.

| Group | Kit module | Used by |
|---|---|---|
| `config` | `ElementReader` (required/optional text, bool, int, duration, template) | every policy, endpoints, target servers |
| `config` | `RefOrValue<T>` — the `<X ref="var">default</X>` idiom | Quota, SpikeArrest, caches, JWT, KVM, ServiceCallout |
| `config` | `render_strict`, `render_checked` — templates whose variables must resolve | AssignMessage, RaiseFault, ServiceCallout, ExtractVariables |
| `config` | `inner_content` — a `<Payload>` as it was written (from `Element::raw`, entities decoded; text or rebuilt XML when there is no raw content) | AssignMessage, RaiseFault, ServiceCallout request |
| `message` | `MessageMutator` — Add / Set / Copy / Remove of headers, query, form, payload, status, verb | AssignMessage, RaiseFault, ServiceCallout request, fault responses |
| `message` | `MessageRef` — resolve `request`, `response`, `message` or a named custom message | ExtractVariables, threat protection, transforms, JavaScript |
| `message` | `set_variable` (`MessageReach`) — write a flow variable so that message names change the message | AssignMessage, JavaScript, BasicAuthentication |
| `message` | `PatternExtractor` — `{name}` capture patterns; `JsonPath`; `form`; `ConversionIo` | ExtractVariables, path matching, JSONToXML, XMLToJSON |
| `faults` | `FaultSpec` and `fault_catalog!` — name, error code, status, message per fault | every policy |
| `traffic` | `RateWindow` + `CounterStore` | SpikeArrest, Quota, ResetQuota |
| `traffic` | `CacheKeyBuilder` + `CacheStore` | ResponseCache, PopulateCache, LookupCache, InvalidateCache |
| `crypto` | `CredentialSource` — read a key or token from header, query or variable | VerifyAPIKey, OAuthV2, BasicAuthentication, JWT |
| `crypto` | `JwtCodec`; `jwe` (`encrypt`, `decrypt`, `header`, `JweKey`, `PemKey`): encrypted JWTs on josekit's RustCrypto backends | VerifyJWT, GenerateJWT, DecodeJWT, OAuthV2 |
| `time` | `civil_time`, `parse_http_date`, `JavaDateFormat`, `TimeZone` | Quota, caches, JWT, JavaScript `crypto.dateFormat`, MessageLogging |
| `xml` | `XPath`, `XmlDoc` — XPath 1.0 over `roxmltree`, with declared namespace prefixes (what is and is not supported: `gw-kit/src/xml/xpath/mod.rs`) | ExtractVariables, RegularExpressionProtection |

Outbound HTTP goes through the `HttpClient` port in `gw-core`, not a kit module. The records
several crates share (consumer records, keystores, target servers), `SslInfo` (`<SSLInfo>`,
used by targets and ServiceCallout) and `kvm_cache` (the KVM read cache keys the policy, the
management API and the gateway's change feed agree on) are in `gw-domain`, not the kit.
`gw-testkit` (dev only) holds the mock backend, test CA, fake clock and in-memory services
every crate's tests use.

## Crate layout

Dependencies point one way only, top to bottom:

```
gw-core      values, Element, Fault, message + context types (RequestInfo,
             read-only variables), ports (traits)
gw-expr      conditions, templates, path/glob patterns           -> core
gw-bundle    typed bundle model, XML/YAML loaders, validation    -> core, expr
gw-domain    shared records: consumers, tokens, keystores,
             references, TLS stores, target servers; their cache,
             the KVM read cache keys, SslInfo                    -> core, expr
gw-store     memory, file and Redis adapters for the ports       -> core
gw-kit       the reusable building blocks above, by group        -> core, expr
gw-policies  one file per policy, built from kit pieces          -> core, expr, domain, kit, store
gw-runtime   listener, router, StepRunner, targets, observers    -> core, expr, bundle, domain
gw-control   control-plane records, StoreLoader, VersionCheck    -> core, bundle, runtime
gw-mgmt      management REST API                                 -> core, bundle, domain,
                                                                    control, runtime
gateway      binary: wiring (registry, adapters, config, hooks)  -> all of the above
gw-testkit   shared test helpers (dev-dependency)                -> core, store
gw-bdd       Cucumber harness and step library (dev-dependency)  -> gateway and below
```

The runtime does not depend on gw-kit; the CORS headers reach it as a response finalizer
the security policies register in the registry (`PolicyRegistry::on_response`).

`gw-policies` never depends on `gw-runtime`: policies see only the `Policy` trait and the
context from `gw-core`. That is what makes them testable alone and safe to write in parallel.

## Scaling: several instances that agree

The first plan kept API keys, products and deployments in local files, so a second instance would
not see a key created or a proxy deployed on the first. This section closes that gap.

**Shape: a control plane and a data plane, as in Apigee.**

```
management API  --writes-->  EntityStore + BlobStore  --ChangeFeed-->  every gateway instance
(control plane)              (system of record)                        (data plane, in-memory snapshot)
```

- **Writes** go through the management API into the `EntityStore` (records) and the `BlobStore`
  (bundle archives). Each write carries the version the writer expects (`Expected::Absent`,
  `Expected::Version(n)`), so two management instances cannot silently overwrite each other.
- **Reads on the request path never touch the store.** Each gateway instance holds an immutable
  in-memory snapshot and serves every request from it.
- **Propagation** is the `ChangeFeed`. Every instance subscribes; on a change it reloads only the
  affected record and swaps a new snapshot in atomically. A `Resync` event (sent after a reconnect
  or when a subscriber falls behind) makes the instance reload everything, so a missed message
  cannot leave an instance stale for good.
- **Start-up:** an instance loads the full snapshot before it accepts traffic, and reports ready
  only then, so a load balancer never routes to a half-configured instance.

**Adapters, chosen by configuration at start-up (strategy behind the ports):**

| Port | Single instance | Several instances |
|---|---|---|
| `EntityStore`, `BlobStore` | JSON files in the data directory | Redis |
| `ChangeFeed` | in-process channel | Redis pub/sub, plus a periodic version check as a safety net |
| `CounterStore`, `CacheStore` | memory | Redis |

Redis is used for the shared case because it is the one optional service already chosen; it must
run with persistence switched on, since it then holds the API keys. A PostgreSQL adapter can be
added later behind the same traits without touching the runtime, the policies or the management
API.

**State that stays per instance on purpose:** load-balancer failure counts and health checks
(each instance judges the backends it can reach) and SpikeArrest smoothing (as in Apigee).

**Code:** the ports are in `crates/gw-core/src/ports/` (built): `EntityStore`, `BlobStore`,
`ChangeFeed`, `CounterStore`, `CacheStore`, `Clock`. Adapters go in `gw-store` in step 4; the
snapshot builder and the feed subscriber go in `gw-runtime`.

## Apigee build and deploy compatibility

Reading of the requirement: what an existing Apigee build produces and deploys must work against
this gateway without being rewritten. Three parts:

1. **Bundle archives.** A zip with `apiproxy/` or `sharedflowbundle/` at its root, as produced by
   the Apigee Maven deploy plugin or `apigeecli`, is accepted as it is, both by the CLI and by the
   import API. `BundleSource` (directory, zip) covers this in step 3.
2. **Management API shape.** Import and deploy use Apigee's paths and parameters:
   `POST /v1/organizations/{org}/apis?action=import&name={name}` with the zip as the body,
   `POST /v1/organizations/{org}/environments/{env}/apis/{api}/revisions/{rev}/deployments`,
   `DELETE` on the same path to undeploy, and the same for `sharedflows`. Tooling that can be
   pointed at a different API host can then deploy here; for tooling that cannot,
   `rust-gateway deploy` does the same calls.
3. **Environment configuration files.** The JSON files Apigee build tooling keeps beside the
   proxies (target servers, KVMs, caches, flow hooks, references per environment; API products,
   developers and developer apps per organization) are loaded by `rust-gateway apply <dir>` and
   written through the same `EntityStore`. Per-environment token replacement at package time
   (the deploy plugin's `config.json`) is applied by the same command.

Not yet verified against the tools themselves: the exact file names and directory layout of the
configuration files, and the request format each tool sends on import. Those are checked against
the tools' documentation and a real build when step 3 and the management API are written, and
this section is corrected if they differ.

## Order of work

**Step 0 – Design video** (details below). Made first, from this plan, so the design is agreed
before code is written.

**Step 1 – Core and expressions.** Split `gw-model` into `gw-core` and `gw-expr`.
`condition.rs` becomes `condition/{lexer,parser,ast,eval,compare}.rs`; patterns move to
`pattern/{glob,path}.rs`; `template.rs` becomes `template/{parse,render}.rs` plus
`functions/{string,hash,encode,random}.rs` behind a small function registry. Existing tests move
to `tests/`. Add the size check script and clippy settings.

**Step 2 – Ports and contracts.** In `gw-core`: `Policy` trait, `MessageContext`, `Message`,
`Fault`, `VariableProvider`, `FlowObserver`, and the port traits. No implementations yet. This is
the interface every later piece builds against.

**Step 3 – Bundle.** `gw-bundle`: `ElementSource` (XML, YAML), `BundleSource` (directory, zip),
typed model (one file per type: proxy endpoint, target endpoint, flow, step, fault rule, route
rule, policy definition), validation rules, `validate` and `convert` commands.

**Step 4 – Kit, stores, testkit.** Everything in the kit table, the memory and file adapters, and
`gw-testkit`. Each kit module ships with its own tests.

**Step 5 onward – Features, as already approved,** now assembled from the kit: runtime core,
targets, policies, shared flows and flow hooks, management API, operations. Steps 5+ are where
parallel sessions become safe, because the contracts from step 2 are fixed.

A feature may not start until the kit pieces it needs exist. If a feature needs something new
that a second feature will also need, it goes into the kit first.

## The design video

- **Form:** an animated walkthrough of about two to three minutes, with on-screen captions and no
  voice-over (there is no speech tool in this environment). Delivered two ways: as an MP4 file
  (rendered here with headless Chromium and `ffmpeg`, both installed) and as an animated page
  linked from the existing design canvas.
- **Scenes:**
  1. What the gateway is: client, gateway, backends.
  2. The crate layers and the one-way dependency rule.
  3. Loading a bundle: XML or YAML → `Element` → typed model → validation → deployment snapshot.
  4. One request, step by step through the pipeline, with the flow order lighting up in turn.
  5. Anatomy of a policy: registry → factory → `ElementReader` → kit pieces → `execute`.
  6. What happens on a fault: the two FaultRule directions and the default rule.
  7. Ports and adapters: memory today, Redis by swapping one adapter.
  8. Adding a new policy: one file, one register line.
- **Honesty note in the video:** scenes describe the planned design; parts already built
  (conditions, templates) are marked as built.
- The video is regenerated at the end of the build so it matches the final code.

## Verification

- `cargo test --workspace`, `cargo clippy --workspace -- -D warnings`, `cargo fmt --check`.
- `scripts/check-sizes.sh` reports no file over 200 lines and no function over 40.
- A dependency check (`cargo tree` per crate) confirms `gw-policies` does not depend on
  `gw-runtime` and nothing depends upward.
- After step 1 the 11 existing tests still pass unchanged in their new location.
- Kit modules: each has tests using `gw-testkit` fakes only, with no network.
- Video: the MP4 plays end to end; I check the frames of each scene before sending it.
- Feature-phase verification stays as approved earlier (integration tests against a mock
  backend, management API tests, manual `curl` check).
