use axum::{
    body::Body,
    extract::rejection::{
        JsonRejection,
        PathRejection
    },
    http::{
        Method,
        Response,
        StatusCode
    },
    response::IntoResponse
};
use thiserror::Error;
use crate::dto::ErrorJsonResponse;

pub type Result<T> = std::result::Result<T, AppError>;

#[derive(Error, Debug)]
pub enum AppError {
    #[error("invalid json request payload")]
    InvalidJson(#[from] JsonRejection),
    #[error("payload is too large")]
    TooLargePayload,
    #[error("{0} method is not allowed here")]
    MethodNotAllowed(Method),
    #[error("page not found")]
    PageNotFound,
    #[error("invalid database entry")]
    InvalidDatabaseEntry,
    #[error("invalid endpoint path")]
    InvalidEndpointPath(#[from] PathRejection),
    #[error("database error")]
    DatabaseError,
    #[error("authorization failed")]
    AuthorizationError
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response<Body> {
        let (status_code, message): (StatusCode, String) = match self {
            Self::InvalidJson(JsonRejection::BytesRejection(_)) => (StatusCode::PAYLOAD_TOO_LARGE, Self::TooLargePayload.to_string()),
            Self::InvalidJson(e) => (StatusCode::BAD_REQUEST, e.to_string()),
            Self::TooLargePayload => (StatusCode::PAYLOAD_TOO_LARGE, self.to_string()),
            Self::MethodNotAllowed(_) => (StatusCode::METHOD_NOT_ALLOWED, self.to_string()),
            Self::PageNotFound => (StatusCode::NOT_FOUND, self.to_string()),
            Self::InvalidDatabaseEntry => (StatusCode::INTERNAL_SERVER_ERROR, self.to_string()),
            Self::InvalidEndpointPath(PathRejection::MissingPathParams(params)) => (StatusCode::BAD_REQUEST, params.to_string()),
            Self::InvalidEndpointPath(_) => (StatusCode::BAD_REQUEST, self.to_string()),
            Self::DatabaseError => (StatusCode::INTERNAL_SERVER_ERROR, self.to_string()),
            Self::AuthorizationError => (StatusCode::UNAUTHORIZED, self.to_string())
        };

        ErrorJsonResponse{
            ok: false,
            status_code,
            message
        }.into_response()
    }
}
