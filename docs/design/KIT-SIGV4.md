# Build brief: AWS Signature Version 4 on outbound calls (G3)

> **Status (2026-12-02).** Steps 1 to 5, 7 and 8 are done (MIGRATION-KITS.md, "G3 as
> built"; STATUS.md). **Step 6 is not done**, and this file stays for it: AWS requires a
> `credentials` role on every HTTP API service integration (all 9 in the corpus have
> one), and this brief decided that a `credentials` role is not translated until STS
> AssumeRole is built. The two decisions cannot both hold. Choose: build AssumeRole
> first, or translate service integrations with the KVM's static keys in place of the
> role (reported as such); then do step 6 and delete this file.

Item G3 of [MIGRATION-KITS.md](MIGRATION-KITS.md), decided: build it. Written to be
handed to one session. When it is done, delete this file and update MIGRATION-KITS.md
and STATUS.md.

## Why, in numbers

Of 189 integrations in 131 real AWS API definitions, 152 (80%) call Lambda or an AWS
service and need a signed request; 111 of them are Lambda proxy integrations
(MIGRATION-KITS.md, "G3 design note"). Without signing, the AWS kit moves only APIs in
front of plain HTTP backends.

## What "done" looks like

```sh
rust-gateway import aws template.yaml --out out/     # Lambda proxy methods now translated
rust-gateway apply out/config ...                    # a KVM with empty credential entries
# the operator puts the AWS keys into that KVM, then:
rust-gateway deploy out/orders --env test ...
curl http://localhost:8080/orders/1                  # the gateway invokes the function, signed
```

and a hand-written bundle can sign any target or ServiceCallout call.

## Part 1: the gateway signs (gateway-only, optional)

Apigee's `<HTTPTargetConnection>` and ServiceCallout already have an `<Authentication>`
element (Google tokens, which this gateway refuses by name). The addition sits beside
Apigee's children of that element, so a bundle without it behaves exactly as today
(MIGRATION.md rule 3):

```xml
<HTTPTargetConnection>
  <URL>https://lambda.eu-west-1.amazonaws.com/2015-03-31/functions/orders/invocations</URL>
  <Authentication>
    <AwsSigV4>
      <Region>eu-west-1</Region>                 <!-- text or ref -->
      <Service>lambda</Service>
      <AccessKeyId ref="private.aws.key_id"/>
      <SecretAccessKey ref="private.aws.secret"/>
      <SessionToken ref="private.aws.token"/>    <!-- optional -->
    </AwsSigV4>
  </Authentication>
</HTTPTargetConnection>
```

Decisions already made:

| Question | Decision | Why |
|---|---|---|
| Where do credentials come from? | Flow variables named by `ref`, which the bundle fills from an **encrypted KVM** with KeyValueMapOperations into `private.` variables: the standard Apigee pattern for secrets. Also `<Credentials source="environment"/>` in place of the three elements: the process's `AWS_ACCESS_KEY_ID`, `AWS_SECRET_ACCESS_KEY`, `AWS_SESSION_TOKEN`, read at each call. | No new secret store; rotation is a KVM write. The environment source suits a container given a role's keys. |
| Instance roles, web identity, `AssumeRole` | **Not in this brief.** A `credentials` role ARN on an integration is reported by the kit. Listed in STATUS.md as a gap. | Each is a signed or metadata call with its own caching and failure modes; build after the static path is proven. |
| Own signer or the `aws-sigv4` crate? | A small signer in `gw-domain` (which targets and ServiceCallout both use, like `SslInfo`) on `sha2` and `hmac`, already dependencies. | About 150 lines; the official crate brings the Smithy runtime. Correctness comes from AWS's own test suite, below. |
| When is it signed? | Last: after the target request flow, the transport headers and the final URL are set, immediately before the client sends. For ServiceCallout, after the request message is built. | The signature covers the final method, path, query, signed headers and body hash. |
| Which headers are signed? | `host`, `x-amz-date`, `x-amz-security-token` when present, `x-amz-content-sha256`, `content-type` when present, and every `x-amz-*` header. | AWS's documented minimum plus what services check. Hop-by-hop headers the client may change are left out. |
| Streamed request bodies | Refuse the deployment when the endpoint has `request.streaming.enabled` and `AwsSigV4`. | The body hash needs the whole body. |
| Retries behind a load balancer | Sign per attempt (the host differs). | |
| Clock | The `Clock` port. | Scenarios use the fake clock; signatures are then exact strings. |
| Secrets in observability | The secret and the session token never appear in the access log, analytics, debug trace, fault text or `REPORT.md`. `private.` variables are already masked in trace: confirm it with a test, do not assume. The `Authorization` header sent to AWS is not a secret but is not logged either. | |
| Failure | A missing or empty credential variable is a runtime fault before any call is made; an unresolvable `ref` at deployment is not an error (variables exist only at runtime). Name the fault in a new catalog entry and say in STATUS.md that it is gateway-only. | |

**Proof of the signer.** AWS publishes a signing test suite; a copy is at
`/tmp/claude-0/-home-user-rust-gateway/abffef99-02ef-522a-8f0e-ad20d3ee6b51/scratchpad/real/aws-c-auth/tests/aws-signing-test-suite/v4/`
(37 cases, each a directory with `request.txt`, `context.json`,
`header-canonical-request.txt`, `header-string-to-sign.txt`, `header-signature.txt`,
`header-signed-request.txt`). It is third-party: do not commit the directory. Write the
cases the signer must pass into a unit test as data (request, credentials, time, expected
canonical request and signature): they are facts about the algorithm, published for this
purpose. Read `context.json` for each case's options (`normalize`, `sign_body`,
`omit_session_token`, ...); pass every case whose options match what this signer does and
list the ones skipped with the reason. The query-string (presigned URL) form is out of
scope.

