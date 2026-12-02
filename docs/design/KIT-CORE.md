# Build brief: the import core and the policy jump

The first piece of [MIGRATION-KITS.md](MIGRATION-KITS.md), written to be handed to one
session. It builds phase K0 (the shared core) and proves it with a thin slice of Kong.
When it is done, delete this file and update MIGRATION-KITS.md.

## What "done" looks like

```sh
rust-gateway import kong kong.yaml --out out/
rust-gateway migrate-check out/orders/apiproxy      # every line "supported"
rust-gateway apply out/config --url ... --org acme  # developers, apps, keys
rust-gateway deploy out/orders --env test ...
curl -H 'apikey: abc123' http://localhost:8080/orders/1   # 200, as on Kong
```

with `out/REPORT.md` listing every object of the export as translated, approximated or
not translated, and exit code 1 when anything is not translated.

## The design goal: a policy jump is one small file

A **jump** is the translation of one source plugin (or policy, or authorizer) into Apigee
policies. There will be about sixty of them across the three kits, written by different
sessions over time. The core exists so that writing one is easy and cannot go wrong in the
ways that matter. A jump author:

- writes **one file** of at most about 60 lines, one registry line, and one scenario;
- reads the plugin's configuration through a checked reader, so a field the jump did not
  read is reported automatically (the same idea as the `supported/` tables);
- says **what** policies to add and in which **stage** (`Auth`, `Traffic`, `Request`,
  `Response`, `Log`), never **where**: the core places them by the plugin's scope;
- never writes XML strings, file names, step lists or report lines.

Everything else is the core's job.

```rust
// gw-import/src/kong/jumps/key_auth.rs  (the whole file, roughly)
pub struct KeyAuth;

impl Jump for KeyAuth {
    fn source(&self) -> &'static str { "key-auth" }

    fn jump(&self, cfg: &mut Fields, out: &mut Out) -> Result<(), Skip> {
        let names = cfg.strings("key_names").unwrap_or(vec!["apikey".into()]);
        let name = names.first().ok_or(Skip::because("key_names is empty"))?;
        if names.len() > 1 {
            out.approximated("only the first of key_names is checked");
        }
        out.policy(Stage::Auth, "VerifyAPIKey", |p| {
            p.child("APIKey").attr("ref", format!("request.header.{name}"));
        });
        if cfg.bool("hide_credentials").unwrap_or(false) {
            out.policy(Stage::Auth, "AssignMessage", |p| {
                p.path("Remove/Headers/Header").attr("name", name);
            });
        }
        Ok(())
    }
}
```

What the core does around that call:

| Concern | Handled by | How |
|---|---|---|
| Unknown plugin | registry | No jump registered: one "not translated" line, naming the plugin and its scope. |
| Unread fields | `Fields` | After `jump` returns, every field the jump did not read (and that is not at its documented default) becomes an "approximated: `x` was not translated" line. A jump cannot silently ignore configuration. |
| Refusing | `Skip` | A jump that cannot honour its configuration returns `Skip::because(..)`: "not translated", nothing emitted. |
| Policy names | `Out` | Unique, readable names from kind and scope (`VerifyAPIKey-orders`, `Quota-orders-get-item`). The jump never names a policy. |
| Placement | `place.rs` | By the plugin's scope: global to a shared flow attached to the pre-proxy (or post-proxy) flow hook; service to the proxy PreFlow / PostFlow; route to that route's conditional flow; consumer-scoped to a step condition on the verified app. One table, used by every kit. |
| Order | `place.rs` | Steps sorted by stage (`Auth`, `Traffic`, `Request`, then the target, then `Response`, `Log`), and inside a stage by the source's own order (Kong's plugin priority). |
| Fidelity | `Out` | A jump that calls neither `approximated` nor returns `Skip` is "translated". |
| Config objects | `Out::config` | A jump may add records (a KVM, an API product); the emitter writes them to the right file. |
| The report | `report.rs` | Built from the above. Jumps add text only through `approximated` and `Skip`. |

Two guards make the mechanism hold as jumps are added:

- **A test fails when a registered jump has no scenario.** `gw-import/tests/jumps.rs`
  lists the registry and looks for `@jump-<source>-<name>` on some scenario.
- **Every emitted bundle is judged by the gateway's own `migrate-check`** in the
  scenarios: a jump that writes an element the target policy does not read is caught
  there, not in production.

## The pieces

New crate `crates/gw-import` (depends on `gw-core` for `Element`, `gw-bundle` for the
bundle layout, `serde`, `serde_yaml`, `serde_json`; nothing from the runtime).

