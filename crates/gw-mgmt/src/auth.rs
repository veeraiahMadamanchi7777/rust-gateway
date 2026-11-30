//! Every management request carries the admin token as a bearer token.

use crate::error::ApiError;
use crate::state::MgmtState;
use axum::extract::{Request, State};
use axum::http::{header, StatusCode};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};

pub async fn require_token(
    State(state): State<MgmtState>,
    request: Request,
    next: Next,
) -> Response {
    let presented = request
        .headers()
        .get(header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "));
    if presented.map(str::trim) == Some(state.admin_token.as_str()) {
        return next.run(request).await;
    }
    let message = "Request had invalid authentication credentials.";
    ApiError::new(StatusCode::UNAUTHORIZED, message).into_response()
}
