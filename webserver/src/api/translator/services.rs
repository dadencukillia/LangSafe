use gemini_rust::prelude::*;
use translators::{
    GoogleTranslator,
    Translator
};
use crate::{
    api::{
        translator::{
            dtos::TranslationResponse,
            errors::{
                Result,
                TranslatorError
            },
            repo::gemini_generate_explanation
        }
    },
    utils::opendictionary::opendictionary_query
};
use tracing::error;

pub async fn generate_translation_summary(
    word: String,
    context: String,
    translate_to: String,
    source_url: Option<String>,

    model_name: &str,
    translator: &GoogleTranslator,
    gemini: &Gemini
) -> Result<TranslationResponse> {
    let gemini_future = gemini_generate_explanation(&word, &context, &translate_to, model_name, gemini);
    let dictionary_future = opendictionary_query(&word);
    let translator_future = translator.translate_async(&word, "en", &translate_to);

    let (gemini_response, dictionary_response, translator_response) = tokio::join!(gemini_future, dictionary_future, translator_future);

    let gemini_answer = gemini_response
        .map_err(|error| {
            error!(target: "translator", api="gemini", "{}", error.to_string());
            TranslatorError::GeminiApi
        })?;

    let dictionary_answer = dictionary_response
        .map_err(|error| {
            error!(target: "translator", api="dictionary", "{}", error.to_string());
            TranslatorError::OpenDictionaryApi
        })?;

    let translator_answer = translator_response
        .map_err(|error| {
            error!(target: "translator", api="translator", "{}", error.to_string());
            TranslatorError::TranslatorApi
        })?;

    let (phonetic, meanings) = dictionary_answer.map_or((None, vec![]), |a| {
        (Some(a.phonetic), a.meanings)
    });

    Ok(TranslationResponse{
        word: word,
        context: context,
        translation: translator_answer,
        phonetic,
        meanings,
        source_url,
        ai_explanation: gemini_answer.output_text(),
        translated_lang: translate_to
    })
}
