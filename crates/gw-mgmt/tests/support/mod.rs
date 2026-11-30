//! A management API on a random port, over memory stores.
#![allow(dead_code)]

use gw_mgmt::MgmtState;
use gw_testkit::TestServices;
use reqwest::{Client, Method, RequestBuilder};
use serde_json::Value;
use std::path::Path;

pub const ORG: &str = "acme";
pub const TOKEN: &str = "admin-secret";

pub struct Api {
    pub base: String,
    pub test: TestServices,
    client: Client,
    _task: tokio::task::JoinHandle<()>,
}

pub fn example_zip(name: &str) -> Vec<u8> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../examples")
        .join(name);
    gw_bundle::zip_directory(dir).unwrap()
}

impl Api {
    pub async fn start() -> Api {
        let test = TestServices::for_env(ORG, "test");
        let stores = &test.stores;
        let state = MgmtState::new(ORG, stores.entities.clone(), stores.blobs.clone(), TOKEN);
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let base = format!(
            "http://{}/v1/organizations/{ORG}",
            listener.local_addr().unwrap()
        );
        let task = gw_mgmt::serve(listener, state);
        Api {
            base,
            test,
            client: Client::new(),
            _task: task,
        }
    }

    pub fn request(&self, method: Method, path: &str) -> RequestBuilder {
        let url = format!("{}{path}", self.base);
        self.client.request(method, url).bearer_auth(TOKEN)
    }

    /// Send and return the status and the JSON body (null when empty).
    pub async fn send(&self, request: RequestBuilder) -> (u16, Value) {
        let response = request.send().await.unwrap();
        let status = response.status().as_u16();
        let text = response.text().await.unwrap();
        (status, serde_json::from_str(&text).unwrap_or(Value::Null))
    }

    pub async fn call(&self, method: Method, path: &str, body: Option<Value>) -> (u16, Value) {
        let mut request = self.request(method, path);
        if let Some(body) = body {
            request = request.json(&body);
        }
        self.send(request).await
    }

    pub async fn import(&self, collection: &str, name: &str, zip: Vec<u8>) -> (u16, Value) {
        let part = reqwest::multipart::Part::bytes(zip).file_name("bundle.zip");
        let form = reqwest::multipart::Form::new().part("file", part);
        let path = format!("/{collection}?action=import&name={name}");
        self.send(self.request(Method::POST, &path).multipart(form))
            .await
    }

    pub async fn environment(&self, env: &str) {
        let body = serde_json::json!({ "name": env });
        let (status, _) = self.call(Method::POST, "/environments", Some(body)).await;
        assert_eq!(status, 200);
    }
}
