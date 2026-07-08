use sea_orm::sea_query::OnConflict;
use sea_orm::{DatabaseConnection, EntityTrait, Set};

use crate::context::Context;
use crate::entities::guild;
use crate::error::BotError;

/// Insert a guild, or update its name if it's already known.
pub async fn upsert_guild(
    db: &DatabaseConnection,
    guild_id: String,
    name: String,
) -> Result<(), BotError> {
    let model = guild::ActiveModel {
        guild_id: Set(guild_id),
        name: Set(name),
    };

    guild::Entity::insert(model)
        .on_conflict(
            OnConflict::column(guild::Column::GuildId)
                .update_column(guild::Column::Name)
                .to_owned(),
        )
        .exec(db)
        .await?;

    Ok(())
}

/// Fetch every guild the bot is currently in and upsert it into the database.
/// Called once on startup so the database reflects guild membership even if
/// no `GuildUpdate` event has fired yet.
pub async fn sync_all_guilds(ctx: &Context) -> Result<(), BotError> {
    let guilds = ctx.http.current_user_guilds().await?.model().await?;
    let count = guilds.len();

    for guild in guilds {
        upsert_guild(&ctx.db, guild.id.to_string(), guild.name).await?;
    }

    tracing::info!(count, "synced guilds to database");
    Ok(())
}
