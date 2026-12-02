# Parallel work: who owns what

This page describes how the parallel build was run. Since then the contracts are no
longer frozen (a change to `gw-core` is made by its owner and reported, see PLAN.md); the
single-owner rule for shared crates below still holds.

Five sessions built on the contracts in `gw-core`, `gw-expr`, `gw-bundle::model`
and `gw-kit::ElementReader`. Those are frozen: do not rename or remove anything in
them. If a contract is missing something, propose the addition (new method with a
default, new field, new file) to the crate's owner, as described below, and say so
in your final report.

| Branch | Owns | Must not touch |
|---|---|---|
| `claude/gw-bundle` | `crates/gw-bundle` except `src/model/`; `crates/gateway` (CLI `validate`, `convert`); `examples/` | other crates |
| `claude/gw-store` | `crates/gw-store`, `crates/gw-testkit` | other crates |
| `claude/gw-policies-traffic-security` | `crates/gw-policies/src/{traffic,security}` | mediation, extension |
| `claude/gw-policies-mediation-extension` | `crates/gw-policies/src/{mediation,extension}` | traffic, security |
| `claude/gw-runtime` | `crates/gw-runtime` | other crates |

Shared files (`Cargo.toml` workspace members,
`crates/gw-policies/src/{lib,registry}.rs`): only add lines, never reorder or
rewrite, so the branches merge cleanly.

## Shared crates have a single owner

`gw-core`, `gw-kit` and `gw-domain` are used by every other crate, and parallel
sessions that each add to them end up with several versions of the same helper.
Each of these crates has one owner session at a time, named when the sessions are
started. Every other session proposes an addition instead of editing the crate:
it says in its final report what it needs (the name, the signature, the two or
more places that use it) and, until the owner has added it, keeps its own copy
private to its crate. The owner checks the proposal against what is already
there, adds it (or points to the existing piece), and records it in
`DESIGN.md`'s kit table or the crate's `lib.rs`.

## Rules for every session

Two standing rules come first; read both documents before writing anything:

- **[BDD.md](BDD.md): behaviour-driven development, always.** Every new behaviour
  starts as a Gherkin scenario in `tests/features/*.feature`, written and failing
  before the code. Use the shared harness and step library in `crates/gw-bdd`; add a
  step only for a new capability, in a new file. Every scenario names the Apigee
  documentation page its expected values come from (`# Apigee: ...`), or is tagged
  `@assumed` with a reason; the runner refuses a scenario with neither. Record what
  you cover in [CONFORMANCE.md](CONFORMANCE.md).
- **[MIGRATION.md](MIGRATION.md): Apigee bundles work unchanged.** A bundle is never
  edited to suit the gateway; features use Apigee's element names, defaults and fault
  names; what is not supported is reported by name; the table of what each policy
  reads (`crates/gw-policies/src/supported/`) is updated with the policy.

Shared files for these rules (`crates/gw-bdd/src/steps/mod.rs`, the `supported/`
tables, `docs/design/BDD.md`'s catalogue): only add lines.

1. **Test first.** Scenario first (above), then unit tests for the small pieces: one
   failing test, then just enough code to pass it, then the next. Tests go in the
   crate's `tests/` directory and exercise public interfaces only. Expected values
   (fault names, variable names, flow order) come from the Apigee documentation at
   `docs.cloud.google.com/apigee/docs`, not from the code, and are cited above the
   scenario.
2. **Size limits.** No file over 200 lines, no function over 40.
   `./scripts/check-sizes.sh` must pass before every commit.
3. **Reuse.** Anything two files need belongs in `gw-kit` (or a shared record in
   `gw-domain`), proposed to the crate's owner as above. Read
   `docs/design/DESIGN.md` first for the patterns and the kit list.
4. **Finish clean.** `cargo test --workspace`, `cargo fmt --check` and
   `./scripts/check-sizes.sh` all pass; commit; push to your branch only. Do not open a
   pull request. End with a report: what is done, what is not, any contract additions.