| File | What |
|---|---|
| `model.rs` | The neutral model: `Api { name, base_paths, hosts, routes, upstream, plugins }`, `Route { name, paths, methods, strip_path, plugins }`, `Upstream { url \| servers, algorithm, health }`, `Plugin { source, kind, scope, config, order }`, `Consumer { name, keys, groups, plugins }`, `Scope { Global, Api, Route, Consumer }`. |
| `fields.rs` | `Fields`: typed, tracked access to a plugin's configuration (`string`, `strings`, `int`, `bool`, `object`); records what was read; `defaults(&[..])` declares values that need no report. |
| `jump.rs` | `Jump` trait, `Stage`, `Skip`, `Registry` (keyed by source kind and plugin name). |
| `out.rs` | `Out`: `policy(stage, kind, build)`, `approximated(text)`, `config(record)`; the small `Element` builder (`child`, `path`, `attr`, `text`). |
| `place.rs` | Scope and stage to flows and steps; step conditions for routes and consumers. |
| `emit/bundle.rs`, `emit/proxy.rs`, `emit/target.rs`, `emit/shared_flow.rs` | Neutral model plus placed policies to `apiproxy/` and `sharedflowbundle/` files, through `Element::to_xml`. |
| `emit/config.rs` | `config/org/{apiProducts,developers,developerApps,importKeys}.json`, `config/env/<env>/{targetServers,flowhooks}.json`, in the layout `examples/config/apigee` shows and `apply` reads. |
| `report.rs` | `REPORT.md` and the exit code. Secrets are counted, never printed. |
| `kong/read.rs`, `kong/routes.rs`, `kong/consumers.rs` | A `deck` declarative file (format 3.0, YAML or JSON) to the neutral model. |
| `kong/jumps/{key_auth,rate_limiting,cors}.rs`, `kong/jumps/mod.rs` | The three jumps of this brief and their registry. |
| `generic/` | The plain "name, base path, upstream URL" input the seed script calls `generic`. |

In `crates/gateway`: `src/import/mod.rs` (`Args`, `run`) and the `Import` subcommand in
`main.rs`. In `gw-bdd`: steps "Given this Kong export:", "When I import it", "Then the
import report lists {string} as {word}", plus reuse of the existing deploy, apply and
request steps.

## Steps, in order (one commit each)

1. **Skeleton and the generic import.** Crate, model, emitter for one API with one
   upstream URL, `import generic`. Scenario: import, `migrate-check` says supported,
   deploy, call, 200. This replaces `tools/migration/migrate.py generic`.
2. **Kong routing.** Services, routes (`paths`, `methods`, `hosts`, `strip_path`),
   upstreams with targets and weights to target servers and a `LoadBalancer`. One proxy
   per service; one conditional flow per route. Scenarios from Kong's documentation
   (`# Kong: docs.konghq.com/gateway/latest/...`). Regex paths that do not fit an Apigee
   path pattern are "not translated".
3. **The jump mechanism** (`fields.rs`, `jump.rs`, `out.rs`, `place.rs`, the two guard
   tests), with `cors` as the first jump because it has no identity dependency. Scenarios
   for each scope: global, service, route.
4. **Consumers and `key-auth`.** Consumers and `keyauth_credentials` to developers, apps
   and imported keys; one API product per service. The `key-auth` jump. Scenario: the
   same key that worked on Kong works here; a missing key gets 401.
5. **`rate-limiting`.** `second` to SpikeArrest; `minute`, `hour`, `day`, `month`, `year`
   to Quota; `limit_by` (`consumer`, `ip`, `header`) to `Identifier`; `policy: redis` to
   `Distributed`. Report the window difference as approximated, in one sentence.
6. **Report and exit code, end to end.** One realistic export in `compat/kong/` with
   something from each list (a translated plugin, an approximated one, a Lua
   `pre-function` that is not translated). Scenario pins the three lists and exit code 1.
7. **Docs.** MIGRATION-KITS.md (K0 done, K1a partly), README (`import`), STATUS.md, a
   "Writing a jump" section in MIGRATION-KITS.md taken from this brief, and delete this
   file. Delete `tools/migration/` only if every case in `test_migrate.py` is covered by
   a scenario; otherwise leave it and say which cases remain.

## Rules

- [BDD.md](BDD.md): scenario first, seen failing for the right reason. Expected values
  from Kong's documentation, cited, or `@assumed` with the reason.
- [MIGRATION.md](MIGRATION.md): the emitted bundles are ordinary Apigee bundles. If one
  needs something Apigee would not accept, that is a bug in the kit.
- No `.rs` file over 200 lines, no function over 40 (`./scripts/check-sizes.sh`).
- No existing test or scenario is edited to make this pass.
- Nothing in `gw-runtime`, `gw-policies` or `gw-core` changes for this brief. If the
  emitted XML is correct Apigee and the gateway rejects it, stop and report the gateway
  gap; do not bend the emitter around it.
- Per step: build, the touched crates' tests, `cargo fmt`, the size check. The full
  `./scripts/check-all.sh` once at the end (baseline: 648 tests, 1530 scenarios).

## Judgement calls already made

- **Bundles, not a second runtime input.** See MIGRATION-KITS.md.
- **Closures build elements, not templates.** XML templates would be shorter for simple
  jumps and unreadable for conditional ones; one style is easier to review.
- **Unread fields are reported by default.** Noisy at first, and that is the point: each
  line is either a default to declare or a behaviour to translate.
- **A jump sees one plugin at a time.** Where two plugins interact (Kong `acl` needs the
  consumer from `key-auth`), the dependency goes through the stage order and flow
  variables, not through jumps calling each other.
