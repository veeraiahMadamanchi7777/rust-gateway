# Migration kits: Kong, MuleSoft and AWS API Gateway

A plan for moving configuration from three other gateways onto this one. It follows
[PLAN.md](PLAN.md)'s form: phases that one session can run, each with a prompt.

**Where it stands.** K0, the shared core, is built (crate `gw-import`, command
`rust-gateway import`), with the generic form and a first slice of K1a for Kong: services,
routes, upstreams, consumers and their key-auth keys, and the `cors`, `key-auth` and
`rate-limiting` jumps (`pre-function` and `post-function` copy their Lua into the report).
Scenarios: `crates/gateway/tests/features/import_*.feature`, all Kong ones `@assumed`
because docs.konghq.com was not reachable from the build environment; re-check them
against the Kong documentation. A realistic export is in `compat/kong/`. See "Writing a
jump" below before adding a plugin.

## The idea

This gateway has one input: an Apigee bundle plus the Apigee Maven config plugin's files
([MIGRATION.md](MIGRATION.md)). The kits do not add a second input. Each kit **translates
the other gateway's export into that input**, and the existing commands do the rest:

```
Kong / MuleSoft / AWS export
        |  rust-gateway import <kind> <export> --out <dir>
        v
<dir>/<proxy>/apiproxy/...          one Apigee bundle per API
<dir>/config/org/*.json             API products, developers, apps and keys
<dir>/config/env/<env>/*.json       target servers, KVMs, keystores, references
<dir>/REPORT.md                     what was translated, approximated, or left out
        |  migrate-check, apply, deploy     (exist today)
        v
running gateway
```

So the runtime, the policies and the scenarios stay Apigee-shaped, the translated bundles
can be read and edited by anyone who knows Apigee, and the same output could be deployed
to Apigee itself.

## Rules for every kit

1. **Nothing is silently dropped.** Every object in the export ends in exactly one of
   three lists in `REPORT.md`, by the same rule as `migrate-check`:
   - **translated**: the generated policy does what the source did;
   - **approximated**: it deploys and the difference is stated (for example Kong's
     sliding window became a Quota `rollingwindow`);
   - **not translated**: named, with the reason and what to do by hand. `import` exits 1
     when this list is not empty.
2. **The export is the input and is never edited.** A real export that fails to parse is a
   bug in the kit. Each kit keeps realistic exports under `compat/<kind>/`, like the
   Apigee bundles in `compat/`.
3. **Behaviour is pinned by scenarios** ([BDD.md](BDD.md)). A scenario gives a source
   snippet, imports it, deploys the result and calls it. Expected values come from the
   source gateway's documentation, cited above the scenario (`# Kong: ...`, `# AWS: ...`,
   `# MuleSoft: ...`), or the scenario is tagged `@assumed` with the reason.
4. **Code that cannot be translated stays the customer's.** Lua, DataWeave, VTL and Lambda
   code are never machine-translated. Trivial cases with an exact Apigee equivalent are
   recognised; everything else is copied into the report with the flow it belongs to.
5. **Secrets.** Credentials found in an export (API keys, consumer secrets, basic-auth
   passwords) go only into the config files `apply` reads, never into bundles or the
   report. The report counts them.
6. The standing rules still hold: scenario first, no `.rs` file over 200 lines, no function
   over 40, nothing existing weakened.

## Where the code goes

| Piece | Where | Notes |
|---|---|---|
| The neutral model: `Api`, `Route`, `Upstream`, `Plugin`, `Consumer`, `Credential`, `Plan` | new crate `gw-import` | Depends only on `gw-bundle` (to write bundles) and `serde`. No runtime dependency. |
| One reader per source | `gw-import/src/{kong,mulesoft,aws}/` | Export to neutral model. One file per plugin or policy family. |
| One writer | `gw-import/src/emit/` | Neutral model to bundle directories, config files and the report. Shared by all three. |
| The command | `crates/gateway/src/import/` | `rust-gateway import kong|mulesoft|aws <path> --out <dir> [--env <name>]`. |
| The seed | `tools/migration/migrate.py` | Handles one plain Kong 3.0 service, one Flex `ApiInstance`, and a generic form. The Kong and generic cases are now scenarios (`import_kong_routing.feature`, `import_generic.feature`); the Flex `ApiInstance` and the Apigee zip pass-through are not, so the script stays until K3a. |

