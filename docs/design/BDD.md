# Behaviour-driven development

A standing rule for every session: **every new behaviour starts as a Gherkin
scenario, written and seen failing before the code.** The scenarios are the
specification; `cargo test --workspace` runs them, and a failing scenario fails
the build.

## The workflow

1. **Scenario first.** Write the behaviour as `Given / When / Then` in a
   `.feature` file, using the steps in the catalogue below.
2. **Take the expected values from Apigee.** Fault names, error codes, statuses,
   variable names and flow order come from the Apigee documentation
   (`docs.cloud.google.com/apigee/docs`), never from the code. Cite the page in a
   comment above the scenario.
3. **See it fail** for the right reason: `cargo test -p <crate> --test bdd`.
4. **Implement** just enough to pass (unit tests in `tests/` still apply for the
   small pieces).
5. **See it pass**, then run the finishing checks: `cargo test --workspace`,
   `cargo fmt --check`, `./scripts/check-sizes.sh`.

A step that has no definition counts as a failure, so a scenario cannot pass by
not running.

## Where expected values come from

Every feature is tested against the Apigee documentation. Each scenario says
where its expected values come from, on the lines directly above it (or above
its `Rule:` or `Feature:` line, which then covers everything inside):

- `# Apigee: <page>#<section>`: the documentation states the behaviour. The page
  is given relative to `docs.cloud.google.com/apigee/docs/api-platform/`, for
  example `# Apigee: reference/policies/quota-policy#errorreference`. Several
  lines are fine. Read the page in the session; do not cite from memory.
- `# Kong: <page>`, `# AWS: <page>`, `# MuleSoft: <page>`: for the import kits
  ([MIGRATION-KITS.md](MIGRATION-KITS.md), rule 3), the source gateway's
  documentation or schema states the behaviour being translated. For Kong, the
  page is a path in Kong's documentation source (`Kong/developer.konghq.com`,
  such as `app/_kong_plugins/cors/index.md`) or in Kong's own code
  (`Kong/kong`, such as `kong/plugins/cors/schema.lua`).
- `@assumed` plus `# Assumed: <one-line reason>`: the documentation does not
  state the expectation. Say what was assumed and why.
- `@gateway-only`: the scenario is about this gateway's own tooling, which has
  no Apigee counterpart (`migrate-check`, deploy-time refusals).

The runner checks this before anything starts: a scenario with none of the three
fails the run and is listed by name (`crates/gw-bdd/src/conformance.rs`).

When a scenario pins a documented behaviour, record it in
[CONFORMANCE.md](CONFORMANCE.md) in the same change.

## Where files go

| What | Where |
|---|---|
| Scenarios | `crates/<crate>/tests/features/<topic>.feature` |
| The runner (once per crate) | `crates/<crate>/tests/bdd.rs` |
| The harness and the step library | `crates/gw-bdd` (dev-only) |
| Apigee-style bundles used as input | `compat/` (see `MIGRATION.md`), `examples/` |

To give a crate scenarios, add to its `Cargo.toml`:

```toml
[[test]]
name = "bdd"
harness = false

[dev-dependencies]
gw-bdd = { path = "../gw-bdd" }
tokio = { version = "1", features = ["rt-multi-thread", "macros"] }
```

and this `tests/bdd.rs`:

```rust
#[tokio::main]
async fn main() {
    gw_bdd::run(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/features")).await;
}
```

A `Scenario Outline` cannot hold XML in a docstring: Cucumber reads `<Element>` as
an outline placeholder. Write such scenarios out one by one.

`crates/gateway/tests/features/` holds the worked examples: `api_key.feature`
and `quota.feature` (converted from the end-to-end tests), `migration.feature`
and `compat.feature`.

## What a scenario runs against

Each scenario gets its own `GatewayWorld` (`crates/gw-bdd/src/world.rs`),
started on first use:

- **The real gateway**, wired by `gateway::Instance` exactly as
  `rust-gateway run` wires it, on random ports, with file stores in a temporary
  directory, organization `acme`, environment `test` (others are created when a
  step names them) in the environment group `default`.
- **A mock backend.** Every call the gateway makes to a real host
  (`https://orders.internal.example.com/...`, as an unchanged Apigee bundle
  names it) is sent to it, so bundles need no edited URL. Calls to a loopback
  address are left alone, so a scenario may run more backends of its own.
- **A clock that stands still.** It starts at the real time and moves only with
  `the clock advances ...`, so quota, spike arrest and expiry scenarios are
  exact. Two requests in one scenario happen in the same instant.
