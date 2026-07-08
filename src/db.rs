use migration::MigratorTrait;
use sea_orm::{Database, DatabaseConnection};

use crate::config::Config;
use crate::error::BotError;

pub async fn connect_database(config: &Config) -> Result<DatabaseConnection, BotError> {
    let db = Database::connect(&config.database_url).await?;
    migration::Migrator::up(&db, None).await?;
    Ok(db)
}
