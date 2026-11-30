use super::{MutateError, Resources};
use crate::{render_checked, set_variable, ElementReader};
use gw_core::{ConfigError, MessageContext, Value, Variables};
use gw_expr::Template;

/// An `<AssignVariable>` element. When several sources are given the
/// precedence is ResourceURL, Template, Ref, Value.
pub struct AssignVariable {
    name: String,
    source: Source,
}

enum Source {
    /// The text of a bundle resource, read when the policy is built.
    Resource(String),
    Template(Template),
    /// A variable that holds a message template.
    TemplateRef(String),
    /// A variable to copy, with the literal to use when it is unset.
    Ref(String, Option<String>),
    Value(String),
}

impl AssignVariable {
    pub fn parse(reader: ElementReader<'_>, resources: &Resources) -> Result<Self, ConfigError> {
        let name = reader.required("Name")?.to_string();
        let value = reader.text("Value").map(str::to_string);
        let template_ref = reader.child("Template").and_then(|t| t.attr("ref"));
        let source = if let Some(url) = reader.text("ResourceURL") {
            Source::Resource(resource(reader, url, resources)?)
        } else if let Some(variable) = template_ref {
            Source::TemplateRef(variable.to_string())
        } else if let Some(template) = reader.template("Template")? {
            Source::Template(template)
        } else if let Some(variable) = reader.text("Ref") {
            Source::Ref(variable.to_string(), value)
        } else {
            Source::Value(value.unwrap_or_default())
        };
        Ok(AssignVariable { name, source })
    }

    pub fn apply(&self, ctx: &mut MessageContext, lenient: bool) -> Result<(), MutateError> {
        let unresolved = MutateError::UnresolvedVariable;
        let value = match &self.source {
            Source::Resource(text) | Source::Value(text) => Value::from(text.as_str()),
            Source::Template(template) => {
                Value::Str(render_checked(template, ctx, lenient).map_err(unresolved)?)
            }
            Source::TemplateRef(variable) => {
                let text = ctx.get(variable).map(|v| v.to_string()).unwrap_or_default();
                let template = Template::parse(&text).map_err(|e| unresolved(e.message))?;
                Value::Str(render_checked(&template, ctx, lenient).map_err(unresolved)?)
            }
            Source::Ref(variable, fallback) => match (ctx.get(variable), fallback) {
                (Some(value), _) => value,
                (None, Some(text)) => Value::from(text.as_str()),
                (None, None) if lenient => return Ok(()),
                (None, None) => return Err(unresolved(variable.clone())),
            },
        };
        set_variable(ctx, &self.name, value);
        Ok(())
    }
}

/// The text of a resource named as `jsc://settings.json`.
fn resource(
    reader: ElementReader<'_>,
    url: &str,
    resources: &Resources,
) -> Result<String, ConfigError> {
    let path = url.replacen("://", "/", 1);
    resources
        .get(&path)
        .map(|bytes| String::from_utf8_lossy(bytes).into_owned())
        .ok_or_else(|| reader.error("ResourceURL", &format!("names a missing resource `{url}`")))
}
