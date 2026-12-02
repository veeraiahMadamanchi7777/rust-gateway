//! CORS, both ways AWS has it, to one configuration for the `cors`
//! jump: an HTTP API's `x-amazon-apigateway-cors` (for the whole API),
//! and a REST API's OPTIONS method whose mock integration only sets the
//! `Access-Control-Allow-*` headers (what the console's Enable CORS adds).

use crate::model::{Plugin, Scope};
use serde_json::{json, Map, Value};

/// The HTTP API's CORS configuration, for every route of the API.
pub fn api_plugin(api: &str, cors: Value) -> Plugin {
    Plugin {
        name: "cors".into(),
        scope: Scope::Api(api.to_string()),
        consumer: None,
        config: cors,
        order: 0,
        label: format!("CORS `cors` (API `{api}`)"),
    }
}

/// `'a,b'` to `["a", "b"]`.
fn list(text: &str) -> Value {
    let items = text.split(',').map(str::trim).filter(|s| !s.is_empty());
    json!(items.collect::<Vec<_>>())
}

/// One header the mock sets, into the CORS configuration.
fn header(name: &str, value: &str, config: &mut Map<String, Value>) {
    let (key, value) = match name.to_ascii_lowercase().as_str() {
        "access-control-allow-origin" => ("allowOrigins", list(value)),
        "access-control-allow-methods" => ("allowMethods", list(value)),
        "access-control-allow-headers" => ("allowHeaders", list(value)),
        "access-control-expose-headers" => ("exposeHeaders", list(value)),
        "access-control-max-age" => ("maxAge", json!(value.parse::<i64>().unwrap_or(0))),
        "access-control-allow-credentials" => ("allowCredentials", json!(value == "true")),
        _ => (name, json!(value)),
    };
    config.insert(key.to_string(), value);
}

/// The CORS configuration an OPTIONS mock integration stands for, when
/// all it does is set CORS headers to fixed values.
pub fn from_mock(integration: &Value) -> Option<Value> {
    let default = &integration["responses"]["default"];
    let params = default["responseParameters"].as_object()?;
    let mut config = Map::new();
    for (key, source) in params {
        let name = key.strip_prefix("method.response.header.")?;
        let quoted = source.as_str()?.trim();
        let value = quoted.strip_prefix('\'')?.strip_suffix('\'')?;
        header(name, value, &mut config);
    }
    config
        .contains_key("allowOrigins")
        .then_some(Value::Object(config))
}
