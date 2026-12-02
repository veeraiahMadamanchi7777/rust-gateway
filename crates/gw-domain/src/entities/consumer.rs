use super::lenient;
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

/// An app's key and secret (Apigee `DeveloperAppKey`), as found in the
/// app's `credentials` list.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Credential {
    pub consumer_key: String,
    pub consumer_secret: String,
    /// `approved` or `revoked`.
    pub status: String,
    /// Epoch milliseconds.
    #[serde(deserialize_with = "lenient::int")]
    pub issued_at: i64,
    /// Epoch milliseconds; zero or negative means the key never expires.
    #[serde(deserialize_with = "lenient::int")]
    pub expires_at: i64,
    pub api_products: Vec<ProductRef>,
    pub attributes: Vec<Attribute>,
    pub scopes: Vec<String>,
}

/// A developer app (Apigee `DeveloperApp`), with its keys nested.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct App {
    pub app_id: String,
    pub name: String,
    /// `approved` or `revoked`.
    pub status: String,
    pub developer_id: String,
    /// Set on the mirror of an AppGroup app, which has no developer.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub app_group: String,
    pub callback_url: String,
    pub app_family: String,
    pub attributes: Vec<Attribute>,
    pub scopes: Vec<String>,
    pub credentials: Vec<Credential>,
    /// Epoch milliseconds, written by the management API.
    #[serde(deserialize_with = "lenient::int")]
    pub created_at: i64,
    #[serde(deserialize_with = "lenient::int")]
    pub last_modified_at: i64,
}

impl App {
    pub fn credential(&self, consumer_key: &str) -> Option<&Credential> {
        self.credentials
            .iter()
            .find(|c| c.consumer_key == consumer_key)
    }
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
    /// The names of the developer's apps.
    pub apps: Vec<String>,
    #[serde(deserialize_with = "lenient::int")]
    pub created_at: i64,
    #[serde(deserialize_with = "lenient::int")]
    pub last_modified_at: i64,
}

/// The record that finds an app by one of its consumer keys. Not an
/// Apigee resource: the management API keeps it in step with the app.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct KeyIndex {
    pub consumer_key: String,
    pub app_id: String,
}
