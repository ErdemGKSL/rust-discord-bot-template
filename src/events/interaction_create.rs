use twilight_gateway::{Event, EventTypeFlags};

use crate::commands;
use crate::context::Context;
use crate::error::BotError;
use crate::events::EventHandler;

pub struct InteractionCreateHandler;

#[async_trait::async_trait]
impl EventHandler for InteractionCreateHandler {
    fn event_types(&self) -> EventTypeFlags {
        EventTypeFlags::INTERACTION_CREATE
    }

    async fn handle(&self, ctx: &Context, event: &Event) -> Result<(), BotError> {
        let Event::InteractionCreate(interaction) = event else {
            return Ok(());
        };

        commands::dispatch(ctx, interaction.0.clone()).await;
        Ok(())
    }
}
