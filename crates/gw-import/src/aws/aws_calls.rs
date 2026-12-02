//! The methods that invoke Lambda or call another AWS service and cannot
//! be translated (a template's function ARN, an invocation role, VTL
//! templates): reported once per function or service, with the methods
//! that use it and why, rather than once per method.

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
        ((Some(reason), also), Some((target, _))) => Call {
            target,
            api: api.to_string(),
            method: label,
            reason,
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
    /// Why its integration is not translated.
    pub reason: String,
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

/// The report's note for one function or service and its methods: why,
/// once for the methods that share the reason.
fn note(target: &str, calls: &[&Call], named_api: bool) -> Vec<String> {
    let method = |c: &&Call| match named_api {
        true => format!("`{}` (API `{}`)", c.method, c.api),
        false => format!("`{}`", c.method),
    };
    let verb = match target.starts_with("Lambda") {
        true => "invoked",
        false => "called",
    };
    let mut reasons: Vec<&str> = Vec::new();
    for call in calls {
        if !reasons.contains(&call.reason.as_str()) {
            reasons.push(&call.reason);
        }
    }
    let mut notes: Vec<String> = reasons
        .iter()
        .map(|reason| {
            let same = calls.iter().filter(|c| c.reason == *reason);
            let methods: Vec<String> = same.map(method).collect();
            format!("{verb} by {}: {reason}", methods.join(", "))
        })
        .collect();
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
            "{calling} of {total} methods call Lambda or an AWS service in a way that is not \
             translated (see the Lambda functions and AWS services below)"
        )
    })
}
