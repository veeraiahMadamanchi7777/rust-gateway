//! The API itself (`GET .../apis/{id}`): its asset id names the proxy,
//! `endpoint.proxyUri` gives the base path and `endpoint.uri` the
//! backend.

use super::super::instance::{Instance, Way};
use super::super::{paths, Reading};
use super::tiers::slug;
use crate::fields::Fields;
use crate::model::Upstream;
use crate::report::Entry;
use serde_json::Value;

/// Identity and bookkeeping that changes nothing about the traffic.
const METADATA: &[&str] = &[
    "id",
    "groupId",
    "assetVersion",
    "productVersion",
    "instanceLabel",
    "technology",
    "status",
    "deprecated",
    "lastActiveDate",
    "endpointUri",
    "masterOrganizationId",
    "organizationId",
    "environmentId",
    "autodiscoveryInstanceName",
    "order",
    "providerId",
    "isPublic",
    "stage",
    "tags",
    "audit",
    "description",
    "assetName",
    "pinned",
    "activeContractsCount",
    "deployment",
    "isCompatible",
    "approvalMethod",
];

const ENDPOINT_METADATA: &[&str] = &[
    "id",
    "isCloudHub",
    "deploymentType",
    "muleVersion4OrAbove",
    "referencesUserDomain",
    "proxyRegistrationUri",
    "apiGatewayVersion",
    "lastActiveDate",
    "policiesVersion",
    "audit",
    "masterOrganizationId",
    "organizationId",
    "apiId",
];

/// The base path: the proxy URI's path, or one made of the name.
fn base(endpoint: &mut Fields, name: &str, notes: &mut Vec<String>) -> Result<String, String> {
    let Some(proxy) = endpoint.string("proxyUri") else {
        notes.push(format!(
            "there is no `proxyUri` (a basic endpoint): the base path is `/{name}`"
        ));
        return Ok(format!("/{name}"));
    };
    let found = paths::url(&proxy).map(|(_, path)| path);
    found.ok_or(format!("the proxyUri `{proxy}` is not an http(s) address"))
}

fn instance(fields: &mut Fields, name: &str, notes: &mut Vec<String>) -> Result<Instance, String> {
    let mut endpoint = fields.object("endpoint").unwrap_or_default();
    endpoint.covered(ENDPOINT_METADATA);
    let kind = endpoint.string("type").unwrap_or("rest-api".into());
    if !matches!(kind.as_str(), "rest-api" | "raml" | "http") {
        notes.push(format!(
            "the endpoint type `{kind}` is proxied as plain HTTP"
        ));
    }
    let uri = endpoint.string("uri").ok_or("the endpoint has no `uri`")?;
    let (origin, path) =
        paths::url(&uri).ok_or(format!("`{uri}` is not an http(s) URL without query"))?;
    let mut instance = Instance::new(name, &base(&mut endpoint, name, notes)?);
    let way = Way {
        service: "default".into(),
        path: String::new(),
        upstream: Upstream::Url(format!("{origin}{path}")),
        methods: Vec::new(),
        hosts: Vec::new(),
        headers: Vec::new(),
        exact: false,
    };
    instance.add(way)?;
    if let Some(timeout) = endpoint.int("responseTimeout") {
        let property = ("io.timeout.millis".to_string(), timeout.to_string());
        instance.apis[0].properties.push(property);
    }
    let unread = endpoint
        .unread()
        .into_iter()
        .map(|f| format!("`endpoint.{f}` was not translated"));
    notes.extend(unread);
    Ok(instance)
}

/// The API, added to the reading; its instance's name.
pub fn read(doc: &Value, cx: &mut Reading) -> Result<String, String> {
    let mut fields = Fields::new(doc);
    fields.covered(METADATA);
    let asset = fields.string("assetId").ok_or("the API has no `assetId`")?;
    let name = slug(&asset);
    let mut notes = Vec::new();
    let instance = instance(&mut fields, &name, &mut notes)?;
    notes.extend(fields.unread_notes());
    cx.report
        .add(Entry::with_notes(format!("API `{name}`"), notes));
    cx.instances.push(instance);
    Ok(name)
}
