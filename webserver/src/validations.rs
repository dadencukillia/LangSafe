use axum::http::HeaderMap;
use subtle::ConstantTimeEq;
use crate::{
    errors::{
        AppError,
        Result
    },
    state::AppState
};

pub fn check_authorization(headers: &HeaderMap, state: &AppState) -> Result<()> {
    let Some(authorization_value) = headers.get("Authorization") else {
        return Err(AppError::AuthorizationError);
    };

    let expected = format!("Bearer {}", state.api_key.trim());
    if ConstantTimeEq::ct_ne(expected.as_str().as_bytes(), authorization_value.as_bytes()).into() {
        return Err(AppError::AuthorizationError)
    }

    Ok(())
}
