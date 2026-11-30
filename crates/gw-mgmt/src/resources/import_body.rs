//! The body of an import: a multipart form with the zip in field `file`
//! (as Apigee documents and its tooling sends), or the zip itself.

use crate::error::{ApiError, ApiResult};
use axum::extract::{FromRequest, Multipart, Request};
use axum::http::header::CONTENT_TYPE;
use bytes::Bytes;

pub async fn zip_from(request: Request) -> ApiResult<Vec<u8>> {
    let content_type = request.headers().get(CONTENT_TYPE);
    let content_type = content_type
        .and_then(|v| v.to_str().ok())
        .unwrap_or_default();
    let bad = |e: String| ApiError::invalid(format!("could not read the upload: {e}"));
    if !content_type.starts_with("multipart/form-data") {
        let body = Bytes::from_request(request, &()).await;
        return Ok(body.map_err(|e| bad(e.to_string()))?.to_vec());
    }
    let mut form = Multipart::from_request(request, &())
        .await
        .map_err(|e| bad(e.to_string()))?;
    while let Some(field) = form.next_field().await.map_err(|e| bad(e.to_string()))? {
        if field.name() == Some("file") {
            return Ok(field
                .bytes()
                .await
                .map_err(|e| bad(e.to_string()))?
                .to_vec());
        }
    }
    Err(ApiError::invalid("the form has no `file` field"))
}
