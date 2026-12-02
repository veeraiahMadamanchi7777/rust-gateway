# rust-gateway

An API gateway in Rust that runs Apigee API proxies as they are. It loads
Apigee bundles (`apiproxy/`, `sharedflowbundle/`, in XML or an equivalent
YAML), runs them with Apigee's flow order, fault rules, target load
balancing, shared flows and flow hooks, and is managed through Apigee's
management REST API paths, so existing build tooling can import and deploy
to it. Configuration lives in files (one instance, or several processes
sharing the directory), or in Redis when several instances share it.

Two rules hold for all work on it: behaviour-driven development
([docs/design/BDD.md](docs/design/BDD.md)) and Apigee bundles working
unchanged ([docs/design/MIGRATION.md](docs/design/MIGRATION.md)).

Design: [docs/design/DESIGN.md](docs/design/DESIGN.md). What is done, what
was verified against Apigee, and the known gaps:
[docs/design/STATUS.md](docs/design/STATUS.md).

## Build

```sh
cargo build --release                       # target/release/rust-gateway
cargo build --release --no-default-features --features redis  # without the JavaScript policy
cargo test --workspace                      # the end-to-end tests use redis-server if installed
./scripts/check-sizes.sh                    # the project's file and function size rules
```

The release profile uses fat LTO and one codegen unit (a slower build, a faster
binary); panics unwind, so a panic fails one request rather than the process.

```sh
docker build -t rust-gateway .              # multi-stage; distroless runtime, about 57 MB
docker run -p 8080:8080 -p 9080:9080 -e GW_ADMIN_TOKEN=change-me rust-gateway
```

The image runs `docker/gateway.yaml`: both listeners on all interfaces, file records
under `/home/nonroot/data`.

## Run

```sh
export GW_ADMIN_TOKEN=change-me
rust-gateway run --config examples/config/gateway.yaml
```

[`examples/config/gateway.yaml`](examples/config/gateway.yaml) sets the
traffic and management listeners (TLS optional), the organization, the
data directory, the stores (`file` for one instance, `redis` for several),
the admin token, the shutdown grace period, and the environments and environment
groups to create at first start. On SIGTERM or SIGINT the gateway stops accepting,
lets requests in flight finish for the grace period, then exits. Every instance loads its deployment from the stores before it
accepts traffic and follows the change feed afterwards: deployments, flow
hooks, target servers and environment groups take effect without a
restart, and API keys, apps and products are read live by the policies.

## Observe

- `GET /metrics` on the management listener (no token): Prometheus counters and
  latency histograms by proxy, policy step and target, fault counts by fault name,
  requests in flight, snapshot reloads and store errors.
- `access_log: true`: one line per request; `analytics_log: true`: one JSON record per
  request with the fields Apigee analytics records (`apiproxy`, `api_product`,
  `developer_app`, `target`, `total_response_time`, ...). Both go to standard output.

## Deploy a bundle

```sh
rust-gateway migrate-check path/to/apigee-bundle    # what in an Apigee bundle is supported
rust-gateway validate examples/weatherapi           # checks the bundle and its policy kinds
rust-gateway deploy examples/weatherapi --env test \
  --url http://127.0.0.1:9080 --org acme            # import a new revision and deploy it
```

`deploy` takes a bundle directory or zip. When a Maven deploy plugin `config.json`
lies beside `apiproxy/` (or is named with `--config`), the configuration called like
the environment (or `--profile`) is applied while the bundle is packaged. The same calls work from any
tool that can be pointed at another API host:

```sh
curl -H "Authorization: Bearer $GW_ADMIN_TOKEN" -F file=@weatherapi.zip \
  "http://127.0.0.1:9080/v1/organizations/acme/apis?action=import&name=weatherapi"
curl -X POST -H "Authorization: Bearer $GW_ADMIN_TOKEN" \
  "http://127.0.0.1:9080/v1/organizations/acme/environments/test/apis/weatherapi/revisions/1/deployments?override=true"
```

A revision is trial-built before it is deployed, so one that cannot run
(a missing target server, a bad policy) is refused with the reason and the
revision in service keeps serving.

Environment and organization configuration in the Apigee Maven config
plugin's multi-file layout (`org/apiProducts.json`, `org/developers.json`,
`org/developerApps.json`, `org/kvms.json`, `env/<env>/targetServers.json`,
`env/<env>/kvms.json`, `env/<env>/flowhooks.json`, `api/<proxy>/kvms.json`)
is loaded with:

```sh
rust-gateway apply examples/config/apigee --url http://127.0.0.1:9080 --org acme
```

Configuration from MuleSoft (Flex Gateway local-mode YAML, API Manager JSON) is
translated into such bundles and config files, with a report of what was translated,
approximated or not translated (exit code 1 when something was not;
`docs/design/MIGRATION-KITS.md`, phase K3):

```sh
rust-gateway import mulesoft compat/mulesoft/flex-local --out out/
```

`apply` also takes the plugin's single-file `edge.json`, and applies keystores, aliases
(PEM files), references, resource files and AppGroups in either form. What it
has no resource for (caches, reports, ...) is listed as not applied.

## Import from another gateway

```sh
rust-gateway import kong kong.yaml --out out/       # a decK dump (deck gateway dump)
rust-gateway import generic apis.yaml --out out/    # name, base_path, upstream
```

