use crate::headers::Headers;

/// An HTTP message: a request or a response. One type serves both so that
/// policies that work on "a message" need no special cases.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Message {
    /// Request only.
    pub verb: String,
    /// Request only: the path without the query string.
    pub path: String,
    /// Request only: query parameters in order.
    pub query: Vec<(String, String)>,
    /// Response only.
    pub status: u16,
    /// Response only.
    pub reason: String,
    pub headers: Headers,
    pub body: Vec<u8>,
}

impl Message {
    pub fn request(verb: &str, path: &str) -> Self {
        Message {
            verb: verb.to_string(),
            path: path.to_string(),
            ..Default::default()
        }
    }

    pub fn response(status: u16) -> Self {
        Message {
            status,
            ..Default::default()
        }
    }

    pub fn query_param(&self, name: &str) -> Option<&str> {
        self.query
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, v)| v.as_str())
    }

    /// The body as text; bytes that are not UTF-8 are replaced.
    pub fn content(&self) -> String {
        String::from_utf8_lossy(&self.body).into_owned()
    }

    /// The path with its query string, as sent on the request line.
    pub fn uri(&self) -> String {
        if self.query.is_empty() {
            return self.path.clone();
        }
        let pairs: Vec<String> = self.query.iter().map(|(n, v)| format!("{n}={v}")).collect();
        format!("{}?{}", self.path, pairs.join("&"))
    }
}
