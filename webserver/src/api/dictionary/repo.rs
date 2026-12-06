use sqlx::SqlitePool;
use crate::api::dictionary::models::DictionaryModel;

pub async fn read_entries(database: &SqlitePool) -> anyhow::Result<Vec<DictionaryModel>> {
    let result = sqlx::query_as!(
        DictionaryModel,
        "SELECT word, source_url, context, translation, translated_lang, ai_explanation, phonetic, meanings FROM dictionary;"
    )
        .fetch_all(database)
        .await?;

    Ok(result)
}

pub async fn create_entry(database: &SqlitePool, model: DictionaryModel) -> anyhow::Result<bool> {
    let result = sqlx::query!(
        "INSERT OR REPLACE INTO dictionary(word, source_url, context, translation, translated_lang, ai_explanation, phonetic, meanings) VALUES($1, $2, $3, $4, $5, $6, $7, $8);",
        model.word, model.source_url, model.context, model.translation, model.translated_lang, model.ai_explanation, model.phonetic, model.meanings
    )
        .execute(database)
        .await?;

    println!("{}", result.rows_affected());
    Ok(result.last_insert_rowid() == 0)
}

pub async fn delete_entry(database: &SqlitePool, word: String) -> anyhow::Result<bool> {
    let result = sqlx::query!(
        "DELETE FROM dictionary WHERE word = $1;",
        word
    )
        .execute(database)
        .await?;

    Ok(result.rows_affected() != 0)
}
