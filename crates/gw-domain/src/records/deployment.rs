use super::BundleType;
use serde::{Deserialize, Serialize};

/// A revision deployed to an environment (Apigee `Deployment`). For a
/// shared flow `apiProxy` holds the shared flow's name, as in Apigee.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Deployment {
    pub environment: String,
    pub api_proxy: String,
    pub revision: String,
    pub deploy_start_time: String,
    /// Always `READY` here: a deployment is in service as soon as each
    /// instance has rebuilt its snapshot.
    pub state: String,
}

impl Deployment {
    /// The record name for the deployment of `name` in its environment.
    pub fn record_name(kind: BundleType, name: &str) -> String {
        format!("{}.{name}", kind.collection())
    }

    /// The kind and bundle name a record name stands for.
    pub fn parse_name(record: &str) -> Option<(BundleType, &str)> {
        let (collection, name) = record.split_once('.')?;
        match collection {
            "apis" => Some((BundleType::Proxy, name)),
            "sharedflows" => Some((BundleType::SharedFlow, name)),
            _ => None,
        }
    }
}
