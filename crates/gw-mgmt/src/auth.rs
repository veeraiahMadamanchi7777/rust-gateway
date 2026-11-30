//! Every management request carries a bearer token: the admin token of
//! the configuration, or a named token stored as a record, which acts
//! with its role (`roles.rs`).

use crate::error::ApiError;
use crate::resources::tokens;
use crate::roles::Role;
use crate::state::MgmtState;
use crate::token_hash;
use axum::extract::{Request, State};
use axum::http::{header, StatusCode};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};

/// The role the presented token acts with; `None` when it is not known.
async fn role_of(state: &MgmtState, presented: &str) -> Result<Option<Role>, ApiError> {
    // Digests are compared, so the comparison time says nothing about
    // how much of a guessed token was right.
    let hash = token_hash::of(presented);
    if hash == token_hash::of(&state.admin_token) {
        return Ok(Some(Role::Admin));
    }
    let named = tokens::all(state).await?;
    let found = named.iter().find(|token| token.token_hash == hash);
    Ok(found.and_then(|token| Role::parse(&token.role)))
}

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
    let role = match presented {
        Some(token) => role_of(&state, token.trim()).await,
        None => Ok(None),
    };
    match role {
        Ok(Some(role)) if role.allows(request.method(), request.uri().path()) => {
            next.run(request).await
        }
        Ok(Some(role)) => {
            let message = format!("The {} role does not permit this request.", role.name());
            ApiError::new(StatusCode::FORBIDDEN, message).into_response()
        }
        Ok(None) => {
            let message = "Request had invalid authentication credentials.";
            ApiError::new(StatusCode::UNAUTHORIZED, message).into_response()
        }
        Err(error) => error.into_response(),
    }
}
