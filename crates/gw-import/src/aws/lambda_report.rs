//! The Lambda functions the import invokes with signed calls: one
//! translated entry per function saying what the operator must do (put
//! the keys in the key value map, allow `lambda:InvokeFunction`), and the
//! JavaScript resources of the APIs that make them.

use super::lambda::Invoked;
use super::server::ApiSeen;
use super::Reading;
use crate::report::Entry;

/// The encrypted key value map the keys are read from, and its entries.
pub const KVM: &str = "aws-credentials";
pub const ENTRIES: [&str; 3] = ["access_key_id", "secret_access_key", "session_token"];

/// The scripts that build the event and read the result.
pub const SCRIPTS: [(&str, &str); 2] = [
    ("lambda-event.js", include_str!("js/lambda-event.js")),
    ("lambda-result.js", include_str!("js/lambda-result.js")),
];

/// One method that invokes a function.
#[derive(Debug, Clone)]
pub struct Use {
    pub invoked: Invoked,
    pub api: String,
    /// `GET /orders/{id}`.
    pub method: String,
}

/// A method invokes `invoked`: remember it, and give its API the scripts.
pub fn used(invoked: &Invoked, api: &ApiSeen, method: String, cx: &mut Reading) {
    cx.lambdas.push(Use {
        invoked: invoked.clone(),
        api: api.name.clone(),
        method,
    });
    for (name, text) in SCRIPTS {
        let path = format!("{}/apiproxy/resources/jsc/{name}", api.name);
        cx.files.insert(path, text.to_string());
    }
}

/// The function's name in an ARN, or the name itself.
pub fn short_name(function: &str) -> &str {
    let name = function.split(":function:").nth(1).unwrap_or(function);
    name.split(':').next().unwrap_or(name)
}

fn note(invoked: &Invoked, methods: &[String]) -> String {
    let on = match invoked.function.starts_with("arn:") {
        true => format!("`{}`", invoked.function),
        false => format!("the function `{}`", invoked.function),
    };
    format!(
        "invoked by {} through Lambda's Invoke API in `{}`, signed with AWS Signature Version 4 \
         (the gateway's `<AwsSigV4>`): put the access key id, the secret access key and, for \
         temporary keys, the session token of an identity allowed `lambda:InvokeFunction` on \
         {on} in the encrypted key value map `{KVM}` of each environment (entries `{}`); until \
         then its calls fail with `AwsSigV4CredentialsMissing`",
        methods.join(", "),
        invoked.region,
        ENTRIES.join("`, `"),
    )
}

/// One translated entry per function, in order of first use.
pub fn report(cx: &mut Reading) {
    let uses = std::mem::take(&mut cx.lambdas);
    let mut functions: Vec<&Invoked> = Vec::new();
    for found in &uses {
        if !functions.contains(&&found.invoked) {
            functions.push(&found.invoked);
        }
    }
    let named_api = cx.apis.len() > 1;
    for invoked in functions {
        let method = |u: &Use| match named_api {
            true => format!("`{}` (API `{}`)", u.method, u.api),
            false => format!("`{}`", u.method),
        };
        let of = uses.iter().filter(|u| u.invoked == *invoked);
        let methods: Vec<String> = of.map(method).collect();
        let label = format!("Lambda function `{}`", short_name(&invoked.function));
        cx.report
            .add(Entry::translated_with(label, note(invoked, &methods)));
    }
}
