use std::time::Duration;
use axum::{
    Router,
    extract::DefaultBodyLimit,
    http::{
        Method,
        StatusCode
    },
    routing::get
};
use tower_http::{
    compression::CompressionLayer,
    timeout::TimeoutLayer,
    trace::TraceLayer
};
use crate::{
    api::{
        dictionary::dictionary_router,
        translator::translator_router
    },
    errors::AppError,
    state::AppState
};

pub async fn run_webserver(state: AppState) -> anyhow::Result<()> {
    let app = Router::new()
        .route("/healthy", get(|| async { "OK" }))
        .nest("/dictionary", dictionary_router())
        .nest("/translate", translator_router())
        .fallback(not_found_fallback)
        .method_not_allowed_fallback(method_not_allowed_fallback)
        .layer(TimeoutLayer::with_status_code(
            StatusCode::REQUEST_TIMEOUT,
            Duration::from_secs(30),
        ))
        .layer(CompressionLayer::new())
        .layer(TraceLayer::new_for_http())
        .layer(DefaultBodyLimit::max(1024 * 1024))
        .with_state(state);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    axum::serve(listener, app).await?;

    Ok(())
}

async fn method_not_allowed_fallback(method: Method) -> AppError {
    AppError::MethodNotAllowed(method)
}

async fn not_found_fallback() -> AppError {
    AppError::PageNotFound
}
