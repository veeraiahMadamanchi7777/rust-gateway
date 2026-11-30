use super::config::CorsConfig;
use super::{listed, VARS};
use gw_core::MessageContext;

/// What the policy worked out about one cross-origin request.
pub(super) struct Decision {
    pub origin: String,
    pub method: String,
    pub headers: String,
    pub origins: String,
    pub allow_methods: String,
    pub allow_headers: String,
    pub expose: String,
    pub preflight: bool,
    pub origin_allowed: bool,
}

impl Decision {
    pub fn accepted(&self) -> bool {
        let mut wanted = self
            .headers
            .split(',')
            .map(str::trim)
            .filter(|h| !h.is_empty());
        self.preflight
            && self.origin_allowed
            && listed(&self.allow_methods, &self.method)
            && wanted.all(|h| listed(&self.allow_headers, h))
    }

    pub fn record(&self, ctx: &mut MessageContext, config: &CorsConfig) {
        let allow_origin = if self.origin_allowed {
            self.origin.as_str()
        } else {
            ""
        };
        let texts = [
            ("allow.headers", self.allow_headers.as_str()),
            ("allow.methods", self.allow_methods.as_str()),
            ("allow.origin", allow_origin),
            ("allow.origins.list", self.origins.as_str()),
            ("expose.headers", self.expose.as_str()),
            ("request.headers", self.headers.as_str()),
            ("request.method", self.method.as_str()),
            ("request.origin", self.origin.as_str()),
            (
                "request.type",
                if self.preflight {
                    "PRE_FLIGHT"
                } else {
                    "ACTUAL"
                },
            ),
        ];
        for (name, value) in texts {
            ctx.set(&format!("{VARS}.{name}"), value);
        }
        ctx.set(&format!("{VARS}.max.age"), config.max_age);
        ctx.set(&format!("{VARS}.preflight.accepted"), self.accepted());
        if let Some(credentials) = config.allow_credentials {
            ctx.set(&format!("{VARS}.allow.credentials"), credentials);
        }
    }
}
