//! Entity profiles as AccessEntity stores them in its variable.
//!
//! Records are the consumer records of `gw_kit::entities`, in the shape
//! of Apigee's management API. The XML form follows the page's "Example
//! entity profile XML": the same element names in the same order, since
//! XPath expressions written for Apigee run over it. A field the record
//! does not have is an empty element. The JSON form (hybrid only, not
//! shown on the page) wraps the record in an object keyed by the XML
//! root name.

use serde_json::{json, Value as Json};

/// One child of a profile element, in document order.
enum Field {
    /// `<Xml>text</Xml>` from a JSON field.
    Text(&'static str, &'static str),
    /// `<Xml><Item>..</Item>..</Xml>` from a JSON array of strings.
    List(&'static str, &'static str, &'static str),
    /// `<Attributes><Attribute><Name/><Value/></Attribute>..</Attributes>`.
    Attributes,
    /// An app's `<Credentials>`.
    Credentials,
    /// A credential's `<ApiProducts>`, each with `<Name>` and `<Status>`.
    KeyProducts,
}

use Field::{Attributes, Credentials, KeyProducts, List, Text};

const AUDIT_START: [Field; 2] = [Text("CreatedAt", "createdAt"), Text("CreatedBy", "createdBy")];
const AUDIT_END: [Field; 2] = [
    Text("LastModifiedAt", "lastModifiedAt"),
    Text("LastModifiedBy", "lastModifiedBy"),
];

const DEVELOPER: &[&[Field]] = &[
    &[
        List("Apps", "App", "apps"),
        Text("Email", "email"),
        Text("DeveloperId", "developerId"),
        Text("FirstName", "firstName"),
        Text("LastName", "lastName"),
        Text("UserName", "userName"),
        Text("OrganizationName", "organizationName"),
        Text("Status", "status"),
        Attributes,
    ],
    &AUDIT_START,
    &AUDIT_END,
];

const CREDENTIAL: &[&[Field]] = &[&[
    Attributes,
    Text("ConsumerKey", "consumerKey"),
    Text("ConsumerSecret", "consumerSecret"),
    KeyProducts,
    List("Scopes", "Scope", "scopes"),
    Text("Status", "status"),
]];

const APP: &[&[Field]] = &[
    &[
        Text("AccessType", "accessType"),
        List("ApiProducts", "ApiProduct", "apiProducts"),
        Credentials,
        Text("AppFamily", "appFamily"),
        Text("AppId", "appId"),
        Attributes,
        Text("CallbackUrl", "callbackUrl"),
    ],
    &AUDIT_START,
    &[Text("DeveloperId", "developerId")],
    &AUDIT_END,
    &[List("Scopes", "Scope", "scopes"), Text("Status", "status")],
];

const PRODUCT: &[&[Field]] = &[
    &[
        List("ApiResources", "ApiResource", "apiResources"),
        Text("ApprovalType", "approvalType"),
        Attributes,
    ],
    &AUDIT_START,
    &[
        Text("Description", "description"),
        Text("DisplayName", "displayName"),
        List("Environments", "Environment", "environments"),
    ],
    &AUDIT_END,
    &[
        List("Proxies", "Proxy", "proxies"),
        List("Scopes", "Scope", "scopes"),
    ],
];

/// The XML root element of an entity type's profile.
pub fn root(entity: &str) -> &'static str {
    match entity {
        "developer" => "Developer",
        "app" => "App",
        "apiproduct" => "ApiProduct",
        _ => "Credential",
    }
}

pub fn render(entity: &str, record: &Json, as_json: bool) -> String {
    let root = root(entity);
    if as_json {
        return json!({ root: record }).to_string();
    }
    let (fields, named) = match entity {
        "developer" => (DEVELOPER, false),
        "app" => (APP, true),
        "apiproduct" => (PRODUCT, true),
        _ => (CREDENTIAL, false),
    };
    let mut out = String::new();
    let quoted = || escape(&text(&record["name"])).replace('"', "&quot;");
    let name = named.then(|| format!(" name=\"{}\"", quoted()));
    element(&mut out, root, name.as_deref(), fields, record);
    out
}

fn element(out: &mut String, tag: &str, attr: Option<&str>, fields: &[&[Field]], record: &Json) {
    out.push_str(&format!("<{tag}{}>", attr.unwrap_or_default()));
    for field in fields.iter().flat_map(|group| group.iter()) {
        match field {
            Text(tag, key) => leaf(out, tag, &text(&record[*key])),
            List(tag, item, key) => {
                let items = array(&record[*key]).iter().map(text);
                group(out, tag, items.map(|t| wrap(item, &t)).collect());
            }
            Attributes => group(out, "Attributes", pairs(&record["attributes"], "Attribute")),
            Credentials => {
                out.push_str("<Credentials>");
                for credential in array(&record["credentials"]) {
                    element(out, "Credential", None, CREDENTIAL, credential);
                }
                out.push_str("</Credentials>");
            }
            KeyProducts => group(out, "ApiProducts", pairs(&record["apiProducts"], "ApiProduct")),
        }
    }
    out.push_str(&format!("</{tag}>"));
}

/// Attributes as `<Name>`/`<Value>` pairs, a key's products as
/// `<Name>`/`<Status>` pairs.
fn pairs(list: &Json, tag: &str) -> Vec<String> {
    let (first, second) = match tag {
        "Attribute" => (("Name", "name"), ("Value", "value")),
        _ => (("Name", "apiproduct"), ("Status", "status")),
    };
    let pair = |item: &Json| {
        let inner = wrap(first.0, &text(&item[first.1])) + &wrap(second.0, &text(&item[second.1]));
        format!("<{tag}>{inner}</{tag}>")
    };
    array(list).iter().map(pair).collect()
}

fn array(value: &Json) -> &[Json] {
    value.as_array().map(Vec::as_slice).unwrap_or_default()
}

/// A scalar as text: numbers as written, null and missing as nothing.
fn text(value: &Json) -> String {
    match value {
        Json::String(text) => text.clone(),
        Json::Null | Json::Array(_) | Json::Object(_) => String::new(),
        other => other.to_string(),
    }
}

fn wrap(tag: &str, text: &str) -> String {
    let mut out = String::new();
    leaf(&mut out, tag, text);
    out
}

fn leaf(out: &mut String, tag: &str, text: &str) {
    match text {
        "" => out.push_str(&format!("<{tag}/>")),
        text => out.push_str(&format!("<{tag}>{}</{tag}>", escape(text))),
    }
}

/// `<Tag>` around already rendered children, or `<Tag/>` without any.
fn group(out: &mut String, tag: &str, children: Vec<String>) {
    match children.is_empty() {
        true => out.push_str(&format!("<{tag}/>")),
        false => out.push_str(&format!("<{tag}>{}</{tag}>", children.concat())),
    }
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}
