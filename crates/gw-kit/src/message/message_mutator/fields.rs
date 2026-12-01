use super::MutateError;
use crate::message::variable_writer::set_pair;
use crate::{form, render_checked, ElementReader};
use gw_core::{ConfigError, Message, Variables};
use gw_expr::Template;

type Templates = Vec<(String, Template)>;
type Pairs = Vec<(String, String)>;

/// The named values under `<Add>` or `<Set>`: headers, query parameters
/// and form parameters, each value a message template.
#[derive(Default)]
pub struct Fields {
    headers: Templates,
    query: Templates,
    form: Templates,
}

/// `Fields` with every template rendered.
#[derive(Default)]
pub struct Rendered {
    headers: Pairs,
    query: Pairs,
    form: Pairs,
}

impl Fields {
    pub fn parse(reader: ElementReader<'_>) -> Result<Self, ConfigError> {
        Ok(Fields {
            headers: entries(reader, "Headers", "Header")?,
            query: entries(reader, "QueryParams", "QueryParam")?,
            form: entries(reader, "FormParams", "FormParam")?,
        })
    }

    pub fn render(&self, vars: &dyn Variables, lenient: bool) -> Result<Rendered, MutateError> {
        let render = |list: &Templates| -> Result<Pairs, MutateError> {
            list.iter()
                .map(|(name, template)| {
                    render_checked(template, vars, lenient)
                        .map(|value| (name.clone(), value))
                        .map_err(MutateError::UnresolvedVariable)
                })
                .collect()
        };
        Ok(Rendered {
            headers: render(&self.headers)?,
            query: render(&self.query)?,
            form: render(&self.form)?,
        })
    }
}

/// The items of a group (`<Headers><Header/></Headers>`) and items
/// written directly under the action (`<Add><FormParam/></Add>`).
fn entries(
    reader: ElementReader<'_>,
    group: &str,
    item: &'static str,
) -> Result<Templates, ConfigError> {
    let grouped = reader.child(group);
    let inner = grouped.map(|g| g.element().children_named(item).collect::<Vec<_>>());
    let direct = reader.element().children_named(item);
    let mut out = Vec::new();
    for entry in inner.unwrap_or_default().into_iter().chain(direct) {
        let name = entry
            .attr("name")
            .ok_or_else(|| reader.error(item, "needs a `name` attribute"))?;
        let template = Template::parse(&entry.text).map_err(|e| reader.error(item, &e.message))?;
        out.push((name.to_string(), template));
    }
    Ok(out)
}

impl Rendered {
    /// Append values, keeping what the message already has. Query and
    /// form parameters have no effect on a response.
    pub fn add_to(&self, message: &mut Message, response: bool) {
        for (name, value) in &self.headers {
            message.headers.add(name, value);
        }
        if response {
            return;
        }
        message.query.extend(self.query.iter().cloned());
        if !self.form.is_empty() {
            let mut pairs = form::read(message);
            pairs.extend(self.form.iter().cloned());
            form::write(message, &pairs);
        }
    }

    /// Replace values of the same name. Query and form parameters have no
    /// effect on a response.
    pub fn set_on(&self, message: &mut Message, response: bool) {
        for (name, value) in &self.headers {
            message.headers.set(name, value);
        }
        if response {
            return;
        }
        for (name, value) in &self.query {
            set_pair(&mut message.query, name, value);
        }
        if !self.form.is_empty() {
            let mut pairs = form::read(message);
            for (name, value) in &self.form {
                set_pair(&mut pairs, name, value);
            }
            form::write(message, &pairs);
        }
    }
}
