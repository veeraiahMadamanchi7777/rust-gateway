#[tokio::main]
async fn main() {
    gw_bdd::run(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/features")).await;
}
