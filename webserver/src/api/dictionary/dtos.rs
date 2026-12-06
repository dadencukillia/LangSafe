use serde::{
    Deserialize,
    Serialize
};
use crate::{
    api::dictionary::models::DictionaryModel,
    utils::opendictionary::WordMeaning
};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Word {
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

impl TryFrom<DictionaryModel> for Word {
    type Error = anyhow::Error;

    fn try_from(value: DictionaryModel) -> Result<Self, Self::Error> {
        let meanings = serde_json::from_str(&value.meanings)?;

        Ok(Self{
            meanings,
            word: value.word,
            source_url: value.source_url,
            context: value.context,
            translated_lang: value.translated_lang,
            ai_explanation: value.ai_explanation,
            translation: value.translation,
            phonetic: value.phonetic
        })
    }
}

impl TryInto<DictionaryModel> for Word {
    type Error = anyhow::Error;

    fn try_into(self) -> Result<DictionaryModel, Self::Error> {
        let meanings = serde_json::to_string(&self.meanings)?;

        Ok(DictionaryModel{
            word: self.word,
            source_url: self.source_url,
            context: self.context,
            translation: self.translation,
            translated_lang: self.translated_lang,
            ai_explanation: self.ai_explanation,
            phonetic: self.phonetic,
            meanings
        })
    }
}
