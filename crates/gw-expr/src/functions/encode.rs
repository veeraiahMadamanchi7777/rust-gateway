use super::{arg, TemplateFn};
use base64::engine::general_purpose::STANDARD;
use base64::Engine;

pub const FUNCTIONS: &[(&str, TemplateFn)] = &[
    ("encodeBase64", |a| STANDARD.encode(arg(a, 0))),
    ("decodeBase64", decode_base64),
    ("escapeJSON", |a| {
        arg(a, 0).replace('\\', "\\\\").replace('"', "\\\"")
    }),
    ("escapeXML", escape_xml),
    ("escapeXML11", escape_xml),
    ("encodeHTML", encode_html),
];

/// Invalid input, or bytes that are not UTF-8, give an empty string.
fn decode_base64(a: &[String]) -> String {
    STANDARD
        .decode(arg(a, 0))
        .ok()
        .and_then(|bytes| String::from_utf8(bytes).ok())
        .unwrap_or_default()
}

fn escape_xml(a: &[String]) -> String {
    escape(
        arg(a, 0),
        &[
            ('&', "&amp;"),
            ('<', "&lt;"),
            ('>', "&gt;"),
            ('"', "&quot;"),
            ('\'', "&apos;"),
        ],
    )
}

fn encode_html(a: &[String]) -> String {
    escape(
        arg(a, 0),
        &[
            ('&', "&amp;"),
            ('<', "&lt;"),
            ('>', "&gt;"),
            ('\'', "&#39;"),
        ],
    )
}

fn escape(text: &str, table: &[(char, &str)]) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match table.iter().find(|(from, _)| *from == c) {
            Some((_, to)) => out.push_str(to),
            None => out.push(c),
        }
    }
    out
}
