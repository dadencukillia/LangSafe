use dotenvy::dotenv;
use config::Config;
use gemini_rust::Gemini;
use translators::GoogleTranslator;
use tracing_subscriber::prelude::*;
use crate::{
    database::connect_database,
    state::AppState,
    webserver::run_webserver
};

mod config;
mod database;
mod errors;
mod state;
mod webserver;
mod extractors;
mod dto;
mod validations;
mod api;
mod utils;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenv().ok();
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "info,tower_http=debug,dictionary=debug".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    let config: Config = envy::from_env()?;
    let database = connect_database(config.database_path.to_str().unwrap())
        .await
        .unwrap();
    let gemini = Gemini::new(config.gemini_api).unwrap();

    let state = AppState {
        database: database,
        translator: GoogleTranslator::default(),
        api_key: config.api_key,
        gemini,
        gemini_model: config.gemini_model
    };

    run_webserver(state).await
}
