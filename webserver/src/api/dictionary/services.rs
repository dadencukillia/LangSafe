use sqlx::SqlitePool;
use tracing::{error, instrument};
use crate::{
    api::dictionary::{
        repo::{
            create_entry,
            delete_entry,
            read_entries
        },
        dtos::Word,
        errors::{
            DictionaryError,
            Result
        },
        models::DictionaryModel
    },
    errors::AppError
};

#[instrument(target = "dictionary", level = "debug")]
pub async fn get_all_words(database: &SqlitePool) -> Result<Vec<Word>> {
    let entries = read_entries(database)
        .await
        .map_err(|error| {
            error!(target: "dictionary", action="GET", "{}", error.to_string());
            DictionaryError::AppError(AppError::DatabaseError)
        })?;

    let mut words = Vec::new();
    words.reserve(entries.len());

    for entry in entries {
        let word = Word::try_from(entry)
            .map_err(|error| {
                error!(target: "dictionary", action="GET", "{}", error.to_string());
                DictionaryError::AppError(AppError::InvalidDatabaseEntry)
            })?;

        words.push(word);
    }

    Ok(words)
}

#[instrument(target = "dictionary", level = "debug")]
pub async fn insert_or_replace_word(database: &SqlitePool, word: Word) -> Result<bool> {
    let model: DictionaryModel = word.try_into()
        .map_err(|error: anyhow::Error| {
            error!(target: "dictionary", action="PUT", "{}", error.to_string());
            DictionaryError::InvalidJsonMeaningsFormat
        })?;

    let created = create_entry(database, model)
        .await
        .map_err(|error| {
            error!(target: "dictionary", action="PUT", "{}", error.to_string());
            DictionaryError::AppError(AppError::DatabaseError)
        })?;

    Ok(created)
}

#[instrument(target = "dictionary", level = "debug")]
pub async fn remove_word(database: &SqlitePool, word: String) -> Result<bool> {
    let result = delete_entry(database, word)
        .await
        .map_err(|error: anyhow::Error| {
            error!(target: "dictionary", action="DELETE", "{}", error.to_string());
            DictionaryError::AppError(AppError::DatabaseError)
        })?;

    Ok(result)
}
