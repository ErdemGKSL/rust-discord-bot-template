use twilight_interactions::command::CreateCommand;
use twilight_model::application::command::Command;
use twilight_model::application::interaction::{application_command::CommandData, Interaction};
use twilight_model::http::interaction::{InteractionResponse, InteractionResponseType};
use twilight_util::builder::InteractionResponseDataBuilder;

use crate::commands::SlashCommand;
use crate::context::Context;
use crate::error::BotError;

#[derive(CreateCommand)]
#[command(name = "ping", desc = "Check that the bot is alive")]
pub struct PingCommand;

#[async_trait::async_trait]
impl SlashCommand for PingCommand {
    fn name(&self) -> &'static str {
        "ping"
    }

    fn definition(&self) -> Command {
        Self::create_command().into()
    }

    async fn run(
        &self,
        ctx: &Context,
        interaction: &Interaction,
        _data: &CommandData,
    ) -> Result<(), BotError> {
        let response = InteractionResponse {
            kind: InteractionResponseType::ChannelMessageWithSource,
            data: Some(
                InteractionResponseDataBuilder::new()
                    .content("Pong!")
                    .build(),
            ),
        };
        ctx.http
            .interaction(ctx.application_id)
            .create_response(interaction.id, &interaction.token, &response)
            .await?;
        Ok(())
    }
}
