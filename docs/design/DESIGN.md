# Design

An API gateway in Rust that runs Apigee bundles (XML, or the YAML equivalent) unchanged, with
Apigee's management API, embedded JavaScript, and memory, file or Redis storage. This page
describes the design as it is in the code. What works and what is missing is in
[STATUS.md](STATUS.md); how to find your way around is in [TOUR.md](TOUR.md); the plan it was
first built from is in [HISTORY.md](HISTORY.md).

## Rules every file follows

- **Size:** at most 200 lines per source file and 40 per function, checked by
  `scripts/check-sizes.sh` (part of `scripts/check-all.sh`); clippy's `too_many_lines` and
  `cognitive_complexity` are set to deny in the workspace.
  Tests live in the crate's `tests/` directory or a sibling `tests.rs`.
- **One concept per module.** A policy is one module: a file, or a directory when it is large
  (OAuthV2, JWT and JavaScript are directories). A type that outgrows one file gets a module
  directory, and every `impl` of it lives there. A directory over about 12 files gets
  subfolders by concept.
- **Shared before second use.** Code two modules need goes into `gw-kit` (building blocks) or
  `gw-domain` (records). The duplicates still left are listed in PLAN.md.

## Patterns and where they are used

| Pattern | Where | What it buys |
|---|---|---|
| **Ports and adapters** | Traits in `gw-core::ports`: `EntityStore`, `BlobStore`, `ChangeFeed`, `CounterStore` (with the window log), `CacheStore`, `TokenStore`, `Clock`, `HttpClient`, `FlowInvoker`. Adapters in `gw-store` (memory, file, Redis) and in the gateway (hyper). | The runtime and the policies name no concrete store; tests use fakes; Redis is a configuration switch. |
| **Registry and factory** | `PolicyRegistry` maps a policy kind to a `PolicyFactory` (`fn(&PolicyDef)`) or a deployed factory that also receives the `DeployContext` (organization, environment, proxy, the bundle's other policies). Policies also register response finalizers (`on_response`; the CORS headers). | A new policy is a module, a `register` line, a `supported/` entry, its scenarios and its CONFORMANCE.md rows. |
| **Strategy** | `Balancer` (round robin, weighted, least connections), `HealthProbe` (TCP, HTTP), `ElementSource` (XML, YAML), `BundleSource` (directory, zip), `WindowKind` (calendar, rolling, flexi). | Each variant is a small file behind one trait or enum. |
| **Pipeline** | One `StepRunner` executes a list of compiled steps. | The same code runs proxy and target flows, fault rules, shared flows and flow hooks. |
| **Observer** | `FlowObserver` receives request, step, flow, target and fault events. | Metrics, access log, analytics log and debug trace are observers; the engine has no logging code. |
| **Rule objects** | `ValidationRule`, one rule per file, run over a loaded bundle. | Validation grows by adding files. |
| **Immutable snapshot, atomic swap** | A deployment is an `Arc` snapshot swapped with `arc-swap`; a change rebuilds only what it touched (`Rebuild`). | Hot deploys with no lock on the request path. |
| **Typed reader** | `ElementReader` turns an `Element` into typed fields with uniform errors (file, element path, reason). | Every policy parses its configuration the same way. |

Variables: `MessageContext` resolves Apigee's built-in names (`request.*`, `response.*`,
`system.*`, `apiproxy.*`, ...) in one match (`gw-core/src/context_variables.rs`), from the
messages and from `RequestInfo`, which only the runtime sets. Read-only names cannot be
written by a bundle (`gw-core/src/read_only.rs`).

## The kit (`gw-kit`)

Building blocks used by at least two features, in folders by job; every public name is
importable from the crate root.

