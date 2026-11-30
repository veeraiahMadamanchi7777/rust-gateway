//! A client for the management API, used by `deploy` and `apply`.

use reqwest::{Client, Method};
use serde_json::Value;

#[derive(clap::Args, Clone)]
pub struct Target {
    /// The management API, such as http://127.0.0.1:9080.
    #[arg(long, default_value = "http://127.0.0.1:9080")]
    pub url: String,
    #[arg(long)]
    pub org: String,
    /// The admin token; defaults to the GW_ADMIN_TOKEN variable.
    #[arg(long, env = "GW_ADMIN_TOKEN", hide_env_values = true)]
    pub token: String,
}

pub struct MgmtClient {
    base: String,
    token: String,
    http: Client,
}

pub type Reply = (u16, Value);

impl MgmtClient {
    pub fn new(target: &Target) -> Self {
        let base = format!(
            "{}/v1/organizations/{}",
            target.url.trim_end_matches('/'),
            target.org
        );
        MgmtClient {
            base,
            token: target.token.clone(),
            http: Client::new(),
        }
    }

    async fn send(&self, request: reqwest::RequestBuilder) -> Result<Reply, String> {
        let response = request
            .bearer_auth(&self.token)
            .send()
            .await
            .map_err(|e| e.to_string())?;
        let status = response.status().as_u16();
        let text = response.text().await.map_err(|e| e.to_string())?;
        Ok((
            status,
            serde_json::from_str(&text).unwrap_or(Value::String(text)),
        ))
    }

    pub async fn call(
        &self,
        method: Method,
        path: &str,
        body: Option<&Value>,
    ) -> Result<Reply, String> {
        let mut request = self.http.request(method, format!("{}{path}", self.base));
        if let Some(body) = body {
            request = request.json(body);
        }
        self.send(request).await
    }

    /// Import a bundle zip as a new revision (multipart field `file`).
    pub async fn import(
        &self,
        collection: &str,
        name: &str,
        zip: Vec<u8>,
    ) -> Result<Reply, String> {
        let part = reqwest::multipart::Part::bytes(zip).file_name(format!("{name}.zip"));
        let form = reqwest::multipart::Form::new().part("file", part);
        let url = format!("{}/{collection}?action=import&name={name}", self.base);
        self.send(self.http.post(url).multipart(form)).await
    }

    /// Send bytes as the request body (`application/octet-stream`).
    pub async fn upload(
        &self,
        method: Method,
        path: &str,
        bytes: Vec<u8>,
    ) -> Result<Reply, String> {
        let request = self.http.request(method, format!("{}{path}", self.base));
        let request = request.header("content-type", "application/octet-stream");
        self.send(request.body(bytes)).await
    }

    /// Post a `multipart/form-data` body: file fields, then text fields.
    pub async fn form(
        &self,
        path: &str,
        files: Vec<(&'static str, Vec<u8>)>,
        texts: Vec<(&'static str, String)>,
    ) -> Result<Reply, String> {
        let mut form = reqwest::multipart::Form::new();
        for (field, bytes) in files {
            let part = reqwest::multipart::Part::bytes(bytes).file_name(field);
            form = form.part(field, part);
        }
        for (field, text) in texts {
            form = form.text(field, text);
        }
        let url = format!("{}{path}", self.base);
        self.send(self.http.post(url).multipart(form)).await
    }
}

/// A 2xx reply, or an error carrying the API's message.
pub fn ok(what: &str, (status, body): Reply) -> Result<Value, String> {
    if (200..300).contains(&status) {
        return Ok(body);
    }
    let message = body["error"]["message"].as_str().map(str::to_string);
    Err(format!(
        "{what}: {status} {}",
        message.unwrap_or_else(|| body.to_string())
    ))
}
