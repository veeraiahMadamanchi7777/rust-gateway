use super::{Arg, Segment};
use gw_core::Variables;

pub fn render(segments: &[Segment], vars: &dyn Variables) -> String {
    let mut out = String::new();
    for segment in segments {
        match segment {
            Segment::Literal(text) => out.push_str(text),
            Segment::Var { name, default } => match vars.get(name).filter(|v| !v.is_null()) {
                Some(value) => out.push_str(&value.to_string()),
                None => out.push_str(default.as_deref().unwrap_or("")),
            },
            Segment::Func { call, args } => {
                let values: Vec<String> = args.iter().map(|a| argument(a, vars)).collect();
                out.push_str(&call(&values));
            }
        }
    }
    out
}

fn argument(arg: &Arg, vars: &dyn Variables) -> String {
    match arg {
        Arg::Literal(text) => text.clone(),
        Arg::Var(name) => vars.get(name).map(|v| v.to_string()).unwrap_or_default(),
    }
}
