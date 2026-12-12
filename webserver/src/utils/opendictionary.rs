use reqwest::StatusCode;
use serde::{
    Deserialize,
    Serialize
};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct WordResponse {
    pub word: String,
    pub phonetic: Option<String>,
    pub meanings: Vec<WordMeaning>
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct WordMeaning {
    #[serde(rename="partOfSpeech")]
    pub part_of_speech: String,
    pub definitions: Vec<WordMeaningDefinition>,
    pub synonyms: Vec<String>,
    pub antonyms: Vec<String>
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct WordMeaningDefinition {
    pub definition: String,
    pub synonyms: Vec<String>,
    pub antonyms: Vec<String>,
    pub example: Option<String>
}

pub async fn opendictionary_query(word: &str) -> anyhow::Result<Option<WordResponse>> {
    let response = reqwest::get(format!("https://api.opendictionary.dev/api/v2/entries/en/{}", word))
        .await?;

    if response.status() == StatusCode::NOT_FOUND {
        return Ok(None);
    }

    let body_text = response.text().await?;
    let words: Vec<WordResponse> = serde_json::from_str(&body_text)?;

    Ok(words.into_iter().nth(0))
}
