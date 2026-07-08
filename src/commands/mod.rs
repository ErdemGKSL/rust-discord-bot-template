use std::collections::HashMap;

use twilight_model::application::command::{Command, CommandOptionChoice};
use twilight_model::application::interaction::{
    application_command::CommandData, Interaction, InteractionType,
};
use twilight_model::http::interaction::{InteractionResponse, InteractionResponseType};
use twilight_util::builder::InteractionResponseDataBuilder;

use crate::context::Context;
use crate::error::BotError;

mod echo;
mod ping;

/// Implemented once per slash command file.
///
/// Options: derive `CommandModel` + `CreateCommand` on the command struct and
/// parse with `Self::from_interaction(data.clone().into())?` inside `run` —
/// see `echo.rs` for the reference pattern.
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

    /// Called while the user is typing into an option declared with
    /// `#[command(autocomplete = true)]`. Return the choices to suggest
    /// (at most 25 are sent); the response is sent by `dispatch`, so
    /// commands only produce choices. Default: no suggestions.
    async fn autocomplete(
        &self,
        _ctx: &Context,
        _interaction: &Interaction,
        _data: &CommandData,
    ) -> Result<Vec<CommandOptionChoice>, BotError> {
        Ok(Vec::new())
    }
}

/// -------- Register new commands here --------
pub fn all_commands() -> Vec<Box<dyn SlashCommand>> {
    vec![Box::new(ping::PingCommand), Box::new(echo::EchoCommand)]
}

pub fn build_registry() -> HashMap<&'static str, Box<dyn SlashCommand>> {
    all_commands().into_iter().map(|c| (c.name(), c)).collect()
}

pub fn command_definitions() -> Vec<Command> {
    all_commands().iter().map(|c| c.definition()).collect()
}

/// Called from the gateway loop on `InteractionCreate`. Routes command
/// invocations to `run` and autocomplete requests to `autocomplete`.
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

    match interaction.kind {
        InteractionType::ApplicationCommand => {
            if let Err(err) = command.run(ctx, &interaction, &data).await {
                tracing::error!(?err, command = %data.name, "command failed");
            }
        }
        InteractionType::ApplicationCommandAutocomplete => {
            match command.autocomplete(ctx, &interaction, &data).await {
                Ok(choices) => {
                    if let Err(err) = send_autocomplete_choices(ctx, &interaction, choices).await {
                        tracing::error!(?err, command = %data.name, "failed to send autocomplete choices");
                    }
                }
                Err(err) => {
                    tracing::error!(?err, command = %data.name, "autocomplete failed");
                }
            }
        }
        _ => {}
    }
}

/// Discord accepts at most 25 autocomplete choices per response.
const MAX_AUTOCOMPLETE_CHOICES: usize = 25;

async fn send_autocomplete_choices(
    ctx: &Context,
    interaction: &Interaction,
    mut choices: Vec<CommandOptionChoice>,
) -> Result<(), BotError> {
    choices.truncate(MAX_AUTOCOMPLETE_CHOICES);

    let response = InteractionResponse {
        kind: InteractionResponseType::ApplicationCommandAutocompleteResult,
        data: Some(
            InteractionResponseDataBuilder::new()
                .choices(choices)
                .build(),
        ),
    };
    ctx.http
        .interaction(ctx.application_id)
        .create_response(interaction.id, &interaction.token, &response)
        .await?;
    Ok(())
}
