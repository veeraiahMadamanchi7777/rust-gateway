//! Named values picked by index (`h3.2`) in lists of pairs: headers,
//! query parameters and form parameters.

use super::selection::{same, Pick};

pub type Pairs = Vec<(String, String)>;

/// The N-th value of a name.
pub fn nth(pairs: &[(String, String)], pick: &Pick, ignore_case: bool) -> Option<String> {
    let index = pick.index?;
    let mut values = pairs
        .iter()
        .filter(|(n, _)| same(n, &pick.name, ignore_case));
    values.nth(index - 1).map(|(_, v)| v.clone())
}

/// Remove the N-th value of a name, keeping the others.
pub fn remove_nth(pairs: &mut Pairs, pick: &Pick, ignore_case: bool) {
    let Some(index) = pick.index else { return };
    let mut seen = 0;
    pairs.retain(|(n, _)| {
        if !same(n, &pick.name, ignore_case) {
            return true;
        }
        seen += 1;
        seen != index
    });
}

pub fn headers_to_pairs(headers: &gw_core::Headers) -> Pairs {
    let pairs = headers.iter().map(|(n, v)| (n.to_string(), v.to_string()));
    pairs.collect()
}

pub fn pairs_to_headers(pairs: &Pairs, headers: &mut gw_core::Headers) {
    headers.clear();
    for (name, value) in pairs {
        headers.add(name, value);
    }
}