The reader-and-writer split keeps the three kits from each inventing its own Apigee XML:
a rate limit is written one way whichever gateway it came from.

## What the gateway itself still needs

The kits will hit features this gateway does not have. Each is gateway work, done
scenario-first from Apigee's documentation where Apigee has the feature:

| # | Gap | Needed by | Kind |
|---|---|---|---|
| G1 | `OASValidation` policy (request validation against an OpenAPI document) | AWS request validators, Mule APIkit validation, Kong `request-validator` | Apigee policy, documented. **Done** (`claude/oas-validation`; gaps in STATUS.md) |
| G2 | A credential check for Basic authentication (Apigee's policy only decodes; the usual Apigee pattern is KVM lookup plus RaiseFault) | Kong `basic-auth`, Mule basic auth | emitted as a pattern, no gateway change. **Done for MuleSoft** (`http-basic-authentication`, scenario `import_mulesoft_basic_auth.feature`) |
| G3 | AWS Signature Version 4 on outbound calls | AWS Lambda and AWS service integrations | gateway-only addition (Apigee uses Google authentication instead); needs AWS credentials handling: decide first |
| G4 | Mutual TLS client certificate checks on the listener | Kong `mtls-auth`, AWS mutual TLS custom domains | Apigee has it on environment groups; check what `tls.client.*` variables exist |
| G5 | gRPC, WebSocket and TCP proxying | Kong stream routes, AWS WebSocket APIs | not planned; reported as not translated |

G1 is done: `OASValidation` validates requests and responses against an OpenAPI 3.0 document in `resources/oas` (what it does not check is listed in STATUS.md, Known gaps).

---

## Phase K0: the shared core (done)

1. Crate `gw-import` with the neutral model and the emitter: one API in, one valid bundle
   out (proxy endpoint, base path, conditional flows per route, target endpoint or target
   servers with a load balancer and health monitor).
2. `REPORT.md` and the exit code; the three lists.
3. Config emission: API products, developers, apps with imported key values
   (`consumerKey` / `consumerSecret`, which the management API already accepts), KVMs,
   target servers.
4. `rust-gateway import generic`, covering what `migrate.py generic` does, with scenarios:
   import, `migrate-check` reports supported, deploy, call.

Built as described, with these choices:

- A Kong service becomes one proxy; each distinct route path becomes a proxy endpoint
  (its base path) holding one conditional flow per route, by method and host, followed by
  the routes of shorter paths that are prefixes of it, as Kong's router falls back to
  them. `strip_path` picks a target endpoint that keeps the unstripped part of the path.
  A call no route takes gets Kong's 404.
- Placement by scope: global plugins in the shared flows `global-request` (pre-proxy
  flow hook) and `global-response` (post-proxy); service plugins in the PreFlow and
  PostFlow; route plugins in the route's flow; consumer plugins in every proxy's PreFlow
  with the step condition `developer.app.name = "<consumer>"`. Steps are sorted by stage,
  then by Kong's priority. Known limit: the order holds within a scope only; a route's
  plugin runs after the service's whatever their priorities (a route `cors` after a
  service `key-auth`, for example).
- Consumers: a developer each (address `<name>@consumers.invalid`), one app each with
  every API product (one product per API), keys imported with their values and a random
  consumer secret, which Apigee requires.
- Regular-expression route paths are not translated yet.

## Writing a jump

A **jump** translates one source plugin (or policy, or authorizer) into Apigee policies.
It is one file of a few dozen lines, one registry line and one scenario; the core does
the rest.

```rust
// crates/gw-import/src/kong/jumps/key_auth.rs (abridged)
use crate::prelude::*;

pub fn jump(cfg: &mut Fields, out: &mut Out) -> Result<(), Skip> {
    cfg.defaults(&[("key_in_body", "false"), ("run_on_preflight", "true")]);
    let names = cfg.strings("key_names").unwrap_or(vec!["apikey".into()]);
    let name = names.first().ok_or(Skip::because("key_names is empty"))?;
    if names.len() > 1 {
        out.approximated("only the first of key_names is checked");
    }
    out.policy(Stage::Auth, "VerifyAPIKey", |p| {
        p.child("APIKey").attr("ref", format!("request.header.{name}"));
    });
    Ok(())
}
```

