//! API keys (`get-api-keys --include-values`): AWS keys belong to no one,
//! so they all go to one developer, one app per key, each app with the
//! key's own value and the API products of the usage plans it is in.
//! The values are secrets: they go to `config/org/importKeys.json` only.

use super::files::items;
use super::{clean, Reading};
use crate::emit::config::Record;
use crate::fields::Fields;
use crate::report::Entry;
use serde_json::{json, Value};

/// The developer every imported key belongs to.
pub const DEVELOPER: &str = "aws-api-keys@example.com";

fn developer() -> Record {
    Record::Developer(json!({
        "email": DEVELOPER,
        "firstName": "AWS",
        "lastName": "API keys",
        "userName": "aws-api-keys",
        "attributes": [],
    }))
}

fn defaults(fields: &mut Fields) {
    let identity = [
        "id",
        "createdDate",
        "lastUpdatedDate",
        "description",
        "tags",
    ];
    fields.covered(&identity);
    fields.defaults(&[("stageKeys", "[]")]);
}

/// The products of the usage plans `id` is in.
fn products(id: &str, cx: &Reading) -> Vec<String> {
    let mine = cx.plans.iter().filter(|p| p.keys.iter().any(|k| k == id));
    mine.map(|p| p.product.clone()).collect()
}

fn key(item: &Value, cx: &mut Reading) {
    let mut fields = Fields::new(item);
    defaults(&mut fields);
    let id = fields.string("id").unwrap_or_default();
    let name = fields.string("name").unwrap_or(id.clone());
    let label = format!("API key `{name}`");
    if fields.bool("enabled") == Some(false) {
        let remark = "disabled on AWS; not imported";
        return cx.report.add(Entry::translated_with(label, remark));
    }
    let Some(value) = fields.string("value") else {
        let reason = "the export has no value for it: list the keys with \
                      `aws apigateway get-api-keys --include-values`";
        return cx.report.add(Entry::not_translated(label, reason));
    };
    let products = products(&id, cx);
    if products.is_empty() {
        let remark = "it is in no usage plan of the import, so it calls nothing on AWS; not \
                      imported, so it calls nothing here either";
        return cx.report.add(Entry::translated_with(label, remark));
    }
    let app = clean(&name);
    let app_record = json!({"name": app, "apiProducts": products, "attributes": []});
    let key = json!({"name": app, "consumerKey": value, "consumerSecret": id,
                     "apiProducts": products});
    let records = [
        developer(),
        Record::App(DEVELOPER.into(), app_record),
        Record::Key(DEVELOPER.into(), key),
    ];
    cx.export.records.extend(records);
    cx.report.secrets += 1;
    cx.report
        .add(Entry::with_notes(label, fields.unread_notes()));
}

/// The keys of one `get-api-keys` output.
pub fn read(doc: &Value, cx: &mut Reading) {
    for item in items(doc) {
        key(&item, cx);
    }
}
