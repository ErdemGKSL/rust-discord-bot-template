use twilight_gateway::{Event, EventTypeFlags};
use twilight_model::application::interaction::InteractionType;

use crate::commands;
use crate::context::Context;
use crate::error::BotError;
use crate::events::EventHandler;
use crate::interactions;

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

        match interaction.kind {
            InteractionType::ApplicationCommand
            | InteractionType::ApplicationCommandAutocomplete => {
                commands::dispatch(ctx, interaction.0.clone()).await;
            }
            InteractionType::MessageComponent | InteractionType::ModalSubmit => {
                interactions::dispatch(ctx, interaction.0.clone()).await;
            }
            _ => {}
        }
        Ok(())
    }
}
