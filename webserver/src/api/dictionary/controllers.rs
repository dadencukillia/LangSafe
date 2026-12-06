use axum::{
    Json,
    body::Body,
    extract::State,
    http::{
        HeaderMap,
        Response,
        StatusCode
    },
    response::IntoResponse
};
use crate::{
    api::dictionary::{
        dtos::Word,
        services::{
            get_all_words,
            insert_or_replace_word,
            remove_word
        }
    },
    dto::OkJsonResponse,
    errors::AppError,
    extractors::{
        AppJson,
        AppPath
    },
    state::AppState,
    validations::check_authorization
};

pub async fn get_stored_word_controller(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Response<Body> {
    if let Err(e) = check_authorization(&headers, &state) {
        return e.into_response();
    }

    match get_all_words(&state.database).await {
        Ok(list) => (StatusCode::OK, Json(OkJsonResponse::new(list))).into_response(),
        Err(e) => e.into_response()
    }
}

pub async fn put_word_controller(
    State(state): State<AppState>,
    headers: HeaderMap,
    AppJson(word): AppJson<Word>,
) -> Response<Body> {
    if let Err(e) = check_authorization(&headers, &state) {
        return e.into_response();
    }

    match insert_or_replace_word(&state.database, word.clone()).await {
        Ok(true) => (StatusCode::CREATED, Json(OkJsonResponse::new(word))).into_response(),
        Ok(false) => (StatusCode::OK, Json(OkJsonResponse::new(word))).into_response(),
        Err(e) => e.into_response()
    }
}

pub async fn delete_word_controller(
    State(state): State<AppState>,
    headers: HeaderMap,
    AppPath(word): AppPath<String>,
) -> Response<Body> {
    if let Err(e) = check_authorization(&headers, &state) {
        return e.into_response();
    }

    match remove_word(&state.database, word.clone()).await {
        Ok(true) => (StatusCode::OK, Json(OkJsonResponse::new(word))).into_response(),
        Ok(false) => (StatusCode::NOT_FOUND, AppError::PageNotFound).into_response(),
        Err(e) => e.into_response()
    }
}
