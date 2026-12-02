//! `<XMLPayload>`: values selected by XPath 1.0 expressions, with the
//! namespace prefixes the policy declares.

use super::config::{Check, Target};
use super::patterns::{error, patterns};
use gw_core::{ConfigError, Variables};
use gw_kit::{ElementReader, XPath, XValue, XmlDoc};

/// What `<Type>` asks the result of the expression to be turned into.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum XType {
    /// `string`, the default: one value, the first in document order.
    Text,
    Boolean,
    /// `int` and `long`.
    Whole,
    /// `float` and `double`.
    Number,
    /// `nodeset`: every selected node is screened.
    Nodeset,
}

pub struct XmlQuery {
    xpath: XPath,
    kind: XType,
}

fn whole(number: f64) -> String {
    match number.is_finite() {
        true => format!("{}", number.trunc() as i64),
        false => XValue::Number(number).text(),
    }
}

impl XmlQuery {
    /// The texts to screen in an XML body; `Err` holds why the body could
    /// not be parsed.
    pub fn values(&self, body: &str, vars: &dyn Variables) -> Result<Vec<String>, String> {
        let document = XmlDoc::parse(body)?;
        let value = self.xpath.evaluate_with(&document, vars);
        let nodes = || value.nodes().unwrap_or_default().iter();
        Ok(match self.kind {
            XType::Nodeset => nodes().map(|node| node.text.clone()).collect(),
            XType::Text => vec![value.text()],
            XType::Boolean => vec![value.boolean().to_string()],
            XType::Whole => vec![whole(value.number())],
            XType::Number => vec![XValue::Number(value.number()).text()],
        })
    }
}

fn kind(path: &ElementReader) -> Result<XType, ConfigError> {
    Ok(match path.text("Type").unwrap_or("string") {
        "string" => XType::Text,
        "boolean" => XType::Boolean,
        "int" | "long" => XType::Whole,
        "float" | "double" => XType::Number,
        "nodeset" => XType::Nodeset,
        other => {
            let valid = "string, boolean, int, long, float, double, nodeset";
            let problem = format!("must be one of {valid}; found `{other}`");
            return Err(path.error("Type", &problem));
        }
    })
}

type Namespaces = Vec<(String, String)>;

fn namespaces(policy: &str, payload: &ElementReader) -> Result<Namespaces, ConfigError> {
    let mut declared: Namespaces = Vec::new();
    let holders = payload.children("Namespaces");
    for namespace in holders.flat_map(|holder| holder.children("Namespace")) {
        let prefix = namespace.attr("prefix").unwrap_or_default();
        let uri = namespace.element().text.as_str();
        if declared.iter().any(|(known, _)| known == prefix) {
            let detail = format!("Duplicate prefix {prefix}");
            return Err(error(policy, "DuplicatePrefix", &detail));
        }
        if !prefix.is_empty() && uri.is_empty() {
            let detail = format!("Non-empty prefix {prefix} cannot be mapped to empty uri");
            return Err(error(policy, "NONEmptyPrefixMappedToEmptyURI", &detail));
        }
        declared.push((prefix.to_string(), uri.to_string()));
    }
    Ok(declared)
}

fn check(policy: &str, path: ElementReader, spaces: &Namespaces) -> Result<Check, ConfigError> {
    let expression = path.text("Expression").unwrap_or_default();
    if expression.is_empty() {
        let detail = "Empty XPath expression";
        return Err(error(policy, "EmptyXPathExpression", detail));
    }
    let xpath = XPath::compile(expression, spaces).map_err(|reason| {
        let detail = format!("Failed to compile xpath {expression}. Context XPath: {reason}");
        error(policy, "XPathCompilationFailed", &detail)
    })?;
    let kind = kind(&path)?;
    if kind == XType::Nodeset && !xpath.selects_nodes() {
        let detail =
            format!("Result of xpath {expression} cannot be converted to nodeset. Context XPath");
        return Err(error(policy, "CannotBeConvertedToNodeset", &detail));
    }
    Ok(Check {
        target: Target::XPath(XmlQuery { xpath, kind }),
        patterns: patterns(policy, &path)?,
    })
}

/// The checks of one `<XMLPayload>`.
pub fn xml_checks(policy: &str, payload: &ElementReader) -> Result<Vec<Check>, ConfigError> {
    let spaces = namespaces(policy, payload)?;
    let paths = payload.children("XPath");
    paths.map(|path| check(policy, path, &spaces)).collect()
}