- **Management calls wait.** After a change through the management API or a
  deployment, the step returns only when the gateway serves the change. No
  sleeps, no retries.

`${name}` in step text, tables and docstrings is replaced by values the
scenario has set: `${key}`, `${secret}`, `${basic}` (and `${<app>.key}` ...)
after an app is created, `${backend}`, `${backend.port}`, and anything kept with
`the response JSON at ... is kept as ...`. Apigee's own `{variable}` templates
are left alone.

## Step catalogue

Paths of bundles are relative to the repository root. `VERB` is an HTTP verb.

**Bundles** (`steps/bundles.rs`, `steps/inline.rs`)

- `Given the Apigee bundle "<path>" is deployed to "<env>"` (a directory or zip;
  proxy or shared flow)
- `When I deploy the Apigee bundle "<path>" to "<env>"` (outcome kept, not asserted)
- `When I deploy the Apigee bundle "<path>" to "<env>" with the profile "<name>"` (the
  `config.json` configuration to apply; without it, the one named like the environment)
- `Given the Apigee config directory "<path>" is applied` (as `rust-gateway apply`)
- `Given this policy XML:` + docstring. Also `this Apigee XML:`, `this proxy
  XML:`, `this proxy endpoint XML:`, `this target endpoint XML:`, `this shared
  flow XML:`. The file is placed by its root element.
- `Given the resource file "<jsc/name.js>":` + docstring
- `Given a proxy "<name>" with base path "<path>" that runs "<P1, P2>" on the request`
  (`... and "<P3>" on the response`): a pass-through proxy around inline policies
- `Given a proxy "<name>" with base path "<path>"`: the same pass-through proxy with no policy
- `Given the inline bundle is deployed to "<env>"` / `When I deploy the inline bundle to "<env>"`
- `Given the inline bundle is imported` (`steps/inline_import.rs`): a new revision, not deployed
- `Given the inline bundle is converted to YAML and deployed to "<env>"` (also `... to YAML and
  back to XML and deployed ...`; `steps/convert.rs`): the bundle goes through `rust-gateway convert` first
- `Then the deployment succeeds` / `is refused` / `Then the deployment error mentions "<text>"`

**Consumers** (`steps/consumers.rs`, through the management API)

- `Given an API product "<name>" for the proxy "<proxy>"`
- `Given an API product "<name>" for the proxy "<proxy>" with a quota of <n> per <n> <unit>`
- `Given a developer "<email>"`
- `Given an app "<name>" of developer "<email>" with the API product "<product>"`
  (sets `${key}`, `${secret}`, `${basic}`)
- `Given the key of app "<name>" of developer "<email>" is revoked` / `approved`

**Backend** (`steps/backend.rs`, `steps/backend_received.rs`)

- `Given the backend responds with status <n>`
- `Given the backend responds with the header "<name>" set to "<value>"`
- `Given the backend responds with the headers:` + table
- `Given the backend responds with the body:` + docstring
- `Given the backend responds with status <n> and the body:` + docstring
- `Given the backend is down`
- `Given the backend takes <n> ms to respond`
- `Given the target server "<name>" in "<env>" points at the backend`
- `Then the backend received <n> request(s)`
- `Then the backend received a <VERB> request`
- `Then the backend received a request with path "<path>"`
- `Then the backend received a request with header "<name>" equal to "<value>"`
- `Then the backend received a request without the header "<name>"`
- `Then the backend received a request with query parameter "<name>" equal to "<value>"`
- `Then the backend received a request without the query parameter "<name>"`
- `Then the backend received a request with the body:` + docstring
- `Then the gateway called the URL "<url>"` (as the bundle named it)

**After the response** (`steps/eventually.rs`, `steps/matching.rs`)

- `Then the backend eventually receives <n> request(s)` (waits up to two seconds:
  a call the flow did not wait for)
- `Then the backend received a request with a body matching:` + regex docstring
- `Then the backend received a request with a header "<name>" matching:` + regex docstring

**Syslog** (`steps/syslog.rs`; a syslog server of the scenario, port `${syslog.port}`)

