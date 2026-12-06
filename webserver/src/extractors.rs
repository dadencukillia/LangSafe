use axum::{
    Json,
    extract::Path
};
use axum_macros::{
    FromRequest,
    FromRequestParts
};
use crate::errors::AppError;

#[derive(FromRequest)]
#[from_request(via(Json), rejection(AppError))]
pub struct AppJson<T>(pub T);

#[derive(FromRequestParts)]
#[from_request(via(Path), rejection(AppError))]
pub struct AppPath<T>(pub T);
