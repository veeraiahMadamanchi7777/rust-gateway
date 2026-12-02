use serde::{Deserialize, Serialize};

/// API proxies and shared flows are stored the same way.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BundleType {
    Proxy,
    SharedFlow,
}

impl BundleType {
    /// The collection name in management API paths: `apis` or `sharedflows`.
    pub fn collection(self) -> &'static str {
        match self {
            BundleType::Proxy => "apis",
            BundleType::SharedFlow => "sharedflows",
        }
    }

    pub fn bundle_kind(self) -> gw_core::ports::EntityKind {
        match self {
            BundleType::Proxy => gw_core::ports::EntityKind::ApiProxy,
            BundleType::SharedFlow => gw_core::ports::EntityKind::SharedFlow,
        }
    }

    pub fn revision_kind(self) -> gw_core::ports::EntityKind {
        match self {
            BundleType::Proxy => gw_core::ports::EntityKind::ProxyRevision,
            BundleType::SharedFlow => gw_core::ports::EntityKind::SharedFlowRevision,
        }
    }

    /// Where the bundle zip of a revision is kept in the blob store.
    pub fn blob_key(self, org: &str, name: &str, revision: &str) -> String {
        let collection = self.collection();
        format!("{org}/{collection}/{name}/revisions/{revision}.zip")
    }
}

/// An API proxy or shared flow (Apigee `ApiProxy` / `SharedFlow`).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Bundle {
    pub name: String,
    /// Every revision number, oldest first.
    pub revision: Vec<String>,
    pub latest_revision_id: String,
    pub meta_data: MetaData,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct MetaData {
    pub created_at: String,
    pub last_modified_at: String,
}

/// One imported revision (Apigee `ApiProxyRevision` /
/// `SharedFlowRevision`). `bundle` is the blob key of its zip.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Revision {
    pub name: String,
    pub revision: String,
    pub created_at: String,
    pub last_modified_at: String,
    pub basepaths: Vec<String>,
    pub policies: Vec<String>,
    pub proxies: Vec<String>,
    pub targets: Vec<String>,
    pub shared_flows: Vec<String>,
    #[serde(rename = "type")]
    pub kind: String,
    pub bundle: String,
}
