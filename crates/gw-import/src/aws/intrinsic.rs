//! CloudFormation intrinsic functions (`Ref`, `Fn::Sub`, `Fn::GetAtt`,
//! `Fn::If`, ...), as a template holds them once read. Their value is
//! known only when the stack is deployed, so the kit keeps them as they
//! are and says, where it needs the value, what builds it.

use serde_json::Value;

/// The pseudo parameters CloudFormation fills in for every stack.
const PSEUDO: [&str; 7] = [
    "AWS::Region",
    "AWS::AccountId",
    "AWS::Partition",
    "AWS::URLSuffix",
    "AWS::StackName",
    "AWS::StackId",
    "AWS::NoValue",
];

/// The function and its argument, when `value` is an intrinsic
/// function: an object of one key, `Ref`, `Condition` or `Fn::*`.
pub fn function(value: &Value) -> Option<(&str, &Value)> {
    let map = value.as_object()?;
    let (name, argument) = map.iter().next().filter(|_| map.len() == 1)?;
    let known = name == "Ref" || name == "Condition" || name.starts_with("Fn::");
    known.then_some((name.as_str(), argument))
}

/// The text of a `Fn::Sub`: its string, or the first item of its list.
pub fn sub_text(value: &Value) -> Option<&str> {
    let (name, argument) = function(value)?;
    if name != "Fn::Sub" {
        return None;
    }
    argument
        .as_str()
        .or_else(|| argument.get(0).and_then(Value::as_str))
}

/// The names a `${...}` of a `Fn::Sub` text refers to, in order; `${!x}`
/// is a literal and is left out.
pub fn names(text: &str) -> Vec<String> {
    let opened = text.split("${").skip(1);
    let names = opened.filter_map(|part| part.split_once('}').map(|(name, _)| name));
    names
        .filter(|name| !name.starts_with('!'))
        .map(str::to_string)
        .collect()
}

/// True for a name CloudFormation fills in for every stack.
pub fn is_pseudo(name: &str) -> bool {
    PSEUDO.contains(&name)
}

/// What a value built by an intrinsic function is built from, for the
/// report: "`Fn::Sub` from the template parameter `Host`".
pub fn describe(value: &Value) -> String {
    let Some((name, argument)) = function(value) else {
        return "a value of the template".into();
    };
    let Some(text) = sub_text(value) else {
        let parts = argument.as_array().into_iter().flatten();
        let parts: Vec<&str> = parts.filter_map(Value::as_str).collect();
        return match argument.as_str() {
            Some(target) => format!("`{name}` of `{target}`"),
            None if name == "Fn::GetAtt" => format!("`{name}` of `{}`", parts.join(".")),
            None => format!("`{name}`"),
        };
    };
    let used: Vec<String> = names(text).into_iter().filter(|n| !is_pseudo(n)).collect();
    let what = match used.iter().any(|n| n.contains('.')) {
        true => "template value",
        false => "template parameter",
    };
    match used.as_slice() {
        [] => format!("`{name}` from pseudo parameters (`{text}`)"),
        [one] => format!("`{name}` from the {what} `{one}`"),
        many => format!("`{name}` from the {what}s `{}`", many.join("`, `")),
    }
}
