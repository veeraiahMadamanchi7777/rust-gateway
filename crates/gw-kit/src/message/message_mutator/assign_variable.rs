use super::{MutateError, Resources};
use crate::{render_checked, try_set_variable, ElementReader};
use gw_core::{ConfigError, MessageContext, Value, Variables};
use gw_expr::Template;
use std::sync::Arc;

/// An `<AssignVariable>` element. When several sources are given the
/// precedence is ResourceURL, Template, Ref, Value, PropertySetRef.
pub struct AssignVariable {
    name: String,
    source: Source,
}

enum Source {
    /// A bundle resource named by a message template, read when the policy
    /// runs.
    Resource(Template, Arc<Resources>),
    Template(Template),
    /// A variable that holds a message template, and the template to use
    /// when that variable is null.
    TemplateRef(String, Option<Template>),
    /// A variable to copy, with the literal to use when it is unset.
    Ref(String, Option<String>),
    Value(String),
    /// A property set and key named as `name.key` by a message template.
    PropertySet(Template, Arc<Resources>),
}

type Res<T> = Result<T, MutateError>;

impl AssignVariable {
    pub fn parse(
        reader: ElementReader<'_>,
        resources: &Arc<Resources>,
    ) -> Result<Self, ConfigError> {
        let name = reader.text("Name").map(str::trim).filter(|n| !n.is_empty());
        let invalid = "InvalidVariableName: <Name> is required and must not be empty";
        let name = name
            .ok_or_else(|| reader.error("Name", invalid))?
            .to_string();
        let value = reader.text("Value").map(str::to_string);
        let template_ref = reader.child("Template").and_then(|t| t.attr("ref"));
        let source = if reader.text("ResourceURL").is_some() {
            let url = reader
                .template("ResourceURL")?
                .expect("ResourceURL has text");
            Source::Resource(url, Arc::clone(resources))
        } else if let Some(variable) = template_ref {
            Source::TemplateRef(variable.to_string(), reader.template("Template")?)
        } else if let Some(template) = reader.template("Template")? {
            Source::Template(template)
        } else if let Some(variable) = reader.text("Ref") {
            Source::Ref(variable.to_string(), value)
        } else if let (None, Some(names)) = (&value, reader.template("PropertySetRef")?) {
            Source::PropertySet(names, Arc::clone(resources))
        } else {
            Source::Value(value.unwrap_or_default())
        };
        Ok(AssignVariable { name, source })
    }

    pub fn apply(&self, ctx: &mut MessageContext, lenient: bool) -> Res<()> {
        let failed = MutateError::SetVariableFailed;
        let render = |t: &Template, ctx: &MessageContext| render_checked(t, ctx, lenient);
        let value = match &self.source {
            Source::Value(text) => Value::from(text.as_str()),
            Source::Resource(url, resources) => resource(ctx, url, resources, lenient)?,
            Source::PropertySet(names, resources) => {
                match property(ctx, names, resources, lenient)? {
                    Some(value) => value,
                    None => return Ok(()),
                }
            }
            Source::Template(template) => Value::Str(render(template, ctx).map_err(failed)?),
            Source::TemplateRef(variable, fallback) => {
                let held = ctx.get(variable).filter(|v| !v.is_null());
                let template = match (held, fallback) {
                    (Some(text), _) => Template::parse(&text.to_string())
                        .map_err(|e| failed(format!("{variable}: {}", e.message)))?,
                    (None, Some(fallback)) => fallback.clone(),
                    (None, None) if lenient => return Ok(()),
                    (None, None) => return Err(failed(variable.clone())),
                };
                Value::Str(render(&template, ctx).map_err(failed)?)
            }
            Source::Ref(variable, fallback) => match (ctx.get(variable), fallback) {
                (Some(value), _) if !value.is_null() => value,
                (_, Some(text)) => Value::from(text.as_str()),
                _ if lenient => return Ok(()),
                _ => return Err(failed(variable.clone())),
            },
        };
        let set = try_set_variable(ctx, &self.name, value);
        set.map_err(|refused| MutateError::SetVariableFailed(refused.0))
    }
}

/// The text of a resource named as `jsc://settings.json`. A missing one
/// is null when unresolved variables are ignored, else SetVariableFailed.
fn resource(
    ctx: &MessageContext,
    url: &Template,
    resources: &Resources,
    lenient: bool,
) -> Res<Value> {
    let url = render_checked(url, ctx, lenient).map_err(MutateError::SetVariableFailed)?;
    let path = url.replacen("://", "/", 1);
    match resources.get(&path) {
        Some(bytes) => Ok(Value::from(String::from_utf8_lossy(bytes).as_ref())),
        None if lenient => Ok(Value::Null),
        None => Err(MutateError::SetVariableFailed(url)),
    }
}

/// The value a `<PropertySetRef>` names. A set or key that is not there
/// assigns nothing when unresolved variables are ignored, else
/// SetVariableFailed.
fn property(
    ctx: &MessageContext,
    names: &Template,
    resources: &Resources,
    lenient: bool,
) -> Res<Option<Value>> {
    let names = render_checked(names, ctx, lenient).map_err(MutateError::SetVariableFailed)?;
    let found = names
        .split_once('.')
        .and_then(|(set, key)| super::property_set::lookup(resources, set.trim(), key.trim()));
    match found {
        Some(text) => Ok(Some(Value::Str(text))),
        None if lenient => Ok(None),
        None => Err(MutateError::SetVariableFailed(names)),
    }
}
