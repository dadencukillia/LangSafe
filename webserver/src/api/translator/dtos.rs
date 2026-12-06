use serde::{
    Deserialize,
    Serialize
};
use crate::utils::opendictionary::WordMeaning;

#[derive(Debug, Deserialize)]
pub struct TranslationRequest {
    pub word: String,
    pub context: String,
    #[serde(rename = "translateTo")]
    pub translate_to: String,
    #[serde(rename="sourceUrl")]
    pub source_url: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct TranslationResponse {
    pub word: String,
    #[serde(rename="sourceUrl")]
    pub source_url: Option<String>,
    pub context: String,
    pub translation: String,
    #[serde(rename="translatedLang")]
    pub translated_lang: String,
    #[serde(rename="aiExplanation")]
    pub ai_explanation: String,
    pub phonetic: Option<String>,
    pub meanings: Vec<WordMeaning>
}
