use twilight_model::id::marker::{ApplicationMarker, GuildMarker};
use twilight_model::id::Id;

use crate::error::BotError;

pub async fn register_commands(
    http: &twilight_http::Client,
    application_id: Id<ApplicationMarker>,
    guild_id: Option<Id<GuildMarker>>,
) -> Result<(), BotError> {
    let commands = crate::commands::command_definitions();
    let interaction_client = http.interaction(application_id);

    match guild_id {
        Some(gid) => {
            interaction_client
                .set_guild_commands(gid, &commands)
                .await?;
            tracing::info!(guild_id = %gid, count = commands.len(), "registered guild commands");
        }
        None => {
            interaction_client.set_global_commands(&commands).await?;
            tracing::info!(
                count = commands.len(),
                "registered global commands (up to 1h to propagate)"
            );
        }
    }

    Ok(())
}
