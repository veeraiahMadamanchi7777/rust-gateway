//! The methods that invoke Lambda or call another AWS service and cannot
//! be translated (no function URL, or not a proxy integration): reported
//! once per function or service, with the methods that use it, rather
//! than once per method. Direct calls need AWS Signature Version 4 on
//! outbound calls, plan item G3.

use super::aws_target::{self, Target};
use super::Reading;
use crate::report::Entry;
use serde_json::Value;

/// Why a method is not translated: its integration, its authorization.
pub type Refusal = (Option<String>, Option<String>);

/// A method not translated (`label`: `POST /orders`): grouped with the
/// others that call the same Lambda function or AWS service, or reported
/// alone.
pub fn refuse(api: &str, label: String, integration: &Value, why: Refusal, cx: &mut Reading) {
    let call = match (why, target(integration)) {
        ((Some(_), also), Some((target, kind))) => Call {
            target,
            api: api.to_string(),
            method: label,
            kind,
            also,
        },
        ((first, second), _) => {
            let reasons: Vec<String> = first.into_iter().chain(second).collect();
            let label = format!("method `{label}`");
            let entry = Entry::not_translated(label, reasons.join("; and "));
            return cx.report.add(entry);
        }
    };
    cx.calls.push(call);
}

/// One method that calls AWS.
#[derive(Debug, Clone)]
pub struct Call {
    /// What it calls, as the report names it: ``Lambda function `x` ``.
    pub target: String,
    pub api: String,
    /// ``POST /orders``.
    pub method: String,
    /// The integration type, `aws_proxy` or `aws`.
    pub kind: String,
    /// Another reason the method is not translated.
    pub also: Option<String>,
}

/// What an `aws` or `aws_proxy` integration calls, as the report names
/// it; `None` for any other integration.
pub fn target(integration: &Value) -> Option<(String, String)> {
    let kind = integration["type"].as_str()?.to_lowercase();
    if kind != "aws" && kind != "aws_proxy" {
        return None;
    }
    let config = integration.as_object()?;
    let named = match aws_target::of(&kind, config) {
        Target::Lambda(name) => format!("Lambda function `{name}`"),
        Target::Service(service, action) => format!("AWS service `{service}` (`{action}`)"),
        Target::Unknown(what) => format!("AWS call ({what})"),
    };
    Some((named, kind))
}

const SIGV4: &str = "direct calls need AWS Signature Version 4 on outbound calls (plan item \
                     G3), which the gateway does not have";

const LAMBDA_URL: &str = "give the function a function URL (auth type NONE) and import a \
                          `lambdaFunctionUrls` file that maps the function to it, or wait for G3";

const CUSTOM: &str = "a Lambda custom integration (`aws`) maps the request and response with \
                      VTL templates, which a function URL cannot take: change it to a proxy \
                      integration, or wait for G3";

const SERVICE: &str = "put an HTTP service in front of it and use an HTTP integration, or wait \
                       for G3";

/// The report's note for one function or service and its methods.
fn note(target: &str, calls: &[&Call], named_api: bool) -> Vec<String> {
    let method = |c: &&Call| match named_api {
        true => format!("`{}` (API `{}`)", c.method, c.api),
        false => format!("`{}`", c.method),
    };
    let methods: Vec<String> = calls.iter().map(method).collect();
    let verb = if target.starts_with("Lambda") {
        "invoked"
    } else {
        "called"
    };
    let advice = match (
        target.starts_with("Lambda"),
        calls.iter().any(|c| c.kind == "aws"),
    ) {
        (true, false) => LAMBDA_URL,
        (true, true) => CUSTOM,
        (false, _) => SERVICE,
    };
    let mut notes = vec![format!(
        "{verb} by {}; {SIGV4}: {advice}",
        methods.join(", ")
    )];
    let also = calls.iter().filter_map(|c| Some((c, c.also.as_ref()?)));
    notes.extend(also.map(|(c, why)| format!("`{}` also: {why}", c.method)));
    notes
}

/// One not-translated entry per function or service, in order of first
/// use.
pub fn report(cx: &mut Reading) {
    let calls = std::mem::take(&mut cx.calls);
    let mut targets: Vec<&str> = Vec::new();
    for call in &calls {
        if !targets.contains(&call.target.as_str()) {
            targets.push(&call.target);
        }
    }
    let named_api = cx.apis.len() > 1;
    for target in targets {
        let of: Vec<&Call> = calls.iter().filter(|c| c.target == target).collect();
        let entry = Entry {
            object: target.to_string(),
            fidelity: crate::report::Fidelity::NotTranslated,
            notes: note(target, &of, named_api),
        };
        cx.report.add(entry);
    }
}

/// The sentence for an API with methods that call AWS.
pub fn summary(cx: &Reading, api: &str, total: usize) -> Option<String> {
    let calling = cx.calls.iter().filter(|c| c.api == api).count();
    (calling > 0).then(|| {
        format!(
            "{calling} of {total} methods need AWS Signature Version 4 or a Lambda function \
             URL (see the Lambda functions and AWS services below)"
        )
    })
}