- `Given a syslog server listening on UDP` / `TCP` / `TLS` (TLS: a certificate for
  `localhost` the gateway's syslog client trusts)
- `Given a syslog server listening on TCP that waits <n> ms before reading`
- `Then the syslog server receives the line:` + docstring (waits up to three seconds)
- `Then the syslog server receives a line matching:` + regex docstring
- `Then the syslog server has received <n> line(s)` (now, without waiting)

**Other backends** (`steps/stalled_backend.rs`, `steps/tls_backend.rs`)

- `Given a backend that never accepts connections` (sets `${stalled.backend}`, a
  `host:port` on which a connection attempt hangs: for connect timeouts)
- `Given a TLS backend` (certificate for `localhost` from the scenario's test CA;
  sets `${tls.backend}` = `localhost:<port>` and `${tls.backend.port}`). Also
  `a TLS backend that requires a client certificate`, `a TLS backend whose
  certificate is for "<name>"`, `a TLS backend whose certificate is from an unknown
  CA`, `a TLS backend that accepts TLSv1.2 only`. Once one is started, the
  gateway's `https` calls to a real host go to it (over TLS) instead of the mock
  backend.
- `Given the target server "<name>" in "<env>" points at the TLS backend with sSLInfo:`
  + the `sSLInfo` JSON as Apigee's API takes it
- `Then the TLS backend received <n> request(s)` / `received a request with path "<path>"`
- `Then the TLS backend saw the client certificate "<common name>"` / `saw no client certificate`
- `Then the TLS backend negotiated the protocol "<TLSv1.2>"` / `the cipher "<Java name>"`

**Keystores and references** (`steps/keystores.rs`; written as records, not through
the management API)

- `Given the truststore "<name>" in "<env>" holds the test CA` / `holds another CA`
- `Given the keystore "<name>" in "<env>" holds the certificate "<common name>" under the alias "<alias>"`
  (issued by the test CA; `holds the untrusted certificate ...` for one from another CA)
- `Given the reference "<name>" in "<env>" refers to the keystore "<keystore>"`

**Large bodies** (`steps/big_bodies.rs`)

- `When I send <POST|PUT|PATCH|DELETE> <path> with a body of <n> MB`
- `Given the backend responds with a body of <n> MB`
- `Then the backend received a request with a body of <n> MB`
- `Then the response body has <n> MB`

**Shutdown** (`steps/shutdown.rs`)

- `When the gateway shuts down with a grace period of <n> ms`
- `When I send GET <path> and the gateway shuts down with a grace period of <n> ms while it is in flight`
- `Then the request in flight was cut off`
- `Then the shutdown took less than <n> ms`
- `Then the gateway accepts no new connections`

**Requests** (`steps/requests.rs`)

- `Given the request header "<name>" is "<value>"` (stays for later requests)
- `Given the request body is:` + docstring (stays for later requests)
- `When I send <VERB> <path>`
- `When I send <VERB> <path> with headers:` + table `| name | value |`
- `When I send <VERB> <path> with body:` + docstring
- `When I send <VERB> <path> <n> times`

**Responses** (`steps/responses.rs`)

- `Then the response status is <n>`
- `Then the response statuses were "200, 200, 429"` (every response so far)
- `Then the response header "<name>" is "<value>"` / `is present` / `is absent`
- `Then the response body is:` + docstring / `is "<text>"` / `contains "<text>"`
- `Then the response JSON at "<a.b[0].c>" is "<value>"`
- `Then the response header "<name>" has the values "<a, b>"` and `Then the backend received a
  request with header "<name>" having the values "<a, b>"`: every value, in order
  (`steps/header_values.rs`)
- `Then the fault name is "<QuotaViolation>"` (last part of `fault.detail.errorcode`)
- `Then the fault code is "<policies.ratelimit.QuotaViolation>"`
- `Then the fault string is "<text>"`
- `Then the fault string is:` + docstring (`steps/fault_string_block.rs`): for a string holding both kinds of quotes
- `Given the response JSON at "<path>" is kept as "<name>"` (then `${name}`)

**Management API** (`steps/management.rs`; paths relative to `/v1/organizations/acme`)

- `When I call the management API <VERB> <path>`
- `When I call the management API <VERB> <path> with body:` + JSON docstring
- `Then the management API status is <n>`
- `Then the management API JSON at "<path>" is "<value>"`
- `Given the management API JSON at "<path>" is kept as "<name>"` (then `${name}`;
  `steps/management_keep.rs`)

**Management API forms and certificates** (`steps/mgmt_forms.rs`)

- `Given the certificate "<common name>" from the test CA is kept as "<name>"` (sets `${name.cert}`,
  `${name.key}`); `Given an expired certificate from the test CA is kept as "<name>"`;
  `Given the test CA certificate is kept as "<name>"` (`${name.cert}` only)
- `Given the chain of "<a>" and "<b>" without a newline between them is kept as "<name>"`
- `Given the key of "<name>" encrypted with the password "<password>" is kept as "<other>"`
  (`steps/encrypted_keys.rs`: PKCS #8, PBES2; `${other.key}`, `${other.cert}`)
- `When I call the management API POST <path> with the PKCS #12 file of "<name>" protected by
  "<password>"` (`steps/pkcs12_upload.rs`: `file` and `password` fields)
- `When I call the management API <POST|PUT> <path> with the form:` + table `| field | value |`
  (`multipart/form-data`, each field a file part)
- `When I call the management API <POST|PUT> <path> with the text:` + docstring
- `Then the management API reply text is "<text>"` / `contains "<text>"` (a reply that is not JSON)

**Debug sessions** (`steps/debug_data.rs`; on a `DebugSessionTransaction` reply)

- `Then the debug transaction has an "<point id>" point for "<policy>"`
- `Then the debug transaction ends with a response of status "<n>"`

**A JSON body the backend received** (`steps/backend_json.rs`)

- `Then the backend received a JSON body with "<path>" equal to "<value>"` (a dotted path
  as in `json.rs`; a string without quotes, anything else as JSON: `null`, `["a","b"]`)

**Secrets** (`steps/secrets.rs`; the checks never print what they found)

- `Given the gateway writes its access log beside its analytics records` (before the gateway's
  first use)
- `Then the gateway logged <n> lines` (access log and analytics records together)
- `Then nothing the gateway logged contains "<text>"`
- `Then the response body does not contain "<text>"`
- `Then the debug session "<name>" of "<proxy>" recorded <n> transactions, none containing "<text>"`

**Management API value shapes** (`steps/mgmt_json_checks.rs`)

- `Then the management API JSON at "<path>" is a string of digits` (an `int64` as Google APIs write it)
- `Then the management API JSON at "<path>" is "<other path>" plus <n>`

**Management tokens** (`steps/mgmt_tokens.rs`; calls with a token other than the admin token)

- `When I call the management API <VERB> <path> with the token "<token>"` (`... and body:` + JSON docstring)
- `Then the management API token is kept as "<name>"` (the `token` field of the last reply; then `${name}`)
- `When I deploy the Apigee bundle "<path>" to "<env>" with the token "<token>"`

**A second process** (`steps/second_process.rs`; another gateway on the same data directory)

- `Given a second gateway process on the same data directory`
- `When the second process calls the management API <VERB> <path>` (`... with body:` + JSON
  docstring); returns once the first gateway serves the change
- `When the second process deploys the Apigee bundle "<path>" to "<env>"`

**apply** (`steps/apply.rs`; as `rust-gateway apply`, with the outcome kept)

- `When I apply the Apigee config "<directory or edge.json>"`
- `Given the Apigee config file "<env/test/aliases.json>":` + docstring, then `When I apply the Apigee config files`
  (or `... files with the option "<none|create|update|delete|sync>"`)
- `Then the apply succeeds` / `fails` / `Then the apply error mentions "<text>"`
- `Then apply reports "<a line of what was not applied>"`

**validate and convert** (`steps/cli.rs`; run in-process with the commands' own code)

- `Given the inline bundle file "<path under the bundle root>":` + docstring
- `When I run validate on "<path>"` / `on the inline bundle`
- `Then the validate exit code is <n>`
- `Then validate prints the error "<text>"` / `the warning "<text>"` / `no warning`
- `Given an output directory holding the file "<path>"` / `holding a copy of "<path>"`
- `When I convert "<path>" to <xml|yaml> into the output directory` (`... with --force`)
- `When I convert the output directory to <xml|yaml> into the output directory with --force`
- `Then the conversion is refused` / `Then the conversion error mentions "<text>"`
- `Then the output directory holds "<path>"` / `does not hold "<path>"`

**Reload** (`steps/reload.rs`)

- `Then the gateway has parsed <n> bundle archive(s)` (unzipped and parsed since it started)

**Time** (`steps/time.rs`)

- `Given the clock advances <n> second(s)` (also `minute`, `hour`, `day`)

**Time, finer** (`steps/time_millis.rs`)

- `Given the clock advances <n> millisecond(s)`
- `Given the clock is set to "<yyyy-MM-dd HH:mm:ss>"` (UTC)

**Two gateways** (`steps/cluster.rs`; tag the scenario or feature `@needs-redis`: it
is left out where `redis-server` is not installed)

- `Given two gateways that share one Redis` (first step of the scenario; both share
  the clock and the mock backend, and everything else goes through the first)
- `When I send <VERB> <path> to the second gateway` (`... <n> times`)

**Migration** (`steps/migration.rs`)

- `When I run migrate-check on "<path>"` / `on the inline bundle`
- `Then the migration report lists "<policy name or file>" as "<supported | partially supported | unsupported>"`
- `Then the migration report mentions "<text>"`
- `Then the migrate-check exit code is <n>`

**Import** (`steps/import.rs`, `steps/import_files.rs`; `rust-gateway import` in-process, into a
temporary output directory)

- `Given this Kong export:` + docstring (a decK file, YAML or JSON); also `this generic export:`
- `Given the Kong export "<path in the repository>"` (also `the generic export ...`)
- `When I import it`
- `Then the import report lists "<object>" as "<translated | approximated | not translated>"`
  (the object as the report names it, without backquotes: `plugin cors (global)`)
- `Then the import report mentions "<text>"` / `does not mention "<text>"`
- `Then the import exit code is <n>` / `Then the import fails` (the export could not be read)
- `Then every imported bundle passes migrate-check` (each bundle, exit code 0)
- `Then the imported file "<path under the output directory>" contains "<text>"`
- `Then no imported bundle contains "<text>"` (secrets stay in `config/`)
- `When I deploy the import to "<env>"` (also `Given the import is deployed ...`): the shared
  flows, then `apply` of `config/`, then the proxies
- `Given this MuleSoft export:` + docstring (Flex YAML and API Manager JSON documents,
  separated by `---`); `When I import the MuleSoft export "<file or directory>"` (relative
  to the repository root, such as `compat/mulesoft/flex-local`) (`steps/import_mulesoft.rs`)

**AWS import** (`steps/import_aws.rs`, `steps/jwt_test_key.rs`)

- `Given this AWS export:` + docstring (an OpenAPI 3.0 export, YAML or JSON)
- `Given the AWS file "<name.json>":` + docstring: AWS CLI output beside the export, under
  that file name (which may name the API, plan or domain it belongs to)
- `When I import the AWS export files in "<directory>"` (every `.yaml`, `.yml`, `.json`
  file of a repository directory, such as `compat/aws`)
- `Given the import's Lambda endpoint is "<url>"` (`--lambda-endpoint`; `${backend}` for
  the mock backend)
- `Given a JWT signed with the test key with the claims:` + JSON docstring: RS256, `kid`
  `key-1`; sets `${jwt}`
- `Given the backend responds with the test key set`: the key set of that key, for a JWKS
  URI the gateway fetches from the mock backend

A `Scenario Outline` cannot hold XML in a docstring (`<Name>` is read as a placeholder); write
plain scenarios instead.

A string holding double quotes is written in single quotes:
`'ApiKey realm="orders"'`.

## Adding a step

Most work needs only a new `.feature` file. Add a step only for a genuinely new
capability (a new kind of input or a new thing to observe), and then:

1. Put it in a **new file** in `crates/gw-bdd/src/steps/`, one small file per
   group, and add one `pub mod` line to `steps/mod.rs` (add lines only, so
   parallel branches merge).
2. Write it as a function with `#[given]`, `#[when]` or `#[then]` from
   `cucumber`; Cucumber finds it by itself. A step used after both `Given` and
   `When` carries both attributes. Do not name the function like one of its
   parameters.
3. Keep it generic: values come from the step text, a table or a docstring, and
   go through `world.expand(..)`, `world.docstring(step)` or `world.pairs(step)`.
   State lives in `GatewayWorld`; add a field with a default rather than a global.
4. Add it to the catalogue above in the same change.

Never change the meaning of an existing step: other sessions' scenarios use it.

## Naming

- One feature per file, named for the behaviour: `quota.feature`,
  `spike_arrest.feature`.
- Scenario titles state the outcome: "The call after the last allowed one gets
  the quota violation fault", not "Test quota".
- Inline policies use Apigee's usual names (`Quota-1`, `AM-SetHeaders`,
  `Verify-API-Key-1`) and Apigee's XML exactly as its tooling writes it.

## Known gaps

A scenario for behaviour Apigee has and the gateway lacks, where the gap is
listed in `STATUS.md`, is tagged `@known-gap` plus a tag naming the gap
(`@gap-target-sslinfo`). The runner runs these separately and reports them
without failing the build. The session that closes the gap removes the tags;
it never edits the bundle or weakens the scenario. Do not use `@known-gap` for
new work: new scenarios must pass.

## Running

```sh
cargo test --workspace                 # everything, scenarios included
cargo test -p gateway --test bdd       # one crate's scenarios, with full output
```
