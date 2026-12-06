use std::path::PathBuf;
use serde::Deserialize;

#[derive(Deserialize, Clone)]
pub struct Config {
    pub api_key: String,
    pub database_path: PathBuf,
    pub gemini_api: String,
    pub gemini_model: String
}
