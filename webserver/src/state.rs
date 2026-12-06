use gemini_rust::Gemini;
use sqlx::SqlitePool;
use translators::GoogleTranslator;

#[derive(Clone)]
pub struct AppState {
    pub database: SqlitePool,
    pub translator: GoogleTranslator,
    pub api_key: String,
    pub gemini: Gemini,
    pub gemini_model: String
}
