use axum::{
    Router,
    routing::{
        delete,
        get
    }
};
use crate::{
    api::dictionary::controllers::{
        delete_word_controller,
        get_stored_word_controller,
        put_word_controller
    },
    state::AppState
};

mod controllers;
mod services;
mod errors;
mod dtos;
mod models;
mod repo;

pub fn dictionary_router() -> Router<AppState> {
    Router::new()
        .route("/", get(get_stored_word_controller).put(put_word_controller))
        .route("/{word}", delete(delete_word_controller))
}