| Group | Pieces | Used by |
|---|---|---|
| `config` | `ElementReader`; `RefOrValue<T>` (`<X ref="var">default</X>`); `render_strict`, `render_checked`; `inner_content` | every policy, endpoints, target servers |
| `message` | `MessageMutator` (Add / Set / Copy / Remove); `MessageRef`; `set_variable`, `try_set_variable`; `PatternExtractor`; `JsonPath` (over `serde_json_path`); `form`; `ConversionIo` | AssignMessage, RaiseFault, ServiceCallout, ExtractVariables, JavaScript, threat protection, transforms |
| `faults` | `FaultSpec`, `fault_catalog!` (with the `.failed` family), `Refusal` | every policy |
| `traffic` | `RateWindow`, `CacheKeyBuilder` | Quota, SpikeArrest, ResetQuota, the cache policies |
| `crypto` | `CredentialSource`; `JwtCodec`; `jwe` (encrypted JWTs on josekit's RustCrypto backends) | VerifyAPIKey, OAuthV2, BasicAuthentication, the JWT policies |
| `time` | `civil_time`, `parse_http_date`, `JavaDateFormat`, `TimeZone` | Quota, caches, JWT, JavaScript, MessageLogging |
| `xml` | `XPath`, `XmlDoc` (XPath 1.0 over `roxmltree`) | ExtractVariables, RegularExpressionProtection |

Records several crates share (developers, apps, products, keys, tokens, keystores,
references, target servers, control-plane records, the KVM record), `SslInfo`, the consumer
cache and the typed repository (`repo`) are in `gw-domain`. `gw-testkit` (dev only) holds the
mock backend, test CA, fake clock and in-memory services.

## Crates

Dependencies point one way, top to bottom (normal dependencies; tests may use more):

```
gw-core      values, Element, Message, MessageContext, RequestInfo, Fault,
             Policy, PolicyRegistry, DeployContext, LocalState, ports
gw-expr      conditions, templates, path and glob patterns       -> core
gw-bundle    bundle model, XML/YAML loaders, validation, zip      -> core, expr
gw-domain    shared records, repository, consumer cache, SslInfo,  -> core, expr
             load-balancing algorithms
gw-store     memory, file and Redis adapters for the ports        -> core
gw-kit       building blocks, by group                            -> core, expr
gw-policies  the policies                                         -> core, expr, domain, kit
gw-runtime   listener, router, StepRunner, targets, observers     -> core, expr, bundle, domain
gw-control   StoreLoader, BuildCheck, VersionCheck                -> core, bundle, domain, runtime
gw-mgmt      management REST API                                  -> core, bundle, domain,
                                                                     control, runtime
gateway      the binary and its wiring; the scenarios             -> all of the above
gw-testkit   test helpers (dev only)                              -> core, store
gw-bdd       Cucumber harness and step library (dev only)         -> gateway and below
```

`gw-policies` does not depend on `gw-runtime` or `gw-store`: policies see the `Policy` trait,
the context and the ports, which is what makes them testable alone. The runtime does not
depend on `gw-kit`.

## Several instances that agree

A control plane and a data plane, as in Apigee:

```
management API  --writes-->  EntityStore + BlobStore  --ChangeFeed-->  every gateway instance
(control plane)              (system of record)                        (data plane, in-memory snapshot)
```

- Writes go through the management API into the `EntityStore` (records) and the `BlobStore`
  (bundle archives), each with the version the writer expects (`Expected::Absent`,
  `Expected::Version(n)`), so two writers cannot silently overwrite each other.
- The request path reads the in-memory snapshot, not the store (consumer records go through
  a per-instance cache; tokens through the `TokenStore`, which is not on the feed).
- Every instance follows the `ChangeFeed`; a change reloads only the record it names and
  swaps a new snapshot in. A `Resync` reloads everything, and `VersionCheck` compares record
  versions periodically to catch a change the feed lost.
- An instance loads its full snapshot before it accepts traffic.

| Port | One instance | Several instances |
|---|---|---|
| `EntityStore`, `BlobStore`, `TokenStore` | memory or JSON files | Redis |
| `ChangeFeed` | in-process channel (and a directory scan for the file store) | Redis pub/sub plus the version check |
| `CounterStore`, `CacheStore` | memory | Redis |

Redis must run with persistence, since it holds the API keys. Per-instance state on purpose:
load-balancer failure counts, health checks and SpikeArrest smoothing (`LocalState`).

## Apigee build and deploy compatibility

- **Bundles:** a zip with `apiproxy/` or `sharedflowbundle/` at its root, as the Maven deploy
  plugin or `apigeecli` produces it, is accepted as it is by the CLI and by the import API.
- **Management API:** Apigee's paths and parameters (import, revisions, deploy, undeploy,
  for proxies and shared flows), so tooling that can point at another host deploys here;
  `rust-gateway deploy` makes the same calls for tooling that cannot.
- **Environment configuration:** `rust-gateway apply <dir>` loads the config plugin's JSON
  files (target servers, KVMs, caches, flow hooks, references, keystores; API products,
  developers and apps) through the same store.

## Verification

- `./scripts/check-all.sh`: every test and scenario, `cargo fmt --check` and the size rules.
- Expected values in scenarios come from Apigee's documentation, cited per scenario, or are
  tagged `@assumed` with the reason ([BDD.md](BDD.md)).
