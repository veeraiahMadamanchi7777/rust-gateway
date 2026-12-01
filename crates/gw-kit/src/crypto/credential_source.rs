use gw_core::{Message, MessageContext, Variables};

/// Where a credential (API key, token, password) is read from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CredentialSource {
    /// Any flow variable, such as `request.queryparam.apikey`.
    Variable(String),
    /// A request header holding `<scheme> <credential>`, such as
    /// `Authorization: Bearer abc`. The scheme is matched without case.
    Scheme { header: String, scheme: String },
    /// A parameter of a form-encoded request body.
    FormParam(String),
}

impl CredentialSource {
    /// The `Authorization: Bearer <token>` header, the usual token source.
    pub fn bearer() -> Self {
        CredentialSource::Scheme {
            header: "Authorization".into(),
            scheme: "Bearer".into(),
        }
    }

    /// Interpret a variable name; `request.formparam.x` reads the form body.
    pub fn variable(name: &str) -> Self {
        match name.strip_prefix("request.formparam.") {
            Some(param) => CredentialSource::FormParam(param.to_string()),
            None => CredentialSource::Variable(name.to_string()),
        }
    }

    /// The credential, or `None` when it is absent or empty.
    pub fn read(&self, ctx: &MessageContext) -> Option<String> {
        let found = match self {
            CredentialSource::Variable(name) => ctx.get(name).map(|v| v.to_string()),
            CredentialSource::Scheme { header, scheme } => ctx
                .request
                .headers
                .get(header)
                .and_then(|value| strip_scheme(value, scheme)),
            CredentialSource::FormParam(name) => form_param(&ctx.request, name),
        };
        found.filter(|value| !value.is_empty())
    }
}

/// `Bearer abc` -> `abc`, when the scheme matches.
pub fn strip_scheme(value: &str, scheme: &str) -> Option<String> {
    let (found, rest) = value.trim().split_once(' ')?;
    found
        .eq_ignore_ascii_case(scheme)
        .then(|| rest.trim().to_string())
}

/// The parameters of an `application/x-www-form-urlencoded` body.
pub fn form_params(message: &Message) -> Vec<(String, String)> {
    message
        .content()
        .split('&')
        .filter(|pair| !pair.is_empty())
        .map(|pair| {
            let (name, value) = pair.split_once('=').unwrap_or((pair, ""));
            (url_decode(name), url_decode(value))
        })
        .collect()
}

pub fn form_param(message: &Message, name: &str) -> Option<String> {
    form_params(message)
        .into_iter()
        .find(|(n, _)| n == name)
        .map(|(_, v)| v)
}

fn url_decode(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        let hex = bytes
            .get(i + 1..i + 3)
            .and_then(|h| std::str::from_utf8(h).ok());
        match (bytes[i], hex.and_then(|h| u8::from_str_radix(h, 16).ok())) {
            (b'%', Some(byte)) => {
                out.push(byte);
                i += 2;
            }
            (b'+', _) => out.push(b' '),
            (other, _) => out.push(other),
        }
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}
