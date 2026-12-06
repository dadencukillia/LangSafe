use serde::{
    Deserialize,
    Serialize
};

#[derive(Debug, Serialize, Deserialize)]
pub struct DictionaryModel {
    pub word: String,
    pub source_url: Option<String>,
    pub context: String,
    pub translation: String,
    pub translated_lang: String,
    pub ai_explanation: String,
    pub phonetic: Option<String>,
    pub meanings: String
}
