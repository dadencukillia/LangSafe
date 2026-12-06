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

pub type Result<T> = std::result::Result<T, TranslatorError>;

#[derive(Debug, Error)]
pub enum TranslatorError {
    #[error(transparent)]
    AppError(#[from] AppError),
    #[error("gemini api error")]
    GeminiApi,
    #[error("translator api error")]
    TranslatorApi,
    #[error("opendictionary api error")]
    OpenDictionaryApi,
}

impl IntoResponse for TranslatorError {
    fn into_response(self) -> Response<Body> {
        let (status_code, message): (StatusCode, String) = match self {
            Self::AppError(app_error) => return app_error.into_response(),
            Self::GeminiApi => (StatusCode::BAD_GATEWAY, self.to_string()),
            Self::TranslatorApi => (StatusCode::BAD_GATEWAY, self.to_string()),
            Self::OpenDictionaryApi => (StatusCode::BAD_GATEWAY, self.to_string())
        };

        ErrorJsonResponse{
            ok: false,
            status_code,
            message
        }.into_response()
    }
}
