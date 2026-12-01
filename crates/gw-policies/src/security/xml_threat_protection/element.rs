//! The checks on one element: its name, attributes, namespace
//! definitions and children.

use super::limits::{Counted, Limit, Limits};
use super::start_tag::definitions;
use roxmltree::{Node, NodeType};

/// The reason a limit is broken, as it appears in the fault string.
pub type Check = Result<(), &'static str>;

pub fn within(limit: Limit, actual: usize, reason: &'static str) -> Check {
    match limit {
        Some(limit) if actual > limit => Err(reason),
        _ => Ok(()),
    }
}

/// Lengths are in characters.
pub fn length(text: &str) -> usize {
    text.chars().count()
}

fn attributes(node: Node, limits: &Limits) -> Check {
    // The parser keeps namespace definitions apart, so they are not
    // counted as attributes.
    let count = node.attributes().len();
    let limit = limits.structure.attribute_count;
    within(limit, count, "Exceeded attribute count per element")?;
    for attribute in node.attributes() {
        let (name, value) = (length(attribute.name()), length(attribute.value()));
        let limit = limits.names.attribute;
        within(limit, name, "Exceeded attribute name length")?;
        let limit = limits.values.attribute;
        within(limit, value, "Exceeded attribute value length")?;
    }
    Ok(())
}

fn namespaces(node: Node, limits: &Limits) -> Check {
    let source = &node.document().input_text()[node.range()];
    let defined = definitions(source);
    let limit = limits.structure.namespace_count;
    within(limit, defined.len(), "Exceeded namespace count per element")?;
    for definition in defined {
        let prefix = Some(definition.prefix).filter(|p| !p.is_empty());
        // The parser's value has character references resolved.
        let uri = node.lookup_namespace_uri(prefix).unwrap_or(definition.uri);
        let limit = limits.names.namespace_prefix;
        let prefix = length(definition.prefix);
        within(limit, prefix, "Exceeded namespace prefix length")?;
        let limit = limits.values.namespace_uri;
        within(limit, length(uri), "Exceeded namespace URI length")?;
    }
    Ok(())
}

/// Whether `<ChildCount>` counts this child. Text that is only
/// whitespace (the indentation between elements) is never counted.
fn counted(child: &Node, counted: &Counted) -> bool {
    match child.node_type() {
        NodeType::Element => counted.elements,
        NodeType::Comment => counted.comments,
        NodeType::PI => counted.processing_instructions,
        NodeType::Text => counted.text && !child.text().unwrap_or_default().trim().is_empty(),
        NodeType::Root => false,
    }
}

fn children(node: Node, limits: &Limits) -> Check {
    let Some(limit) = limits.structure.child_count else {
        return Ok(());
    };
    let kinds = &limits.structure.counted;
    let count = node.children().filter(|c| counted(c, kinds)).count();
    within(Some(limit), count, "Exceeded child count")
}

/// Every check on an element at `depth` (1 for the root element).
pub fn check(node: Node, depth: usize, limits: &Limits) -> Check {
    let name = length(node.tag_name().name());
    within(limits.names.element, name, "Exceeded element name length")?;
    within(limits.structure.node_depth, depth, "Exceeded node depth")?;
    attributes(node, limits)?;
    namespaces(node, limits)?;
    children(node, limits)
}
