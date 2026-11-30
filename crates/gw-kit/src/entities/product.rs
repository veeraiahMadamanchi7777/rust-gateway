use super::Attribute;
use serde::{Deserialize, Serialize};

/// An API product (Apigee `ApiProduct`): which proxies, paths and methods
/// a credential may call, and the quota it is given.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ApiProduct {
    pub name: String,
    pub display_name: String,
    /// Environments the product is available in; empty means all.
    pub environments: Vec<String>,
    /// Proxy names the product covers when it has no `operationGroup`;
    /// empty means any proxy.
    pub proxies: Vec<String>,
    /// Resource paths, matched against the path after the proxy base
    /// path: `/` and `/**` match everything, `*` one path element, `**`
    /// any number. Empty means any path.
    pub api_resources: Vec<String>,
    pub scopes: Vec<String>,
    pub attributes: Vec<Attribute>,
    /// Product quota: allowed count, interval and time unit, as strings.
    pub quota: String,
    pub quota_interval: String,
    pub quota_time_unit: String,
    /// `PROXY` shares one counter per proxy; `PRODUCT` one per product.
    pub quota_counter_scope: String,
    /// When present, replaces `proxies` and `apiResources`.
    pub operation_group: Option<OperationGroup>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct OperationGroup {
    pub operation_configs: Vec<OperationConfig>,
    pub operation_config_type: String,
}

/// The operations a product allows on one proxy.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct OperationConfig {
    /// The proxy name.
    pub api_source: String,
    pub operations: Vec<Operation>,
    /// Overrides the product quota for these operations.
    pub quota: Option<OperationQuota>,
    pub attributes: Vec<Attribute>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Operation {
    /// A resource path, matched like `apiResources`.
    pub resource: String,
    /// HTTP methods; empty means all.
    pub methods: Vec<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct OperationQuota {
    pub limit: String,
    pub interval: String,
    pub time_unit: String,
}
