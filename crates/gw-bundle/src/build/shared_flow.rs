use super::steps::steps;
use super::Res;
use crate::model::SharedFlow;
use gw_core::Element;

/// A `<SharedFlow>` file from `sharedflowbundle/sharedflows/`.
pub fn build(el: &Element) -> Res<SharedFlow> {
    Ok(SharedFlow {
        name: el.attr("name").unwrap_or_default().to_string(),
        steps: steps(el)?,
    })
}
