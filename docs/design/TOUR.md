# A tour of the code

Read this first if you are new to the repository. It says how the gateway is put
together, where each thing lives, and which file to open to follow a request, a
deployment or a policy. [DESIGN.md](DESIGN.md) is the design as built ([HISTORY.md](HISTORY.md)
the original plan); [REVIEW.md](REVIEW.md) is a critical second opinion on what was built.

## The idea in five sentences

1. An Apigee bundle (XML or YAML) is loaded into a generic `Element` tree and from there
   into a typed model.
2. A deployment compiles every bundle once into an immutable snapshot: routes, flows and
   ready-to-run policy objects.
3. A request is matched to a proxy in the snapshot and walked through Apigee's flow order
   by one small step runner; each step is a `Policy` that reads and writes a
   `MessageContext`.
4. Everything outside the process (records, counters, caches, the clock, outbound HTTP) is
   reached through traits called ports, so memory, files and Redis are interchangeable.
5. Changes arrive as records in a store; every instance follows a change feed and swaps
   in a new snapshot without stopping traffic.

## The crates, bottom to top

Each crate may only use the ones above it in this list.

| Crate | What it is | Open first |
|---|---|---|
| `gw-core` | The contracts: `Value`, `Element`, `Message`, `MessageContext`, `Fault`, the `Policy` trait, the `PolicyRegistry`, and the ports. No I/O. | `src/lib.rs`, `src/context.rs`, `src/policy.rs`, `src/ports/mod.rs` |
| `gw-expr` | Conditions (`request.verb = "GET"`), message templates (`{request.header.x}`), path patterns. | `src/lib.rs` |
| `gw-bundle` | Reading bundles: XML and YAML to `Element`, the typed model, validation, zip packing, conversion. | `src/model/`, `src/element/` |
| `gw-domain` | The records several crates share: developers, apps, keys, products, OAuth tokens, keystores, target servers, key value maps, the control-plane records (`records/`); `repo`, the one typed read/write helper; the cache of consumer records; `SslInfo`; `sigv4/`, AWS Signature Version 4 and the gateway-only `<AwsSigV4>` element targets and ServiceCallout share. | `src/entities/mod.rs` (its doc comment is the map) |
| `gw-store` | Adapters for the ports: `memory/`, `file/`, `redis/`. | `src/stores.rs` |
| `gw-kit` | Building blocks policies share, in folders by job: `config`, `message`, `faults`, `traffic`, `crypto`, `time`, `xml`. Every name imports from the crate root. | `src/lib.rs`, then `src/config/reader.rs` |
| `gw-policies` | The policies, by family: `traffic/`, `security/`, `mediation/`, `extension/`, `validation/` (OASValidation, with its own OpenAPI schema validator). `supported/` lists what each one reads. | `src/lib.rs` (`register_all`), then one small policy |
| `gw-runtime` | The data plane: listener, router, flow engine, targets, observers, the feed follower. | `src/engine/exchange.rs` |
| `gw-control` | The loader that turns stored records into a deployment spec. | `src/loader/mod.rs` |
| `gw-mgmt` | The management REST API (Apigee's paths), one file per resource, in folders by area (`developer_apps/`, `tls/`, `proxies/`, ...). | `src/resources/mod.rs` |
| `gw-import` | `rust-gateway import`: another gateway's export to Apigee bundles and config files. A reader per source, small jumps per plugin, one emitter. | `src/lib.rs`, then one jump in `src/kong/jumps/` |
| `gateway` | The binary and the wiring: which adapters, which observers, which commands. | `src/instance.rs`, `src/main.rs` |
| `gw-testkit`, `gw-bdd` | Test helpers; the Cucumber harness and step library. | `gw-bdd/src/world.rs` |

## Follow a request

1. `gw-runtime/src/listener/` accepts the connection and turns the HTTP request into a
   `Message` (`convert.rs`).
2. `gw-runtime/src/router/` picks the environment, proxy and proxy endpoint from the host
   and base path, using the current snapshot (`deployment/mod.rs`, an `ArcSwap`).
3. `gw-runtime/src/engine/exchange.rs`, function `pipeline`, is Apigee's flow order in
   twenty lines: pre-proxy hook, request flows, route, target, response flows, post-proxy
   hook. Read this function before anything else in the runtime.
4. Each flow is a list of compiled steps run by `engine/step_runner.rs`: evaluate the
   step's condition, call `Policy::execute(ctx)`, tell the observer.
5. `engine/forward.rs` and `target/` send the request to the backend (load balancing,
   TLS, timeouts, retries).
6. A policy that returns `Err(Fault)` leaves the pipeline; `engine/fault.rs` runs the
   fault rules and builds the error response.
7. After the response is sent, `engine/post_client.rs` runs PostClientFlow and tells the
   observers the request is finished.

`MessageContext` (`gw-core/src/context.rs`) is the one object every step sees: the request,
the response (`response()`, `response_mut()`, `has_response()`: there is none until the
target answers or a policy writes one), named messages, flow variables, and `services()`
for the ports.

## Follow a deployment

1. `rust-gateway deploy` or any Apigee tool calls the management API
   (`gw-mgmt/src/resources/proxies/bundles.rs`, `deployments.rs`), which writes records to the
   `EntityStore` and the bundle zip to the `BlobStore`.
2. Every store write is announced on the `ChangeFeed`.
3. In each instance, `gw-runtime/src/feed.rs` (`FeedSubscriber`) receives the change and
   asks the loader (`gw-control/src/loader/`) to update its `DeploymentSpec`.
4. `gw-runtime/src/deployment/builder/` compiles the spec: for each policy in each
   bundle it asks the `PolicyRegistry` for the factory of that kind and calls it. A
   factory that returns a `ConfigError` refuses the deployment.
5. The new `Deployment` replaces the old one atomically. Requests in flight finish on the
   snapshot they started with.

`gateway/src/instance.rs` is where all of this is wired together at start-up.

## Anatomy of a policy

Open `gw-policies/src/traffic/spike_arrest.rs`; it is one file and shows every part.

- **A factory**: `fn(&PolicyDef) -> Result<Arc<dyn Policy>, ConfigError>`. It reads the
  policy's XML with `gw_kit::ElementReader` (typed fields, uniform errors) and
  `RefOrValue` (the `<X ref="var">default</X>` idiom). It runs once, at deployment.
- **A struct** holding the parsed configuration.
- **`impl Policy`** with `async fn execute(&self, ctx)`: read variables and messages from
  the context, call a port through `ctx.services()`, write variables, or return a fault.
- **Faults** declared as data with `gw_kit::fault_catalog!` (name, code, status, message),
  usually in a `faults.rs` beside the policy.
- **One line** in the family's `register` function, **one entry** in
  `gw-policies/src/supported/` (what the policy reads, for `migrate-check`), and
  **scenarios** in `crates/gateway/tests/features/`.

Larger policies are a directory with the same parts split over files
(`security/oauth_v2/` is one grant or operation per file).

## Where state lives

| State | Port (`gw-core/src/ports/`) | Who uses it |
|---|---|---|
| Records: proxies, deployments, keys, apps, products, keystores, KVMs | `EntityStore`, `BlobStore` | management API, loader, security policies |
| OAuth access tokens, refresh tokens, authorization codes (purged after expiry) | `TokenStore` | OAuth policies, through `gw_domain::entities::tokens` |
| Announcements of record changes | `ChangeFeed` | every instance's feed followers |
| Quota and SpikeArrest counts | `CounterStore` | traffic policies |
| ResponseCache, PopulateCache, KVM read cache | `CacheStore` | cache policies |
| Time | `Clock` | everything, so tests can move time |
| Outbound HTTP | `HttpClient` | targets, ServiceCallout, JavaScript |

Adapters are chosen once at start-up from the `store` section of the configuration
file (`gateway/src/config.rs`, `gw-store/src/stores.rs`); `gateway/src/wiring.rs` holds the
two a test may replace, the clock and the HTTP client.

## Tests

- **Scenarios** (Gherkin, `crates/gateway/tests/features/*.feature`): the behaviour, each
  citing the Apigee page it comes from or tagged `@assumed`. They start a whole gateway in
  process through `gw-bdd`. [BDD.md](BDD.md) explains how to write one.
- **Unit and integration tests**: each crate's `tests/` directory, public interfaces only.
- **End-to-end**: `crates/gateway/tests/e2e/` runs the real binary.
- `./scripts/check-all.sh` runs everything and the size rules.

## Project rules that shape the code

- No source file over 200 lines, no function over 40 (`scripts/check-sizes.sh`). A type
  that outgrows one file gets a module directory, and every `impl` of it lives in that
  directory (`gateway/src/config/`, `gw-runtime/src/deployment/`).
- One policy per module (a file or a directory), not per file: OAuthV2, JWT and JavaScript
  are directories. A directory over about 12 files gets subfolders by concept.
- Scenario first; Apigee's documentation, not the code, is the source of expected values.
- Apigee bundles are never edited to suit the gateway ([MIGRATION.md](MIGRATION.md)).

## Known rough edges

The review's findings (phases R1 to R5 in the plan) are fixed. What is still open, and the
questions for the owner, are in [PLAN.md](PLAN.md); the gaps against Apigee are in
[STATUS.md](STATUS.md) ("Known gaps").
