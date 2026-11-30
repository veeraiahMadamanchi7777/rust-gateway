use crate::bundle::{Document, Role};
use crate::error::LoadError;
use crate::format::Format;
use crate::model::Resources;
use crate::source::{BundleKind, RawBundle};
use std::collections::BTreeMap;
use std::sync::Arc;

const RESOURCES: &str = "resources/";

/// Parse every configuration file of the bundle, in path order.
pub fn parse(raw: &RawBundle) -> Result<Vec<Document>, LoadError> {
    let mut documents = Vec::new();
    for (path, bytes) in &raw.files {
        let (Some(role), Some(format)) = (role(raw.kind, path), Format::of_path(path)) else {
            continue;
        };
        let file = format!("{}/{path}", raw.kind.dir());
        let parsed = std::str::from_utf8(bytes)
            .map_err(|e| e.to_string())
            .and_then(|text| format.source().parse(text).map_err(|e| e.to_string()));
        let element = parsed.map_err(|message| LoadError::Parse {
            file: file.clone(),
            message,
        })?;
        if role == Role::Descriptor && element.name != descriptor_root(raw.kind) {
            continue;
        }
        documents.push(Document {
            path: file,
            role,
            format,
            element,
        });
    }
    Ok(documents)
}

/// The files under `resources/`, by path below it.
pub fn resources(raw: &RawBundle) -> Resources {
    let files: BTreeMap<String, Vec<u8>> = raw
        .files
        .iter()
        .filter_map(|(path, bytes)| {
            Some((path.strip_prefix(RESOURCES)?.to_string(), bytes.clone()))
        })
        .collect();
    Arc::new(files)
}

/// The root element of the bundle's descriptor file.
pub fn descriptor_root(kind: BundleKind) -> &'static str {
    match kind {
        BundleKind::ApiProxy => "APIProxy",
        BundleKind::SharedFlow => "SharedFlowBundle",
    }
}

/// What the file at `path` defines, following Apigee's bundle layout.
fn role(kind: BundleKind, path: &str) -> Option<Role> {
    let parts: Vec<&str> = path.split('/').collect();
    match (kind, parts.as_slice()) {
        (_, [_file]) => Some(Role::Descriptor),
        (_, ["policies", _file]) => Some(Role::Policy),
        (BundleKind::ApiProxy, ["proxies", _file]) => Some(Role::ProxyEndpoint),
        (BundleKind::ApiProxy, ["targets", _file]) => Some(Role::TargetEndpoint),
        (BundleKind::SharedFlow, ["sharedflows", _file]) => Some(Role::SharedFlow),
        _ => None,
    }
}