1. **The file**: `crates/gw-import/src/<kit>/jumps/<plugin>.rs` with
   `pub fn jump(cfg: &mut Fields, out: &mut Out) -> Result<(), Skip>`.
2. **The registry line**: `"<plugin>" => <module>,` in that kit's `jumps!` list
   (`jumps/mod.rs`); it declares the module too.
3. **The scenario**: tagged `@jump-<kit>-<plugin>`, citing the source's documentation:
   import, `every imported bundle passes migrate-check`, deploy, call.
   `crates/gw-import/tests/jumps.rs` fails while a registered jump has none.

What the jump uses:

- `Fields` reads the plugin's configuration: `string`, `strings`, `int`, `bool`,
  `object`, `value`. Every field the jump does not read, and that is not null or at a
  value declared with `cfg.defaults(&[("field", "value")])`, is reported as "approximated:
  `field` was not translated". `cfg.covered(&[..])` marks fields deliberately left out
  (metadata, or settings replaced as a whole and reported by the jump). A field of the
  wrong type makes the plugin "not translated".
- `out.policy(stage, kind, |p| ...)` adds a policy. The core names it
  (`<Kind>-<service>[-<route>][-<consumer>]`, made unique), writes the root element and
  `DisplayName`, and places it. `p` is a `Node`: `child(name)`, `path("A/B/C")` (parents
  shared, the last element new), `attr`, `text`. The result gives the policy's `name()`
  and can add a step condition with `.when("...")`.
- `Stage`: `Auth`, `Traffic`, `Request` before the target, `Response`, `Log` after. Never
  say where: the plugin's scope decides that.
- `out.approximated("one sentence")` for each difference; `Err(Skip::because("why"))`
  when the configuration cannot be honoured (nothing the jump added is kept);
  `out.config(Record::..)` for a key value map or an API product.

A jump sees one plugin at a time. Where two plugins interact, the dependency goes through
the stage order and flow variables (`developer.app.name` after `key-auth`), not through
jumps calling each other. A jump never writes XML strings, file names, step lists or
report lines.

## Phase K1: Kong (8 to 12 hours, two sessions)

**Input:** a declarative file from `deck gateway dump` (format 3.0; 1.1 and 2.1 read the
same way), YAML or JSON. Kong Ingress Controller CRDs are a later item.

| Kong | Becomes | Fidelity |
|---|---|---|
| Service + routes (`paths`, `methods`, `hosts`, `strip_path`, `preserve_host`, regex paths) | One proxy per service; base path and conditional flows; `hosts` to environment group hostnames | translated; regex paths approximated to Apigee path patterns where they fit, else reported |
| Upstream + targets, weights, health checks | Target servers, `LoadBalancer` (algorithm and weights), `HealthMonitor` | translated; `consistent-hashing` reported |
| Consumers, `keyauth_credentials` | Developers, apps, keys with the same values | translated |
| `key-auth` | VerifyAPIKey (key location from `key_names`, `hide_credentials` as AssignMessage remove) | translated |
| `rate-limiting`, `rate-limiting-advanced` | SpikeArrest for `second`; Quota for `minute` to `year`; `limit_by` to `Identifier`; `policy: redis` to `Distributed` | approximated (window algorithm differs: state it) |
| `acl` + consumer groups | API products per group; the product check VerifyAPIKey already does | approximated |
| `jwt`, `openid-connect` (token validation only) | VerifyJWT with the consumer's key or the issuer's JWKS | translated; OIDC login flows not translated |
| `oauth2` | OAuthV2 (`GenerateAccessToken`, `VerifyAccessToken`) | approximated; existing tokens are not carried over |
| `basic-auth` | BasicAuthentication decode + KVM lookup + RaiseFault (G2) | approximated |
| `hmac-auth` | HMAC | approximated (signature string format differs: report) |
| `cors` | CORS | translated |
| `ip-restriction` | AccessControl | translated |
| `request-transformer`, `response-transformer` (headers, query, body fields) | AssignMessage | translated; templated values with Lua expressions reported |
| `request-termination` | RaiseFault | translated |
| `request-size-limiting` | Condition on the content length + RaiseFault | translated |
| `proxy-cache` | ResponseCache | approximated (key composition) |
| `correlation-id` | AssignMessage from `messageid` | translated |
| `bot-detection` | RegularExpressionProtection on `User-Agent` | approximated |
| `http-log`, `tcp-log`, `syslog`, `file-log` | MessageLogging | translated for syslog and file; HTTP log as a ServiceCallout without `<Response>` |
| `request-validator` | OASValidation (G1) | after G1 |
| `pre-function`, `post-function`, custom Lua plugins, `serverless-functions` | Not translated: the Lua source is copied into the report beside the flow it ran in | by hand, usually as JavaScript |
| `prometheus`, `datadog`, `zipkin`, `opentelemetry` | Nothing: the gateway's own `/metrics` and logs | reported as replaced |
| gRPC, TCP/stream routes, `websocket-*` | Not translated (G5) | |

