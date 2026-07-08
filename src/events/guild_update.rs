use twilight_gateway::{Event, EventTypeFlags};

use crate::context::Context;
use crate::error::BotError;
use crate::events::EventHandler;
use crate::utils::guilds;

pub struct GuildUpdateHandler;

#[async_trait::async_trait]
impl EventHandler for GuildUpdateHandler {
    fn event_types(&self) -> EventTypeFlags {
        EventTypeFlags::GUILD_UPDATE
    }

    async fn handle(&self, ctx: &Context, event: &Event) -> Result<(), BotError> {
        let Event::GuildUpdate(update) = event else {
            return Ok(());
        };

        let guild_id = update.id.to_string();
        guilds::upsert_guild(&ctx.db, guild_id, update.name.clone()).await
    }
}
