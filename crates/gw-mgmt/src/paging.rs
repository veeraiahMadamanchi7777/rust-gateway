//! Paging with `startKey` and `count`, as Apigee's older list resources
//! (API products, developers, apps) take it, and the flags that go with
//! it. The `pageSize` / `pageToken` form is in `page_token.rs`.

use crate::error::{ApiError, ApiResult};
use serde::Deserialize;

/// A query flag: `true` or `false`; absent is false.
pub fn flag(value: &Option<String>, name: &str) -> ApiResult<bool> {
    match value.as_deref().map(str::trim) {
        None | Some("false") => Ok(false),
        Some("true") => Ok(true),
        Some(other) => Err(ApiError::invalid(format!(
            "{name} must be true or false, not `{other}`"
        ))),
    }
}

/// `startKey` and `count`. Apigee sends `count` as a string or a number.
#[derive(Debug, Default, Clone, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct StartCount {
    pub start_key: Option<String>,
    pub count: Option<String>,
}

impl StartCount {
    pub fn is_set(&self) -> bool {
        self.start_key.is_some() || self.count.is_some()
    }

    /// "startKey must be used in conjunction with count", and `expand`
    /// "is not valid if you use count or startKey" (developers, apps).
    pub fn check(&self, expand: bool) -> ApiResult<()> {
        if self.start_key.is_some() && self.count.is_none() {
            return Err(ApiError::invalid("startKey must be used with count"));
        }
        if expand && self.is_set() {
            let message = "expand is not valid with count or startKey";
            return Err(ApiError::invalid(message));
        }
        Ok(())
    }

    fn count(&self, default: usize, limit: usize) -> ApiResult<usize> {
        let Some(text) = &self.count else {
            return Ok(default.min(limit));
        };
        let count: usize = text
            .trim()
            .parse()
            .map_err(|_| ApiError::invalid(format!("count must be a number, not `{text}`")))?;
        Ok(count.min(limit))
    }

    /// The items from the one named `startKey` on (it is included, as in
    /// Apigee's example), at most `count` of them (`default` without one)
    /// and never over `limit`.
    pub fn page<T>(
        &self,
        items: Vec<T>,
        name: impl Fn(&T) -> &str,
        default: usize,
        limit: usize,
    ) -> ApiResult<Vec<T>> {
        let count = self.count(default, limit)?;
        let start = match &self.start_key {
            Some(key) => items.iter().position(|i| name(i) == key),
            None => Some(0),
        };
        let Some(start) = start else {
            return Ok(Vec::new());
        };
        Ok(items.into_iter().skip(start).take(count).collect())
    }

    /// As [`page`](Self::page), with `limit` as the default too; a bad
    /// `count` counts as none (the API product list, as it always was).
    pub fn apply<T>(&self, items: Vec<T>, name: impl Fn(&T) -> &str, limit: usize) -> Vec<T> {
        let lenient = StartCount {
            start_key: self.start_key.clone(),
            count: self
                .count
                .clone()
                .filter(|c| c.trim().parse::<usize>().is_ok()),
        };
        lenient.page(items, name, limit, limit).unwrap_or_default()
    }
}
