use crate::format::Format;
use crate::model::{ApiProxy, SharedFlowBundle};
use crate::source::BundleKind;
use gw_core::{Element, PolicyDef};
use std::collections::BTreeMap;

/// A loaded bundle: the typed model, and the configuration files it was
/// built from so that validation can point at a file and an element.
#[derive(Debug, Clone)]
pub struct Bundle {
    pub content: BundleContent,
    /// Every configuration file, sorted by path.
    pub documents: Vec<Document>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum BundleContent {
    Proxy(ApiProxy),
    SharedFlow(SharedFlowBundle),
}

/// One configuration file of a bundle.
#[derive(Debug, Clone, PartialEq)]
pub struct Document {
    /// Path from the bundle directory, such as `apiproxy/proxies/default.xml`.
    pub path: String,
    pub role: Role,
    pub format: Format,
    pub element: Element,
}

/// What a configuration file defines, from the directory it is in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    /// `apiproxy/<name>.xml` or `sharedflowbundle/<name>.xml`.
    Descriptor,
    ProxyEndpoint,
    TargetEndpoint,
    SharedFlow,
    Policy,
}

impl Bundle {
    pub fn kind(&self) -> BundleKind {
        match self.content {
            BundleContent::Proxy(_) => BundleKind::ApiProxy,
            BundleContent::SharedFlow(_) => BundleKind::SharedFlow,
        }
    }

    pub fn name(&self) -> &str {
        match &self.content {
            BundleContent::Proxy(proxy) => &proxy.name,
            BundleContent::SharedFlow(shared) => &shared.name,
        }
    }

    pub fn revision(&self) -> &str {
        match &self.content {
            BundleContent::Proxy(proxy) => &proxy.revision,
            BundleContent::SharedFlow(shared) => &shared.revision,
        }
    }

    pub fn policies(&self) -> &BTreeMap<String, PolicyDef> {
        match &self.content {
            BundleContent::Proxy(proxy) => &proxy.policies,
            BundleContent::SharedFlow(shared) => &shared.policies,
        }
    }

    pub fn as_proxy(&self) -> Option<&ApiProxy> {
        match &self.content {
            BundleContent::Proxy(proxy) => Some(proxy),
            BundleContent::SharedFlow(_) => None,
        }
    }

    pub fn as_shared_flow(&self) -> Option<&SharedFlowBundle> {
        match &self.content {
            BundleContent::SharedFlow(shared) => Some(shared),
            BundleContent::Proxy(_) => None,
        }
    }

    /// The configuration files with the given role.
    pub fn documents_of(&self, role: Role) -> impl Iterator<Item = &Document> {
        self.documents.iter().filter(move |doc| doc.role == role)
    }
}
