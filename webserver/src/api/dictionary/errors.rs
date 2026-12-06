use axum::{
    body::Body,
    http::StatusCode,
    response::{
        IntoResponse,
        Response
    }
};
use thiserror::Error;
use crate::{
    dto::ErrorJsonResponse,
    errors::AppError
};

pub type Result<T> = std::result::Result<T, DictionaryError>;

#[derive(Debug, Error)]
pub enum DictionaryError {
    #[error(transparent)]
    AppError(#[from] AppError),
    #[error("invalid json meanings format")]
    InvalidJsonMeaningsFormat,
}

impl IntoResponse for DictionaryError {
    fn into_response(self) -> Response<Body> {
        let (status_code, message): (StatusCode, String) = match self {
            Self::AppError(app_error) => return app_error.into_response(),
            Self::InvalidJsonMeaningsFormat => (StatusCode::BAD_REQUEST, self.to_string())
        };

        ErrorJsonResponse{
            ok: false,
            status_code,
            message
        }.into_response()
    }
}
