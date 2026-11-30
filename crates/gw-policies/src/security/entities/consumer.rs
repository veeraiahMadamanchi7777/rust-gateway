use serde::{Deserialize, Serialize};

/// A custom attribute, as Apigee writes them: `{"name": .., "value": ..}`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Attribute {
    pub name: String,
    pub value: String,
}

/// One API product a credential may use.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ProductRef {
    pub apiproduct: String,
    /// `approved`, `pending` or `revoked`.
    pub status: String,
}

/// An app's key and secret (Apigee `DeveloperAppKey`), plus `appId` to
/// find the app, since records here are not nested inside their app.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Credential {
    pub consumer_key: String,
    pub consumer_secret: String,
    /// `approved` or `revoked`.
    pub status: String,
    pub app_id: String,
    /// Epoch milliseconds.
    pub issued_at: i64,
    /// Epoch milliseconds; zero or negative means the key never expires.
    pub expires_at: i64,
    pub api_products: Vec<ProductRef>,
    pub attributes: Vec<Attribute>,
    pub scopes: Vec<String>,
}

/// A developer app (Apigee `DeveloperApp`).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct App {
    pub app_id: String,
    pub name: String,
    /// `approved` or `revoked`.
    pub status: String,
    pub developer_id: String,
    pub callback_url: String,
    pub app_family: String,
    pub attributes: Vec<Attribute>,
    pub scopes: Vec<String>,
}

/// An app developer (Apigee `Developer`).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Developer {
    pub developer_id: String,
    pub email: String,
    pub first_name: String,
    pub last_name: String,
    pub user_name: String,
    /// `active` or `inactive`.
    pub status: String,
    pub attributes: Vec<Attribute>,
}
