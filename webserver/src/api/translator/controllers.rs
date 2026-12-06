use axum::{
    Json,
    body::Body,
    extract::State,
    http::{
        HeaderMap,
        Response
    },
    response::IntoResponse
};
use reqwest::StatusCode;
use crate::{
    api::translator::{
        dtos::TranslationRequest,
        services::generate_translation_summary
    },
    dto::OkJsonResponse,
    extractors::AppJson,
    state::AppState,
    validations::check_authorization
};

pub async fn get_translation(
    State(state): State<AppState>,
    headers: HeaderMap,
    AppJson(payload): AppJson<TranslationRequest>
) -> Response<Body> {
    if let Err(e) = check_authorization(&headers, &state) {
        return e.into_response();
    }

    match generate_translation_summary(
        payload.word,
        payload.context,
        payload.translate_to,
        payload.source_url,
        state.gemini_model.as_str(),
        &state.translator,
        &state.gemini
    ).await {
        Ok(translated) => (StatusCode::OK, Json(OkJsonResponse::new(translated))).into_response(),
        Err(e) => e.into_response()
    }
}
