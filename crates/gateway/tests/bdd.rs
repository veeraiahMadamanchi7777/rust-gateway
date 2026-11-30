//! The gateway's behaviour scenarios (`tests/features/*.feature`), run by
//! `cargo test`. The harness and the steps are in `crates/gw-bdd`; see
//! `docs/design/BDD.md`.

#[tokio::main]
async fn main() {
    gw_bdd::run(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/features")).await;
}
