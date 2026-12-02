use super::faults::deploy_error;
use super::faults::{Failure, EXECUTION_FAILED};
use super::var_type::VarType;
use gw_core::{ConfigError, Value, Variables};
use gw_kit::{ElementReader, XPath, XValue, XmlDoc};

/// A `<Variable>` under `<XMLPayload>`.
struct XmlVariable {
    name: String,
    kind: VarType,
    path: XPath,
}

/// The `<XMLPayload>` element.
pub struct XmlPayload {
    variables: Vec<XmlVariable>,
    /// `stopPayloadProcessing`: stop after one variable is populated.
    stop: bool,
}

/// The declared `(prefix, URI)` pairs of `<Namespaces>`.
fn namespaces(
    policy: &str,
    payload: ElementReader<'_>,
) -> Result<Vec<(String, String)>, ConfigError> {
    let mut out: Vec<(String, String)> = Vec::new();
    let declared = payload.child("Namespaces");
    for namespace in declared.iter().flat_map(|n| n.children("Namespace")) {
        let prefix = namespace.attr("prefix").map(str::trim).unwrap_or_default();
        let uri = namespace.element().text.as_str();
        if prefix.is_empty() {
            return Err(payload.error("Namespace", "needs a `prefix` attribute"));
        }
        if uri.is_empty() {
            let problem = format!("the namespace prefix `{prefix}` has no URI");
            return Err(deploy_error(
                policy,
                "NONEmptyPrefixMappedToEmptyURI",
                &problem,
            ));
        }
        if out.iter().any(|(known, _)| known == prefix) {
            let problem = format!("the namespace prefix `{prefix}` is defined more than once");
            return Err(deploy_error(policy, "DuplicatePrefix", &problem));
        }
        out.push((prefix.to_string(), uri.to_string()));
    }
    Ok(out)
}

fn variable(
    policy: &str,
    reader: ElementReader<'_>,
    namespaces: &[(String, String)],
) -> Result<XmlVariable, ConfigError> {
    let refuse = |name: &str, problem: String| deploy_error(policy, name, &problem);
    let name = reader.attr("name").map(str::trim).unwrap_or_default();
    if name.is_empty() {
        let problem = "a <Variable> in <XMLPayload> needs a `name` attribute";
        return Err(refuse("MissingName", problem.to_string()));
    }
    let Some(xpath) = reader.child("XPath") else {
        let problem = format!("the <Variable> `{name}` in <XMLPayload> has no <XPath>");
        return Err(refuse("NoXPathsToEvaluate", problem));
    };
    let text = xpath.element().text.as_str();
    if text.is_empty() {
        let problem = format!("the <XPath> of the <Variable> `{name}` is empty");
        return Err(refuse("EmptyXPathExpression", problem));
    }
    // Apigee documents boolean as the type of a Variable that names none.
    let kind = reader.attr("type").unwrap_or("boolean");
    let unknown = || reader.error("Variable", &format!("has the unknown type `{kind}`"));
    let kind = VarType::parse(kind).ok_or_else(unknown)?;
    let path = XPath::compile(text, namespaces)
        .map_err(|e| refuse("XPathCompilationFailed", format!("`{text}`: {e}")))?;
    if kind == VarType::Nodeset && !path.selects_nodes() {
        let problem =
            format!("the XPath `{text}` of the nodeset <Variable> `{name}` is not a node-set");
        return Err(refuse("CannotBeConvertedToNodeset", problem));
    }
    Ok(XmlVariable {
        name: name.to_string(),
        kind,
        path,
    })
}

pub fn parse(reader: ElementReader<'_>, policy: &str) -> Result<Option<XmlPayload>, ConfigError> {
    let Some(payload) = reader.child("XMLPayload") else {
        return Ok(None);
    };
    let namespaces = namespaces(policy, payload)?;
    let variables = payload
        .children("Variable")
        .map(|v| variable(policy, v, &namespaces))
        .collect::<Result<Vec<_>, _>>()?;
    if variables.is_empty() {
        let problem = "<XMLPayload> has no <Variable> with an <XPath>";
        return Err(deploy_error(policy, "NoXPathsToEvaluate", problem));
    }
    Ok(Some(XmlPayload {
        variables,
        stop: payload.element().bool_attr("stopPayloadProcessing", false),
    }))
}

impl XmlVariable {
    /// The value by the variable's type, converted as XPath 1.0 converts
    /// (`string()`, `boolean()`, `number()`); a nodeset is the XML of the
    /// selected nodes. `None` when the expression selected no node.
    fn value(&self, found: &XValue) -> Result<Option<Value>, Failure> {
        if found.is_empty_nodes() {
            return Ok(None);
        }
        let text = found.text();
        let value = match self.kind {
            VarType::String => Value::Str(text),
            VarType::Boolean => Value::Bool(found.boolean()),
            VarType::Nodeset => {
                let nodes = found.nodes().unwrap_or_default();
                Value::Str(nodes.iter().map(|n| n.xml.as_str()).collect())
            }
            number => number.cast_number(found.number(), &text)?,
        };
        Ok(Some(value))
    }
}

impl XmlPayload {
    /// Evaluate the XPath of every variable against the payload.
    pub fn extract(
        &self,
        text: &str,
        vars: &dyn Variables,
    ) -> Result<Vec<(String, Value)>, Failure> {
        let failed = |reason: &str| Failure::new(EXECUTION_FAILED, &[reason]);
        if text.trim().is_empty() {
            return Err(failed("the XML payload is empty"));
        }
        let document = XmlDoc::parse(text.trim()).map_err(|e| failed(&e))?;
        let mut out = Vec::new();
        for variable in &self.variables {
            if let Some(value) = variable.value(&variable.path.evaluate_with(&document, vars))? {
                out.push((variable.name.clone(), value));
                if self.stop {
                    break;
                }
            }
        }
        Ok(out)
    }
}
