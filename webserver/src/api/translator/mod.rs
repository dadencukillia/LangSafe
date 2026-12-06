use axum::{
    Router,
    routing::post
};
use crate::{
    api::translator::controllers::get_translation,
    state::AppState
};

mod controllers;
mod services;
mod errors;
mod dtos;
mod repo;

pub fn translator_router() -> Router<AppState> {
    Router::new()
        .route("/", post(get_translation))
}