Plugin scope matters: Kong plugins attach globally, per service, per route or per
consumer. Global plugins become a shared flow on the pre-proxy flow hook; service plugins
go to the proxy's PreFlow; route plugins to that route's conditional flow; consumer-scoped
plugins become a condition on the verified app. This mapping is the first thing to pin
with scenarios.

- **K1a** (routing and identity): services, routes, upstreams, consumers, `key-auth`,
  `acl`, `cors`, `ip-restriction`, scopes. Done with K0: services, routes (not regex
  paths), upstreams, consumers, `key-auth`, `cors`, `rate-limiting`, scopes. Left:
  `acl`, `ip-restriction`, regex paths, health checks (reported today).
- **K1b** (the rest of the table), in the order the corpus shows them used.

Prompt: `Phase K1a of docs/design/MIGRATION-KITS.md. For each row: a scenario from Kong's
documentation (docs.konghq.com, cited), then the reader. Stop and report any row whose
Apigee equivalent behaves differently in a way the table does not state.`

## Phase K2: AWS API Gateway (8 to 12 hours, two sessions)

**Input:** an OpenAPI export with AWS extensions (`aws apigateway get-export
--export-type oas30 --parameters extensions=integrations,authorizers`, and
`aws apigatewayv2 export-api` for HTTP APIs), plus optional JSON files from
`get-usage-plans`, `get-api-keys --include-values`, `get-stages` and
`get-domain-names`. The kit reads files only; it never calls AWS.

| AWS | Becomes | Fidelity |
|---|---|---|
| Resources and methods | Conditional flows by path and verb; `{proxy+}` to `/**` | translated |
| `HTTP_PROXY` and `HTTP` integrations | Target endpoint; path and query mapping as AssignMessage | translated |
| `MOCK` integration | A flow with no route rule and an AssignMessage response | translated |
| `AWS_PROXY` (Lambda) | With a Lambda function URL or an ALB in front: a normal target that sends the Lambda event shape (AssignMessage builds it). Direct `lambda:Invoke` needs G3 | approximated, or after G3 |
| `AWS` service integrations (SQS, DynamoDB, Step Functions, S3) | Needs G3 | not translated until G3 |
| VTL mapping templates | Passthrough and simple field mappings to AssignMessage / ExtractVariables; anything with logic copied into the report | mostly by hand |
| Request validators and models | OASValidation (G1) from the same OpenAPI document | after G1 |
| API keys + usage plans | Keys imported with their values; one API product per usage plan; `throttle` to SpikeArrest, `quota` to Quota from the product | translated; `burstLimit` approximated (SpikeArrest has no burst) |
| Cognito and JWT authorizers | VerifyJWT against the issuer's JWKS, audience and scopes | translated |
| Lambda authorizers (`TOKEN`, `REQUEST`) | ServiceCallout to the authorizer over HTTP + a condition on its answer; its result cached with PopulateCache / LookupCache for the authorizer's TTL | approximated; the IAM policy document it returns is reduced to allow or deny |
| `AWS_IAM` authorization (SigV4 from the caller) | Not translated | callers must change how they authenticate |
| Resource policies (source IP, VPC) | AccessControl for IP conditions; the rest reported | approximated |
| CORS (HTTP API config, or `OPTIONS` mock methods) | CORS policy | translated |
| Gateway responses | DefaultFaultRule and FaultRules with the same status and body | translated |
| Stages, stage variables | Environments; variables as a property set or KVM | translated |
| Custom domains, base path mappings | Environment group hostnames and base paths | translated |
| Stage caching | ResponseCache with the stage TTL | approximated |
| Binary media types, payload limits | Reported against the gateway's limits | reported |
| WebSocket APIs | Not translated (G5) | |
| WAF, private integrations through VPC links, canary settings | Reported: infrastructure outside the gateway | |

