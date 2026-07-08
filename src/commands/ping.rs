use twilight_interactions::command::CreateCommand;
use twilight_model::application::command::Command;
use twilight_model::application::interaction::{application_command::CommandData, Interaction};
use twilight_model::channel::message::MessageFlags;
use twilight_model::http::interaction::{InteractionResponse, InteractionResponseType};
use twilight_util::builder::InteractionResponseDataBuilder;

use crate::commands::SlashCommand;
use crate::context::Context;
use crate::error::BotError;
use crate::interactions::ping_refresh::pong_components;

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
        // Components V2 reply: top-level components replace `content`, and the
        // refresh button is handled by `interactions/ping_refresh.rs`.
        let response = InteractionResponse {
            kind: InteractionResponseType::ChannelMessageWithSource,
            data: Some(
                InteractionResponseDataBuilder::new()
                    .components(pong_components(0))
                    .flags(MessageFlags::IS_COMPONENTS_V2)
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
