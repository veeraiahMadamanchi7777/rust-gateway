//! Paging with `pageSize` and `pageToken` in and `nextPageToken` out, as
//! Apigee's newer list resources (key value map entries, environment
//! groups) take it. The token is the name of the first item of the next
//! page; the last page has no `nextPageToken`.

use crate::error::{ApiError, ApiResult};
use serde::Deserialize;
use serde_json::{json, Value};

#[derive(Debug, Default, Clone, Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct PageToken {
    pub page_size: Option<String>,
    pub page_token: Option<String>,
}

/// One page and the token of the next, if there is one.
pub struct Page<T> {
    pub items: Vec<T>,
    pub next: Option<String>,
}

impl<T> Page<T> {
    /// `{"<field>": items, "nextPageToken": ..}`, the token left out on
    /// the last page.
    pub fn shown(self, field: &str, show: impl Fn(T) -> Value) -> Value {
        let items: Vec<Value> = self.items.into_iter().map(show).collect();
        let mut body = json!({ field: items });
        if let Some(next) = self.next {
            body["nextPageToken"] = json!(next);
        }
        body
    }
}

impl PageToken {
    /// A size of 0 or none is `default`.
    fn size(&self, default: usize) -> ApiResult<usize> {
        let Some(text) = &self.page_size else {
            return Ok(default);
        };
        let size: usize = text
            .trim()
            .parse()
            .map_err(|_| ApiError::invalid(format!("pageSize must be a number, not `{text}`")))?;
        Ok(if size == 0 { default } else { size })
    }

    pub fn page<T>(
        &self,
        items: Vec<T>,
        name: impl Fn(&T) -> &str,
        default: usize,
    ) -> ApiResult<Page<T>> {
        let size = self.size(default)?;
        let start = match self.page_token.as_deref().filter(|t| !t.is_empty()) {
            None => 0,
            Some(token) => items.iter().position(|i| name(i) == token).ok_or_else(|| {
                ApiError::invalid(format!("pageToken `{token}` is not one this API gave out"))
            })?,
        };
        let mut rest: Vec<T> = items.into_iter().skip(start).collect();
        let next = rest.get(size).map(|i| name(i).to_string());
        rest.truncate(size);
        Ok(Page { items: rest, next })
    }
}