- **K2a** (done: `crates/gw-import/src/aws/`, scenarios `import_aws_*.feature`, worked set
  `compat/aws/`): REST and HTTP API routing, HTTP integrations, mock, keys and usage plans,
  JWT authorizers, CORS, gateway responses, stages.
- **K2b**: Lambda (proxy event shape v1 and v2), Lambda authorizers, simple VTL,
  resource policies, caching.

**K2a as built.** Each method is a conditional flow (`proxy.pathsuffix MatchesPath`, the
verb) with its own target endpoint; an integration URI that is the resource path under a
prefix is the target URL with the path appended, any other is built at call time from the
path parameters (the query string is then not passed on: the gateway has no
`request.querystring`). A REST OPTIONS mock that only sets `Access-Control-Allow-*`
headers becomes the CORS policy. Gateway responses run in the proxy endpoints'
DefaultFaultRule, by the fault that stands for each type; backend errors pass through. A
method whose authorization is not translated is left out of the proxy, so nothing is
served without its check. Keys go to one developer, one app per key; keys in no usage
plan and disabled keys are not imported. Every scenario is `@assumed`: the AWS
documentation was not reachable from the build environment, and the scenarios should be
checked against it.

**Left for K2b**, beyond its list above: request validators (after G1); `aws_proxy` with
a Lambda function URL or ALB in front; VTL beyond pass-through; per-method throttles in
usage plans and stage `methodSettings`; the `client_id` audience of JWT authorizers;
gateway response types with no gateway fault (`WAF_FILTERED`, `INTEGRATION_*`,
`BAD_REQUEST_*`); binary media types; mutual TLS on custom domains (G4); stage variables
used at call time rather than filled in from the exported stage; AWS's 403
`Missing Authentication Token` for a call no method matches, without a gateway response.

Prompt: `Phase K2a of docs/design/MIGRATION-KITS.md. Expected values from
docs.aws.amazon.com/apigateway, cited. The kit reads exported files only.`

## Phase K3: MuleSoft (10 to 16 hours, three sessions)

MuleSoft is two products, and the plan treats them separately.

**K3a: Flex Gateway (declarative YAML: `ApiInstance`, `PolicyBinding`, `Service`).**
The closest to this gateway's model, and where the seed script already starts.

**K3b: API Manager** (APIs, applied policies, contracts, client applications and SLA
tiers, exported as JSON through the Anypoint Platform API or `anypoint-cli-v4`).

| MuleSoft policy | Becomes | Fidelity |
|---|---|---|
| Client ID enforcement | VerifyAPIKey (the client id is the key; client secret check as a second condition) | translated |
| Client applications, contracts, SLA tiers | Developers and apps; one API product per tier with its quota | translated |
| Rate limiting, rate limiting SLA-based | Quota (from the product for SLA-based) | translated |
| Spike control | SpikeArrest | approximated (Mule queues and retries; SpikeArrest rejects: state it) |
| JWT validation | VerifyJWT | translated |
| OAuth 2.0 token enforcement (external provider introspection) | ServiceCallout to the introspection endpoint + cache | approximated |
| Basic authentication (simple, LDAP) | Simple: G2 pattern. LDAP: not translated | |
| IP allowlist, IP blocklist | AccessControl | translated |
| CORS | CORS | translated |
| Header injection, header removal | AssignMessage | translated |
| HTTP caching | ResponseCache | approximated |
| JSON and XML threat protection | JSONThreatProtection, XMLThreatProtection | translated |
| Message logging | MessageLogging | translated; DataWeave expressions in the message reported |
| Schema validation, APIkit router validation from RAML or OAS | OASValidation (G1); RAML converted to OpenAPI first | after G1; RAML features without an OpenAPI equivalent reported |
| Custom policies (Mule XML, or Flex WebAssembly) | Not translated | by hand |

