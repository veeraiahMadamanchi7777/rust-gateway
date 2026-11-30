use gw_core::{ConfigError, PolicyDef};
use gw_expr::Template;
use gw_kit::ElementReader;

const DEFAULT_METHODS: &str = "GET, POST, HEAD, OPTIONS";
const DEFAULT_HEADERS: &str = "Origin, Accept, X-Requested-With, Content-Type, \
    Access-Control-Request-Method, Access-Control-Request-Headers";
const HTTP_METHODS: [&str; 9] = [
    "GET", "HEAD", "POST", "PUT", "DELETE", "CONNECT", "OPTIONS", "TRACE", "PATCH",
];

pub struct CorsConfig {
    pub name: String,
    pub allow_origins: Template,
    pub allow_methods: Template,
    pub allow_headers: Template,
    pub expose_headers: Option<Template>,
    pub max_age: i64,
    pub allow_credentials: Option<bool>,
    pub generate_preflight_response: bool,
    pub ignore_unresolved: bool,
}

fn valid_methods(template: &Template) -> bool {
    let known =
        |method: &str| method == "*" || HTTP_METHODS.contains(&method.to_uppercase().as_str());
    !template.is_literal() || template.source().split(',').all(|m| known(m.trim()))
}

pub fn read(def: &PolicyDef) -> Result<CorsConfig, ConfigError> {
    let reader = ElementReader::new(&def.name, &def.config);
    let or_default = |child: &str, default: &str| {
        let parsed = Template::parse(reader.text(child).unwrap_or(default));
        parsed.map_err(|e| reader.error(child, &e.message))
    };
    let allow_origins = reader
        .template("AllowOrigins")?
        .ok_or_else(|| reader.error("AllowOrigins", "is required (MissingAllowOrigins)"))?;
    let allow_methods = or_default("AllowMethods", DEFAULT_METHODS)?;
    if !valid_methods(&allow_methods) {
        let problem = "names a method that is not an HTTP method (InvalidHTTPMethods)";
        return Err(reader.error("AllowMethods", problem));
    }
    let max_age = reader
        .integer("MaxAge")
        .map_err(|_| reader.error("MaxAge", "is not a number (InvalidMaxAge)"))?;
    let credentials = reader.text("AllowCredentials").is_some();
    Ok(CorsConfig {
        name: def.name.clone(),
        allow_origins,
        allow_methods,
        allow_headers: or_default("AllowHeaders", DEFAULT_HEADERS)?,
        expose_headers: reader.template("ExposeHeaders")?,
        max_age: max_age.unwrap_or(1800),
        allow_credentials: match credentials {
            true => Some(reader.bool("AllowCredentials", false)?),
            false => None,
        },
        generate_preflight_response: reader.bool("GeneratePreflightResponse", true)?,
        ignore_unresolved: reader.bool("IgnoreUnresolvedVariables", true)?,
    })
}
