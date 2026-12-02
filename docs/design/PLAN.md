# Development plan

What is left to do, written so that each item can be handed to one Claude Code session on
a local machine. Phases R1 to R5 (the fixes from the design review, [REVIEW.md](REVIEW.md))
and A to D (the features from [STATUS.md](STATUS.md)) are done; what remains below is
either a question for the owner, an item Apigee's documentation does not settle, or work
that needs a quiet machine.

New to the code? Read [TOUR.md](TOUR.md) first. When an item is finished, delete it from
this file and update STATUS.md.

## Before you start

- **Base.** Branch from `main` once `claude/bold-maxwell-fx6rta` (phases R1 to R5 and A
  to D) is merged into it.
- **Tools.** Rust 1.97 or later, a C compiler (QuickJS, for the JavaScript policy),
  `redis-server` on the `PATH` (the cluster scenarios use it when present), Python 3 for
  `tools/` and `corpus/`.
- **Disk.** A full build of the workspace with tests takes about 20 GB in `target/`.
- **Baseline.** `./scripts/check-all.sh` prints: tests exit 0, 648 unit and integration
  tests, `1530 scenarios (1530 passed)`, `fmt: ok`, `file sizes ok`, `function sizes and
  complexity ok`. It takes about five minutes after the first build. Counts only ever go
  up.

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

## Questions for the owner

Each needs a decision before anyone builds it.

| # | Question | Recommendation |
|---|---|---|
| Q1 | MessageLogging `BufferMessage` and file rotation are Apigee Edge elements; the current Apigee page does not document them. Build them from the Edge documentation, or drop them? | Drop: `migrate-check` reports them. |
| Q2 | MessageLogging Syslog `<SSLInfo>`: `Ciphers`, `Protocols`, `CommonName`, `IgnoreValidationErrors` are read but not applied (reported by `migrate-check`). Build them? | Build if a real bundle in `corpus/` uses them. |
| Q3 | B7: consumer records are not covered by the version check (options below). | Option 3, with option 1 as a stopgap. |
| Q4 | D8: merge `ci/docker-k8s-scaling`, keeping `main`'s Dockerfile and moving the branch's compose, Kubernetes and workflow files to the config path `/etc/rust-gateway/`? | Owner's call. |

B7, options and their cost. Today `VersionCheck` lists 3 organization kinds and 6
environment kinds every 30 s; the consumer records (key index, apps, developers, API
products) are not checked, so a change the feed lost is served from the consumer cache
for up to its TTL (180 s by default). The four feed followers in
`gateway/src/instance.rs` are also still separate (R5.4 made only the single list,
`EntityKind::feeds`).

| Option | Staleness bound | Cost per instance | Change |
|---|---|---|---|
| 1. Shorter consumer-cache TTL (`entity_cache_seconds`, e.g. 30) | the TTL | one store read per key/app/developer/product on every miss: with 30 s about six times today's reads for hot keys | configuration only |
| 2. List the consumer kinds in `VersionCheck` | 30 s | every key, app, developer and product record read every 30 s: 100 000 keys is 100 000 reads per instance per interval | `gw-control` only |
| 3. A change counter per organization and kind, bumped on every write; `VersionCheck` reads four counters and on a difference empties the consumer cache | 30 s | one `INCR` per write; four reads per interval | a new `EntityStore` method in `gw-core` and its three adapters in `gw-store` |

## Left open: Apigee's pages do not settle them

| # | Item | Where | Notes |
|---|---|---|---|
| B1 | Writing indexed variables (`request.queryparam.type.2`) sets a parameter of that literal name; and a plain `request.header.h` returns the whole first header line, where the variables reference says "up to the first comma". Changing the second may move existing scenarios: list them first | `gw-core/src/variables.rs` | `reference/variables-reference` |
| B5 | Transport properties: proxy-endpoint `compression.algorithm`, `allow.*.without.content.length`, `HTTPHeader.*`, the query charset | `gw-runtime/src/target/properties.rs` and the listener | the page gives no observable behaviour for the last three |
| D6 | Analytics: total response time is measured from the request headers, not the client's first byte | `gw-runtime/src/observe/` | `api-platform/analytics/analytics-reference` |
| R4 | A ResetQuota inside a shared flow does not check the Quota name (the proxy is not known at deployment) | `traffic/reset_quota.rs` | STATUS.md |
| — | `propertyset.{name}.{key}` flow variables are not resolved (only `PropertySetRef` reads property sets); an unknown time zone ID is an error where Java falls back to GMT | `gw-kit` | STATUS.md |

Left for a later decision: deriving the `supported/` tables from what the parsers actually
read (REVIEW.md finding 11), and renaming or splitting `gw-control` (finding 13), which
matters only if the management API should run without the data plane.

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
