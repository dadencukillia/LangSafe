use sqlx::{
    migrate,
    SqlitePool,
    migrate::Migrator,
    sqlite::SqliteConnectOptions
};

static MIGRATOR: Migrator = migrate!("./db/migrations");

pub async fn connect_database(database_path: &str) -> anyhow::Result<SqlitePool> {
    let options = SqliteConnectOptions::new()
        .filename(database_path)
        .create_if_missing(true);

    let pool = SqlitePool::connect_with(options).await?;
    MIGRATOR.run(&pool).await?;

    Ok(pool)
}