### K3a and K3b: done

`rust-gateway import mulesoft <file or directory> --out <dir>` reads every YAML and JSON
document of the file, or of the directory's `.yaml`, `.yml` and `.json` files, and tells
them apart by shape (code: `crates/gw-import/src/mulesoft/`; scenarios:
`crates/gateway/tests/features/import_mulesoft_*.feature`, tag `@kit-mulesoft`; realistic
input: `compat/mulesoft/`).

- **Flex Gateway, local mode** (`flex/`): `ApiInstance` (the listener path is the base
  path; each service's route rules with `path`, `methods`, `host` and `headers` become
  proxies and routes; `destinationPath` and the captured part follow the service address),
  the `route` and `route-weighted` policies (`flex/route.rs`: MuleSoft's documented way to
  route an instance without `spec.services`; rule paths in every form of the route page's
  table: `/p(/.*)`, `/p/.*`, `(.*)`, `/p()`; route-weighted to Services on one path becomes
  target servers behind a weighted LoadBalancer), `Service` (named by a route's
  `destinationRef`, or by a service's `ref`), `PolicyBinding` and the instance's own
  `policies`, `Extension` (marks a custom policy), `Configuration` (approximated: gateway
  settings). Every Flex proxy waits 15 seconds for its upstream (`io.timeout.millis`), or
  what a `response-timeout` policy says. The model has one upstream per API, so an instance
  becomes one proxy per path prefix and upstream; a binding's rule path splits off the
  proxy for that path, a rule's methods, host or headers becomes a route of it. A directory
  whose files each hold one resource imports as one configuration; a file of bindings and
  services alone is refused with the API instance it needs.
- **API Manager** (`manager/`): the API, `/policies` (`pointcutData` as rules; a template
  outside MuleSoft's group `68ef9520-24e9-4cf2-b2f5-620025690913` is custom; lists of
  `{"value": ...}` objects are read as lists of strings), `/tiers` (one API product per
  tier, quota from its first limit), `/contracts` and the client applications (developer,
  app, and an imported key: client id as the key, client secret as its secret, in
  `config/org/importKeys.json` only). One API per import.
- **Jumps** (`jumps/`): `cors`, `ip-allowlist`, `ip-blocklist`, `header-injection`,
  `header-removal`, `json-threat-protection`, `xml-threat-protection`, `rate-limiting`,
  `spike-control`, `jwt-validation`, `client-id-enforcement`, `message-logging`,
  `rate-limiting-sla-based`, `http-basic-authentication` (the G2 pattern:
  BasicAuthentication, KeyValueMapOperations, RaiseFault; the credentials only in
  `kvms.json`), `http-caching` (ResponseCache, lookup and store). DataWeave is read where
  an expression names one request value (`#[attributes.headers['x']]`, `queryParams`,
  `remoteAddress`, `method`, `requestPath`, `requestUri`, `scheme`, `statusCode`,
  `payload`) or joins such values and quoted texts with `++`; anything else is reported.
  Where MuleSoft documents another status or header than the Apigee policy's fault, a
  DefaultFaultRule step sets it (`jumps/answer.rs`: 400 for the threat protections and a
  missing JWT, `WWW-Authenticate` for client id enforcement).
- **Named and not translated** (`refusals.rs`), each with its documentation page and what
  to do by hand: custom policies and the connected-mode-only policies (AI, MCP, A2A, health
  check), LDAP authentication, token introspection and OpenID Connect enforcement
  (ServiceCallout to the introspection endpoint, RaiseFault, cache), schema validation
  (`spec-validation`: OASValidation by hand, the kit writes no resource files yet), SOAP
  validation, injection protection (MuleSoft does not publish its built-in patterns), the
  DataWeave policies, external authorization and processing, TLS, tracing and stream idle
  timeout.

Differences the report states: spike control refuses at once where MuleSoft queues and
retries; VerifyAPIKey does not check the client secret; VerifyJWT checks one audience and
accepts a token without `exp` or `nbf`, and reads one JWKS URL; message logging goes to the
gateway's standard output (`<Stdout>`, this gateway's own element); `x-ratelimit-reset` is
not sent; a distributed rate limit under 10 seconds is not resized as MuleSoft does, and
one in seconds is counted per node; the IP lists without `ipExpression` read the first
`X-Forwarded-For` address, and the caller's address when there is none; the HTTP cache is
the environment's, not one per replica.

