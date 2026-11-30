use gw_core::Element;

/// An element as shown in messages and element paths: `Flow[forecast]`
/// when it has a `name` attribute, otherwise just `Request`.
pub fn describe(el: &Element) -> String {
    match el.attr("name") {
        Some(name) => format!("{}[{name}]", el.name),
        None => el.name.clone(),
    }
}
