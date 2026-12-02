//! Lambda function URLs, given by the user in a file of the import:
//!
//! ```yaml
//! lambdaFunctionUrls:
//!   create-order: https://abc.lambda-url.eu-west-1.on.aws/       # function name
//!   arn:aws:lambda:eu-west-1:123456789012:function:other: https://...  # ARN
//!   OrdersFunction: https://...                                  # a template's logical id
//! ```
//!
//! A Lambda proxy integration whose function is listed goes to its URL.

use super::aws_target::{self, Target};
use serde_json::{Map, Value};
use std::collections::BTreeMap;

/// The key of the file.
pub const KEY: &str = "lambdaFunctionUrls";

/// The URLs a file gives, by function; `None` when it is not such a file.
pub fn read(doc: &Value) -> Option<BTreeMap<String, String>> {
    let listed = doc.get(KEY)?.as_object()?;
    let urls = listed
        .iter()
        .filter_map(|(k, v)| Some((k.clone(), v.as_str()?.to_string())));
    Some(urls.collect())
}

/// A function's name in an ARN key, or the key itself.
fn name_of(key: &str) -> &str {
    let name = key.split(":function:").nth(1).unwrap_or(key);
    name.split(':').next().unwrap_or(name)
}

/// The function URL of a Lambda proxy integration, without its trailing
/// `/`, when the file lists its function.
pub fn of(config: &Map<String, Value>, urls: &BTreeMap<String, String>) -> Option<String> {
    let Target::Lambda(name) = aws_target::of("aws_proxy", config) else {
        return None;
    };
    let listed = urls
        .iter()
        .find(|(key, _)| *key == &name || name_of(key) == name);
    listed.map(|(_, url)| url.trim_end_matches('/').to_string())
}
