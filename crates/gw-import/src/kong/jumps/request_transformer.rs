//! Kong `request-transformer` to AssignMessage on the request, in Kong's
//! order: remove, rename, replace, add, append (kong/plugins/
//! request-transformer/access.lua). `replace` changes a header or query
//! parameter the call has, `add` sets one it does not have: each is a
//! policy with that condition. Body changes and `replace.uri` are not
//! translated.

use super::transform_values::{pairs, Pair};
use crate::prelude::*;

/// Where headers or query parameters are in AssignMessage and in flow
/// variables.
struct Kind {
    list: &'static str,
    var: &'static str,
}

const HEADERS: Kind = Kind {
    list: "Headers/Header",
    var: "request.header",
};
const QUERY: Kind = Kind {
    list: "QueryParams/QueryParam",
    var: "request.queryparam",
};

/// One operation's entries: `(headers, query parameters)`.
type Entries = (Vec<Pair>, Vec<Pair>);

fn operation(cfg: &mut Fields, name: &str) -> Result<Entries, Skip> {
    let Some(mut record) = cfg.object(name) else {
        return Ok((Vec::new(), Vec::new()));
    };
    if !record.strings("body").unwrap_or_default().is_empty() {
        return Err(Skip::because(format!("`{name}.body` (changing the body) is not translated")));
    }
    if let Some(uri) = record.string("uri") {
        return Err(Skip::because(format!(
            "`replace.uri` (`{uri}`, the path sent upstream) is not translated"
        )));
    }
    let headers = pairs(record.strings("headers").unwrap_or_default())?;
    let query = pairs(record.strings("querystring").unwrap_or_default())?;
    if let Some(odd) = record.unread().first().or(record.problems().first()) {
        return Err(Skip::because(format!("`{name}`: `{odd}` is not translated")));
    }
    if let Some(host) = headers.iter().find(|p| p.name.eq_ignore_ascii_case("host")) {
        let reason = format!("changing the `{}` header is not translated", host.name);
        return Err(Skip::because(reason));
    }
    Ok((headers, query))
}

/// `Remove` (or `Add`) of every entry, in one policy.
fn all(out: &mut Out, element: &str, kind: &Kind, pairs: &[Pair]) {
    if pairs.is_empty() {
        return;
    }
    out.policy(Stage::Request, "AssignMessage", |p| {
        for pair in pairs {
            let node = p.path(&format!("{element}/{}", kind.list)).attr("name", &pair.name);
            if element == "Add" {
                node.text(&pair.value);
            }
        }
        p.child("IgnoreUnresolvedVariables").text("true");
    });
}

/// `Set` of one entry when `condition` holds.
fn set_if(out: &mut Out, kind: &Kind, name: &str, value: &str, condition: String) {
    out.policy_if(Stage::Request, "AssignMessage", condition, |p| {
        let set = p.path(&format!("Set/{}", kind.list));
        set.attr("name", name).text(value);
        p.child("IgnoreUnresolvedVariables").text("true");
    });
}

fn rename(out: &mut Out, kind: &Kind, pairs: &[Pair]) {
    for Pair { name: old, value: new } in pairs {
        if old.eq_ignore_ascii_case(new) {
            continue;
        }
        let present = format!("{}.{old} != null", kind.var);
        set_if(out, kind, new, &format!("{{{}.{old}}}", kind.var), present.clone());
        out.policy_if(Stage::Request, "AssignMessage", present, |p| {
            p.path(&format!("Remove/{}", kind.list)).attr("name", old);
        });
    }
}

fn apply(out: &mut Out, kind: &Kind, ops: &[Vec<Pair>; 5]) {
    let [remove, renamed, replace, add, append] = ops;
    all(out, "Remove", kind, remove);
    rename(out, kind, renamed);
    for pair in replace {
        let present = format!("{}.{} != null", kind.var, pair.name);
        set_if(out, kind, &pair.name, &pair.value, present);
    }
    for pair in add {
        let absent = format!("{}.{} = null", kind.var, pair.name);
        set_if(out, kind, &pair.name, &pair.value, absent);
    }
    all(out, "Add", kind, append);
}

pub fn jump(cfg: &mut Fields, out: &mut Out) -> Result<(), Skip> {
    let mut headers: [Vec<Pair>; 5] = Default::default();
    let mut query: [Vec<Pair>; 5] = Default::default();
    for (i, name) in ["remove", "rename", "replace", "add", "append"].iter().enumerate() {
        (headers[i], query[i]) = operation(cfg, name)?;
    }
    if let Some(method) = cfg.string("http_method") {
        let method = method.to_uppercase();
        if matches!(method.as_str(), "GET" | "HEAD" | "TRACE") {
            out.approximated("a form body is not moved to the query string as Kong does when the method becomes GET, HEAD or TRACE");
        }
        out.policy(Stage::Request, "AssignMessage", |p| {
            p.path("Set/Verb").text(method);
        });
    }
    apply(out, &HEADERS, &headers);
    apply(out, &QUERY, &query);
    Ok(())
}