**Checked against MuleSoft's documentation.** The kit was written without MuleSoft's
documentation, then checked against its source (Flex Gateway 1.12 pages, the API Manager
pages) and run against the complete YAML examples extracted from it. Before: of the 31
examples first extracted, 4 imported and 27 were refused (18 fragments with no API
instance, 8 YAML errors of the extraction, 1 other), and `route`, the documented way to
route, was taken for a custom policy. After: the same 31 give 4 imported, 3 of them with nothing
left untranslated (before: 1; 9 objects translated and 2 not, before 6 and 4), the fragments now name the instance they need, and the docs' route example
imports from its three files as one directory; of the 42 complete examples re-extracted
(zero-width characters and the `kubectl` wrapper removed), 21 import and 21 are
fragments or gateway settings only; with the docs' `<your url>` placeholders filled in, the
21 give 42 translated, 10 approximated and 3 not translated objects (route-weighted to
Services the example leaves out), and all 30 bundles pass `migrate-check`. What the docs
corrected: `route` and `route-weighted`, rules on headers, the IP lists' default
(`X-Forwarded-For`, and ranges by octets), CORS's defaults (max age 30, eight methods) and
public resource (a mirror, not a difference), header injection adding rather than
replacing, the threat protections' 400, JWT validation's 400, `jwtExpression` default, JWKS
lists and text keys, message logging's sections (both false by default) and category,
spike control's defaults, rate limiting's resizing and `blockOnUnknownQuota`, the
`WWW-Authenticate` of client id enforcement, Flex's 15-second response timeout. Scenarios:
every MuleSoft scenario now cites the page that states its expectation; those still
`@assumed` say what the docs leave open. **Still unverified:** every API Manager JSON
shape (`/policies` with `policyTemplateId`, `configurationData`, `pointcutData`; `/tiers`;
`/contracts`; the applications) and the export commands above: the API Manager docs
describe the UI and only name `/apimanager/api/v1/organizations/{org}/environments/{env}/
apis/{apiId}/contracts/{contractId}` and `/apiplatform/repository/v2/organizations/{org}/
applications/{applicationId}` (limits.adoc), which agree with the paths used; the
configuration keys of `client-id-enforcement` and `rate-limiting-sla-based` (the docs show
only their UI fields, and say both are connected mode only); `jwtOrigin: customExpression`;
a service address with a path; `spec.services[].ref`; the formats of MuleSoft's answers
(bodies, header value lists). Nothing was compared with a running Flex Gateway (K4).

