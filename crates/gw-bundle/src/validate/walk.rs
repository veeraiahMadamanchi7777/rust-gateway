use crate::describe::describe;
use gw_core::Element;

/// Visit an element and everything below it, with each one's path from
/// the root, such as `ProxyEndpoint[default]/Flows/Flow[forecast]`.
pub fn walk(root: &Element, visit: &mut dyn FnMut(&str, &Element)) {
    descend(root, &describe(root), visit);
}

fn descend(el: &Element, path: &str, visit: &mut dyn FnMut(&str, &Element)) {
    visit(path, el);
    for child in &el.children {
        descend(child, &format!("{path}/{}", describe(child)), visit);
    }
}
