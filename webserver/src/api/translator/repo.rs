use gemini_rust::prelude::*;
use serde_json::json;

pub async fn gemini_generate_explanation(
    word: &str,
    context: &str,
    translate_to: &str,

    model_name: &str,
    gemini: &Gemini
) -> anyhow::Result<Interaction> {
    let response = gemini.create_interaction()
        .with_model(model_name)
        .with_system_instruction(
            format!(
"You have to translate user messages to the {} language.
Also describe and explain how it used in the specified context. Your main target is to learn user the word.
Don't use markdown, make answer short and correct.",
                translate_to
            )
        )
        .with_text(json!({
            "word": word,
            "translate_to": translate_to,
            "context": context
        }).to_string())
        .with_response_format(ResponseFormat::Text{
            mime_type: Some(TextMimeType::TextPlain),
            schema: None
        })
        .execute()
        .await?;

    Ok(response)
}
