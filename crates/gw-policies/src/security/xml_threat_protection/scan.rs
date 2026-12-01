//! Walks a parsed document in document order and stops at the first
//! node over a limit. The walk is a loop, so a deeply nested document
//! cannot exhaust the stack.

use super::element::{self, length, within, Check};
use super::limits::Limits;
use roxmltree::{Document, Node, NodeType};

/// The first limit a document breaks and the line the node starts on.
#[derive(Debug, PartialEq, Eq)]
pub struct Violation {
    pub reason: &'static str,
    pub line: u32,
}

fn processing_instruction(node: Node, limits: &Limits) -> Check {
    let Some(pi) = node.pi() else {
        return Ok(());
    };
    let (target, data) = (length(pi.target), length(pi.value.unwrap_or_default()));
    let limit = limits.names.pi_target;
    within(
        limit,
        target,
        "Exceeded processing instruction target length",
    )?;
    let limit = limits.values.pi_data;
    within(limit, data, "Exceeded processing instruction data length")
}

/// The check on a node; `depth` counts the elements down to it.
fn node_check(node: Node, depth: usize, limits: &Limits) -> Check {
    let text = node.text().unwrap_or_default();
    match node.node_type() {
        NodeType::Element => element::check(node, depth, limits),
        NodeType::Text => within(limits.values.text, length(text), "Exceeded text length"),
        // The comment's text, without the spaces around it.
        NodeType::Comment => {
            let comment = length(text.trim());
            within(limits.values.comment, comment, "Exceeded comment length")
        }
        NodeType::PI => processing_instruction(node, limits),
        NodeType::Root => Ok(()),
    }
}

pub fn scan(document: &Document, limits: &Limits) -> Result<(), Violation> {
    // The elements that are open around the node being looked at.
    let mut open = Vec::new();
    for node in document.root().descendants() {
        let parent = node.parent().map(|parent| parent.id());
        while open.last().is_some_and(|top| Some(*top) != parent) {
            open.pop();
        }
        if node.is_element() {
            open.push(node.id());
        }
        node_check(node, open.len(), limits).map_err(|reason| Violation {
            reason,
            line: document.text_pos_at(node.range().start).row,
        })?;
    }
    Ok(())
}