## Part 2: the AWS kit uses it

1. **Lambda proxy integrations** (`aws_proxy`, 111 of the corpus's 152). Without a
   function-URL mapping, the method now becomes:
   - a target at `https://lambda.<region>.amazonaws.com/2015-03-31/functions/<function>/invocations`
     with `AwsSigV4` (`lambda`, the region from the integration URI), always `POST`;
   - a request step that builds the **Lambda proxy event** from the request: payload format
     1.0 for REST APIs and HTTP APIs that ask for it, 2.0 otherwise. A JavaScript resource
     in the bundle builds it (method, path, resource or route key, path and query
     parameters with their multi-value forms, headers, stage variables, request context,
     body and `isBase64Encoded`); the original verb and path go into the event, not the
     outbound call;
   - a response step that turns the function's result
     (`statusCode`, `headers`, `multiValueHeaders`, `cookies`, `body`, `isBase64Encoded`)
     into the response, answers 502 for a malformed result or an `X-Amz-Function-Error`
     header, and for payload 2.0 accepts a bare string or object as a 200 JSON body;
   - a KVM `aws-credentials` in the config output with the entry names and **no values**,
     and a KeyValueMapOperations step that reads them into `private.` variables;
   - a report line saying which function, which region, that the keys must be put in the
     KVM, and the IAM permission the keys need (`lambda:InvokeFunction` on that function).
   A function-URL mapping, where the user gives one, still wins.
2. **HTTP API service integrations** (`integrationSubtype`, 9 in the corpus): at least
   `SQS-SendMessage`, `EventBridge-PutEvents` and `StepFunctions-StartExecution` /
   `StartSyncExecution`, with `requestParameters` mapped by AssignMessage
   (`$request.body`, `$request.body.<path>`, `$request.header.<h>`, `$request.path.<p>`,
   `$request.querystring.<q>`, `$stageVariables.<v>`, `$context.requestId`, static
   values). Anything outside that list of expressions is reported, not guessed.
3. **Still not translated, said precisely:** `aws` integrations with VTL templates (26
   service integrations and 6 Lambda custom integrations in the corpus); an integration
   `credentials` role ARN (needs `AssumeRole`); Lambda authorizers.

## Steps, in order (one commit each, scenario first)

1. **The signer**, in `gw-domain`: canonical request, string to sign, signing key,
   `Authorization` header; the unit test from AWS's test suite. No gateway wiring yet.
2. **Target endpoints.** Parse `<Authentication><AwsSigV4>` (text or `ref` for each
   value; the environment source), sign in the target send path, the `supported` and
   endpoint tables so `migrate-check` reports it supported, the streaming refusal, the
   missing-credential fault. Scenarios: with the fake clock and fixed keys, the mock
   backend receives an exact `Authorization`, `X-Amz-Date` and `X-Amz-Content-Sha256`;
   a body change changes the signature; a session token is sent and signed; nothing is
   added when the element is absent; a Google `<Authentication>` child is still refused.
3. **ServiceCallout** takes the same element (shared parser and signer).
4. **Secrets do not leak**: a scenario with a debug session, the access log, analytics
   and a forced fault, asserting the secret and session token appear in none.
5. **Kit: Lambda proxy** as in part 2, item 1; payload 1.0, then 2.0. Scenarios deploy the
   import and call it with the mock backend standing in for Lambda's invoke endpoint
   (the kit must let a scenario point the Lambda endpoint at the mock: a
   `--lambda-endpoint` option, also useful for LocalStack), checking the event the backend
   received and the response the client got.
6. **Kit: HTTP API service integrations** as in part 2, item 2.
7. **Rerun the real files.** The harness is at
   `/tmp/claude-0/-home-user-rust-gateway/abffef99-02ef-522a-8f0e-ad20d3ee6b51/scratchpad/awsk/`
   (and `../real/run.py`); copy it, point `GW=` at your build, write output to your own
   directory. Baseline now: 131 files, 130 imported, 29 translated, 24 approximated, 307
   not translated, 9 bundles. Report before and after, and how many of the corpus's 111
   Lambda proxy integrations now translate; every emitted bundle must pass `migrate-check`.
8. **Docs**: MIGRATION-KITS.md (G3 done, the table rows, the tested paragraph), STATUS.md
   (the gateway-only element, what is not built: roles, AssumeRole, presigned URLs),
   CONFORMANCE.md, README, TOUR.md if a new module directory appears; delete this file.

## Rules

- [BDD.md](BDD.md): scenario first, seen failing for the right reason. The signing
  algorithm's expected values come from AWS's test suite (cite it in the unit test). The
  gateway element is this gateway's own: tag its scenarios `@gateway-only`. AWS runtime
  behaviour (the event shapes, the function result, error headers) is not verifiable here:
  `@assumed` with the reason, and say in the report exactly which shapes were written
  from memory. AWS SAM's own files under
  `.../scratchpad/real/aws__serverless-application-model/` may hold event examples; use
  them as evidence of form where they do.
- No `.rs` file over 200 lines, no function over 40; `cargo fmt`.
- No existing test or scenario is weakened. Existing AWS scenarios that pin "Lambda needs
  SigV4, not translated" change with the feature: change them and list each.
- Shared crates: `gw-domain` gains the signer; `gw-core` changes only if the client port
  truly needs it (say why). Keep `gw-runtime` free of `gw-kit`, as DESIGN.md requires.
- Never write a real credential anywhere. Test keys are AWS's documented example keys
  (`AKIDEXAMPLE`, `wJalrXUtnFEMI/K7MDENG+bPxRfiCYEXAMPLEKEY`).
- **Nothing in this brief has been or can be run against real AWS from the build
  environment.** Say so plainly in STATUS.md and in the final report; do not write
  "works with AWS Lambda" anywhere. What is proven is: the signature matches AWS's test
  suite, and the gateway sends what the brief describes.
