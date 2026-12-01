//! The example configuration file parses, and bad ones are refused.

use gateway::GatewayConfig;
use std::path::Path;

#[test]
fn the_example_configuration_parses() {
    std::env::set_var("GW_ADMIN_TOKEN", "from-env");
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/config/gateway.yaml");
    let config = GatewayConfig::load(&path).unwrap();
    assert_eq!(config.organization, "acme");
    assert_eq!(config.store.data_dir, Path::new("./data"));
    assert_eq!(config.admin_token().unwrap(), "from-env");
    assert_eq!(config.env_groups[0].environments, ["test"]);
}

#[test]
fn a_configuration_without_an_admin_token_is_refused() {
    let text = "organization: acme\ntraffic: {listen: '127.0.0.1:0'}\nmanagement: {listen: '127.0.0.1:0'}\n";
    let error = GatewayConfig::parse(text).unwrap_err();
    assert!(error.contains("admin_token"), "{error}");
}

#[test]
fn an_unknown_field_is_refused() {
    let text = "organization: acme\ntraffic: {listen: '127.0.0.1:0'}\nmanagement: {listen: '127.0.0.1:0', admin_token: t}\nnope: 1\n";
    assert!(GatewayConfig::parse(text).is_err());
}

#[test]
fn the_shutdown_grace_period_is_30_seconds_unless_given() {
    let base = "organization: acme\ntraffic: {listen: '127.0.0.1:0'}\nmanagement: {listen: '127.0.0.1:0', admin_token: t}\n";
    assert_eq!(
        GatewayConfig::parse(base).unwrap().shutdown_grace_seconds,
        30
    );
    let given = format!("{base}shutdown_grace_seconds: 5\n");
    assert_eq!(
        GatewayConfig::parse(&given).unwrap().shutdown_grace_seconds,
        5
    );
}
