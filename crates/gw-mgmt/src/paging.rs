//! Paging with `startKey` and `count`, as Apigee's older list resources
//! (API products, developers, apps) take it. The newer `pageSize` /
//! `pageToken` form is not implemented yet.

use serde::Deserialize;

/// `startKey` and `count`. Apigee sends `count` as a string or a number.
#[derive(Debug, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct StartCount {
    pub start_key: Option<String>,
    pub count: Option<String>,
}

impl StartCount {
    /// The items from the one named `startKey` on (it is included, as in
    /// Apigee's example), at most `count` of them and never over `limit`.
    pub fn apply<T>(&self, items: Vec<T>, name: impl Fn(&T) -> &str, limit: usize) -> Vec<T> {
        let start = match &self.start_key {
            Some(key) => items.iter().position(|i| name(i) == key),
            None => Some(0),
        };
        let count = self.count.as_ref().and_then(|c| c.trim().parse().ok());
        let count: usize = count.unwrap_or(limit).min(limit);
        let Some(start) = start else {
            return Vec::new();
        };
        items.into_iter().skip(start).take(count).collect()
    }
}
