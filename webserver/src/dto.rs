use axum::{
    Json,
    body::Body,
    http::{
        Response,
        StatusCode
    },
    response::IntoResponse
};
use serde::{
    Serialize,
    Serializer
};

#[derive(Debug, Serialize)]
pub struct OkJsonResponse<T> {
    pub ok: bool,
    pub data: T
}

impl<T> OkJsonResponse<T> {
    pub fn new(data: T) -> Self {
        Self { ok: true, data }
    }
}

#[derive(Debug, Serialize)]
pub struct ErrorJsonResponse {
    pub ok: bool,
    #[serde(serialize_with = "serialize_status_code")]
    pub status_code: StatusCode,
    pub message: String
}

fn serialize_status_code<S>(status_code: &StatusCode, serializer: S) -> std::result::Result<S::Ok, S::Error>
where
    S: Serializer
{
    serializer.serialize_u16(status_code.as_u16())
}

impl IntoResponse for ErrorJsonResponse {
    fn into_response(self) -> Response<Body> {
        (
            self.status_code,
            Json(self)
        ).into_response()
    }
}
