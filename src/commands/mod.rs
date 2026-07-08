use std::collections::HashMap;

use twilight_model::application::command::Command;
use twilight_model::application::interaction::{application_command::CommandData, Interaction};

use crate::context::Context;
use crate::error::BotError;

mod ping;

/// Implemented once per slash command file.
#[async_trait::async_trait]
pub trait SlashCommand: Send + Sync {
    /// Command name, used as the registry key (must match the name in `definition()`).
    fn name(&self) -> &'static str;

    /// Build the twilight `Command` definition sent to Discord during registration.
    fn definition(&self) -> Command;

    /// Handle an incoming interaction of this command.
    async fn run(
        &self,
        ctx: &Context,
        interaction: &Interaction,
        data: &CommandData,
    ) -> Result<(), BotError>;
}

/// -------- Register new commands here --------
pub fn all_commands() -> Vec<Box<dyn SlashCommand>> {
    vec![Box::new(ping::PingCommand)]
}

pub fn build_registry() -> HashMap<&'static str, Box<dyn SlashCommand>> {
    all_commands().into_iter().map(|c| (c.name(), c)).collect()
}

pub fn command_definitions() -> Vec<Command> {
    all_commands().iter().map(|c| c.definition()).collect()
}

/// Called from the gateway loop on `InteractionCreate`.
pub async fn dispatch(ctx: &Context, interaction: Interaction) {
    let Some(twilight_model::application::interaction::InteractionData::ApplicationCommand(data)) =
        interaction.data.clone()
    else {
        return;
    };

    let Some(command) = ctx.registry.get(data.name.as_str()) else {
        tracing::warn!(name = %data.name, "received unknown command");
        return;
    };

    if let Err(err) = command.run(ctx, &interaction, &data).await {
        tracing::error!(?err, command = %data.name, "command failed");
    }
}