writes one Apigee bundle per API (`out/<api>/apiproxy/`), shared flows for global
plugins, the config files `apply` reads (`out/config/`) and `out/REPORT.md`, which lists
every object of the export as translated, approximated (with the difference) or not
translated (with the reason). It exits 1 when anything is not translated. Then:
`migrate-check` each bundle, `deploy` the shared flows, `apply out/config`, `deploy` the
proxies. Key values go to `out/config/org/importKeys.json` only. Kong today: services,
routes, upstreams, consumers with key-auth keys, and the `cors`, `key-auth` and
`rate-limiting` plugins (`docs/design/MIGRATION-KITS.md`).

AWS API Gateway:

```sh
rust-gateway import aws petstore-oas30.yaml stages.json api-keys.json usage-plans.json \
  usage-plan-keys.json domain-names.json base-path-mappings.api.example.com.json --out out/
```

The AWS kit reads files only, never AWS: an OpenAPI 3.0 export with the
`x-amazon-apigateway-*` extensions (REST: `aws apigateway get-export --export-type oas30
--parameters extensions=integrations,authorizers`; HTTP: `aws apigatewayv2 export-api`),
plus optional AWS CLI output (`get-stages`, `get-domain-names`, `get-base-path-mappings`
or `get-api-mappings`, `get-api-keys --include-values`, `get-usage-plans`,
`get-usage-plan-keys`), each recognised by its content. A file of CLI output that belongs to
one API or plan of several is matched by its file name (the API's id or name, the plan's id
or name, the domain). `compat/aws/` is a worked set.

A Lambda proxy integration becomes a call to Lambda's Invoke API, signed with AWS
Signature Version 4 by the gateway's own `<Authentication><AwsSigV4>` element (also
usable in any target endpoint or ServiceCallout). The keys go in the encrypted key value
map `aws-credentials`, which the config output creates with empty entries; until they are
put there, those calls fail. `--lambda-endpoint <url>` points the calls elsewhere
(LocalStack). Nothing of this has been run against AWS: the signer matches AWS's
published signing test suite (`docs/design/MIGRATION-KITS.md`, "G3 as built").

## Management API

Under `/v1/organizations/{org}`, with `Authorization: Bearer <admin token>`:
`apis` and `sharedflows` (import, list, revisions), deployments, `environments`,
`environments/{env}/targetservers`, `envgroups` and their `attachments`,
`environments/{env}/flowhooks/{hook}`, `keyvaluemaps` and their `entries` at
organization, environment and proxy scope, `apiproducts`, `developers`,
`developers/{d}/apps` and their `keys` (create, approve, revoke, products), attributes,
`environments/{env}/keystores` with their `aliases`, `references`, `resourcefiles`,
`caches`, debug sessions, deployment lists, and `appgroups` with their apps and keys.
Errors use Google's `{"error": {"code", "message", "status"}}` shape.

Besides the admin token, an admin can create named tokens with a role under
`gatewaytokens` (`{"name": "ci", "role": "deployer"}`; roles `read-only`, `deployer`,
`admin`). The token is shown once, in the reply.

## Policies

| Category | Policies |
|---|---|
| Traffic | Quota, SpikeArrest, ResponseCache, PopulateCache, LookupCache, InvalidateCache, ResetQuota |
| Security | VerifyAPIKey, OAuthV2, BasicAuthentication, AccessControl, CORS, DecodeJWT, VerifyJWT, GenerateJWT, HMAC, JSONThreatProtection, XMLThreatProtection, RegularExpressionProtection |
| Mediation | AssignMessage, ExtractVariables, RaiseFault, KeyValueMapOperations, AccessEntity, JSONToXML, XMLToJSON |
| Extension | ServiceCallout, FlowCallout, MessageLogging, AssertCondition, JavaScript (QuickJS; feature `javascript`, on by default) |

Known gaps (details in [STATUS.md](docs/design/STATUS.md)):

- OAuthV2 has no authorization code or implicit grant, `InvalidateToken`,
  `ValidateToken` or JWT access tokens. JWT policies handle signed and encrypted
  (JWE) tokens, but do not act on `CriticalHeaders`, `KnownHeaders`, `IgnoreIssuedAt`,
  `MaxLifespan` or a `TimeAllowance` reference.
- XPath (ExtractVariables, RegularExpressionProtection) has no `parent`, `ancestor`,
  `following` or `preceding` axes (as on Apigee) and no `$variable` references.
- AccessEntity has no AppGroup, authorization code, request token, verifier or
  `consumerkey_scope` entities.
- AssignMessage: `PropertySetRef` and `<Set><Authentication>` are refused; `<Version>` is
  kept as a flow variable and does not change the HTTP version sent to the backend.
- ServiceCallout has no Google `<Authentication>` (refused by name).
- MessageLogging has no Cloud Logging (refused by name); Syslog over TLS trusts the
  public web roots and `SSL_CERT_FILE`, not a `<TrustStore>`.
- JavaScript runs on QuickJS, not Rhino: no E4X (`.@attr`, use `['@attr']`), no
  `crypto.wsSecRsaSign` / `wsSecRsaValidate`, and its `<SSLInfo>` is not read.
- Targets: some transport properties (`compression.algorithm`, `supports.http11`, ...)
  are not applied. Without a `TrustStore` a backend must chain to a public CA.

## Layout

```
crates/gw-core      contracts and ports         crates/gw-policies  the policies
crates/gw-expr      conditions, templates       crates/gw-runtime   the request path
crates/gw-bundle    bundles                     crates/gw-control   records, snapshot loader
crates/gw-domain    shared records (keys, apps) crates/gw-mgmt      management API
crates/gw-kit       shared building blocks      crates/gateway      the binary, e2e tests
crates/gw-store     memory, file, Redis         examples/           bundles and config
crates/gw-testkit   test helpers                compat/             Apigee-style bundles
crates/gw-bdd       Cucumber harness and steps
crates/gw-import    import from other gateways
```