**Getting the files.** Flex Gateway in local mode: copy the YAML files of
`/etc/mulesoft/flex-gateway/conf.d/custom` (the directory MuleSoft's tutorials use; or of
the directory mounted there in Docker). On Kubernetes, export each resource as its own YAML document (`kubectl get
apiinstances.gateway.mulesoft.com,policybindings.gateway.mulesoft.com -o yaml` gives a
`kind: List`; split its `items` into documents first). API Manager, with a token of a
connected app or a user (`anypoint-cli-v4` can also print these as JSON, but the kit is
written for the raw API's shapes):

```sh
TOKEN=$(curl -s https://anypoint.mulesoft.com/accounts/api/v2/oauth2/token \
  -d grant_type=client_credentials -d client_id=$CLIENT_ID -d client_secret=$CLIENT_SECRET | jq -r .access_token)
API=https://anypoint.mulesoft.com/apimanager/api/v1/organizations/$ORG/environments/$ENV/apis/$API_ID
get() { curl -s -H "Authorization: Bearer $TOKEN" "$1"; }
get $API > api.json
get $API/policies > policies.json
get $API/tiers > tiers.json
get $API/contracts > contracts.json
for app in $(jq -r '.contracts[].applicationId' contracts.json); do
  get https://anypoint.mulesoft.com/apiplatform/repository/v2/organizations/$ORG/applications/$app
done | jq -s '{applications: .}' > applications.json      # holds client secrets: keep it private
rust-gateway import mulesoft . --out out/
```

**Left for K3:** external OAuth 2.0 token enforcement as a generated ServiceCallout
pattern, schema validation as OASValidation (needs jumps to write resource files), a check
of the client secret, the HTTP cache's `invalidationHeader`, bindings to a `Selector`
(automated policies) or several instances, route order between overlapping route
bindings (the emitter orders by path specificity), Kubernetes `kind: List` input, several
API Manager APIs in one import, a comparison against a running Flex Gateway (K4), and K3c
below.

**K3c: Mule applications** (Mule 4 XML flows with DataWeave). This is application code,
not gateway configuration, and most of it cannot be translated mechanically. The kit does
an **inventory**, not a conversion:

- flows that are a plain HTTP listener to an HTTP request (a proxy): translated like K3a;
- everything else (DataWeave transforms, connectors, batch, error handlers, schedulers):
  listed per flow with a suggested home: an Apigee policy where one fits, JavaScript where
  the logic is small, or "stays a service behind the gateway" where it is integration
  logic. The honest answer for many Mule applications is the last one.

Prompt: `Phase K3a of docs/design/MIGRATION-KITS.md. Expected values from
docs.mulesoft.com, cited. Start from the cases tools/migration/migrate.py already handles
and turn each into a scenario.`

## Phase K4: proving it (4 to 6 hours, plus access to the source gateways)

1. **Corpora.** Like `corpus/` for Apigee: public Kong declarative files, AWS OpenAPI
   exports and Flex configurations, with a summary of how much of each is translated,
   approximated and not translated. This orders K1b, K2b and K3b by what real
   configurations use.
2. **Side-by-side tests where the source can run locally.** Kong runs in a container:
   the same requests go to Kong and to this gateway with the imported configuration, and
   status, headers and body are compared. This is the strongest check and is only
   possible for Kong and Flex Gateway. AWS needs a real account; decide whether to pay
   for that.
3. **A cutover guide** in `docs/`: export, import, read the report, fix the "not
   translated" list, apply, deploy, mirror traffic, switch DNS, roll back.

## Order and effort

| Order | Phase | Effort | Why here |
|---|---|---|---|
| 1 | K0 shared core (done) | 4 to 6 h | everything depends on it |
| 2 | G1 OASValidation (done) | 4 to 6 h | all three kits need it |
| 3 | K1a, K1b Kong | 8 to 12 h | declarative input, closest plugin-to-policy match, can be verified side by side |
| 4 | K2a AWS routing, keys, JWT | 4 to 6 h | OpenAPI input, mostly mechanical |
| 5 | K3a Flex Gateway, K3b API Manager (done; see Phase K3) | 6 to 8 h | policy list maps well |
| 6 | K2b AWS Lambda and authorizers; G3 if decided | 4 to 8 h | the hard part of AWS |
| 7 | K3c Mule application inventory | 4 to 6 h | a report, not a converter |
| 8 | K4 corpora, side-by-side, guide | 4 to 6 h | proof |

About 40 to 60 hours of sessions in all; phases 3, 4 and 5 can run in parallel once K0 is
in, since each kit has its own directory.

## Decisions needed before starting

1. **G3, AWS SigV4.** Without it, AWS APIs that invoke Lambda directly or call AWS
   services are not translated, which is most serverless APIs. With it, the gateway holds
   AWS credentials and gains a feature Apigee does not have. Recommended: build it as a
   gateway-only target option, after K2a shows how much it is needed.
2. **Where the kits run.** In the `rust-gateway` binary (`import`), as planned here, or as
   a separate tool. Recommended: in the binary; one thing to install.
3. **Mule applications.** Accept that K3c is an inventory. A team expecting DataWeave to
   be converted automatically should hear this before the work starts.
4. **Side-by-side testing against AWS and Anypoint.** Needs accounts and some spend.

## What the kits will not do

- Translate Lua, DataWeave, VTL beyond trivial mappings, or Lambda code.
- Move live state: issued OAuth tokens, rate-limit counters, cached responses.
- Recreate what sits around a gateway: Kong Konnect or Anypoint dashboards and portals,
  AWS WAF, IAM, VPC links, CloudWatch alarms.
- Guarantee identical behaviour where the report says "approximated". That list is the
  test plan for a migration.
