//! The two ways Apigee pages a list. Older resources (API products,
//! developers, apps) take `startKey` and `count`; newer ones (key value
//! entries, environment groups, AppGroups, debug sessions) take
//! `pageSize` and `pageToken` and answer with `nextPageToken`.

use serde::Deserialize;

/// `startKey` and `count`. Apigee sends `count` as a string or a number.
#[derive(Debug, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct StartCount {
    pub start_key: Option<String>,
    pub count: Option<String>,
}

impl StartCount {
    /// Whether either parameter was given (`expand` is then not valid on
    /// the resources that document it so).
    pub fn given(&self) -> bool {
        self.start_key.is_some() || self.count.is_some()
    }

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

/// `pageSize` and `pageToken`.
#[derive(Debug, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct PageQuery {
    pub page_size: Option<usize>,
    pub page_token: Option<String>,
}

impl PageQuery {
    /// One page and the token of the next: the name of its first item,
    /// `None` when this page is the last (the field is then omitted).
    pub fn apply<T>(
        &self,
        items: Vec<T>,
        name: impl Fn(&T) -> String,
        default: usize,
        max: usize,
    ) -> (Vec<T>, Option<String>) {
        let size = self
            .page_size
            .filter(|s| *s > 0)
            .unwrap_or(default)
            .min(max);
        let start = match &self.page_token {
            Some(token) if !token.is_empty() => items.iter().position(|i| &name(i) == token),
            _ => Some(0),
        };
        let Some(start) = start else {
            return (Vec::new(), None);
        };
        let mut rest = items.into_iter().skip(start);
        let page: Vec<T> = rest.by_ref().take(size).collect();
        (page, rest.next().map(|next| name(&next)))
    }
}
