use super::documents::descriptor_root;
use super::{proxy_endpoint, shared_flow, target_endpoint, ModelError, Res};
use crate::bundle::{Document, Role};
use crate::error::LoadError;
use crate::model::{ApiProxy, Resources, SharedFlowBundle};
use crate::source::BundleKind;
use gw_core::{Element, PolicyDef};
use std::collections::BTreeMap;

pub fn api_proxy(docs: &[Document], resources: Resources) -> Result<ApiProxy, LoadError> {
    let descriptor = descriptor(docs, BundleKind::ApiProxy)?;
    Ok(ApiProxy {
        name: name_of(descriptor),
        revision: descriptor
            .element
            .attr("revision")
            .unwrap_or_default()
            .to_string(),
        proxy_endpoints: each(
            docs,
            Role::ProxyEndpoint,
            "ProxyEndpoint",
            proxy_endpoint::build,
        )?,
        target_endpoints: each(
            docs,
            Role::TargetEndpoint,
            "TargetEndpoint",
            target_endpoint::build,
        )?,
        policies: policies(docs, &resources)?,
        resources,
    })
}

pub fn shared_flow_bundle(
    docs: &[Document],
    resources: Resources,
) -> Result<SharedFlowBundle, LoadError> {
    let descriptor = descriptor(docs, BundleKind::SharedFlow)?;
    Ok(SharedFlowBundle {
        name: name_of(descriptor),
        revision: descriptor
            .element
            .attr("revision")
            .unwrap_or_default()
            .to_string(),
        flows: each(docs, Role::SharedFlow, "SharedFlow", shared_flow::build)?,
        policies: policies(docs, &resources)?,
        resources,
    })
}

fn descriptor(docs: &[Document], kind: BundleKind) -> Result<&Document, LoadError> {
    docs.iter()
        .find(|doc| doc.role == Role::Descriptor)
        .ok_or_else(|| {
            let root = descriptor_root(kind);
            let message = format!("no descriptor file with root <{root}> in {}/", kind.dir());
            LoadError::not_a_bundle(kind.dir(), &message)
        })
}

/// The `name` attribute, or the file name when the attribute is absent.
fn name_of(descriptor: &Document) -> String {
    let stem = descriptor.path.rsplit('/').next().unwrap_or_default();
    let stem = stem.rsplit_once('.').map_or(stem, |(stem, _)| stem);
    descriptor.element.attr("name").unwrap_or(stem).to_string()
}

fn each<T>(
    docs: &[Document],
    role: Role,
    root: &str,
    build: fn(&Element) -> Res<T>,
) -> Result<Vec<T>, LoadError> {
    docs.iter()
        .filter(|doc| doc.role == role)
        .map(|doc| {
            let built = if doc.element.name == root {
                build(&doc.element)
            } else {
                Err(ModelError::new(
                    &doc.element.name,
                    format!("expected root element <{root}>"),
                ))
            };
            built.map_err(|e| in_file(doc, e))
        })
        .collect()
}

fn policies(
    docs: &[Document],
    resources: &Resources,
) -> Result<BTreeMap<String, PolicyDef>, LoadError> {
    let mut policies = BTreeMap::new();
    for doc in docs.iter().filter(|doc| doc.role == Role::Policy) {
        let mut policy = PolicyDef::from_element(doc.element.clone())
            .map_err(|e| in_file(doc, ModelError::new(&doc.element.name, e.message)))?;
        policy.resources = resources.clone();
        policies.insert(policy.name.clone(), policy);
    }
    Ok(policies)
}

fn in_file(doc: &Document, error: ModelError) -> LoadError {
    LoadError::Model {
        file: doc.path.clone(),
        element: error.element,
        message: error.message,
    }
}
