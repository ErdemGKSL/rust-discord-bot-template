use twilight_interactions::command::{AutocompleteValue, CommandModel, CreateCommand};
use twilight_model::application::command::{
    Command, CommandOptionChoice, CommandOptionChoiceValue,
};
use twilight_model::application::interaction::{application_command::CommandData, Interaction};
use twilight_model::http::interaction::{InteractionResponse, InteractionResponseType};
use twilight_util::builder::InteractionResponseDataBuilder;

use crate::commands::SlashCommand;
use crate::context::Context;
use crate::error::BotError;

/// Values suggested for (and accepted by) the `style` option.
const STYLES: [&str; 4] = ["plain", "shout", "whisper", "reverse"];

pub struct EchoCommand;

/// Typed options: doc comments become the option descriptions Discord shows,
/// `Option<T>` fields are optional options, and `autocomplete = true` marks
/// the option so Discord sends autocomplete interactions while typing.
#[derive(CommandModel, CreateCommand)]
#[command(name = "echo", desc = "Echo a message back")]
struct EchoOptions {
    /// The text to echo back
    text: String,
    /// How to format the echoed text
    #[command(autocomplete = true)]
    style: Option<String>,
}

/// Partial model for autocomplete interactions: same option names, but every
/// field is an `AutocompleteValue` because unfocused options may be unfilled
/// or invalid while the user is still typing.
#[derive(CommandModel)]
#[command(autocomplete = true)]
struct EchoAutocompleteOptions {
    style: AutocompleteValue<String>,
}

#[async_trait::async_trait]
impl SlashCommand for EchoCommand {
    fn name(&self) -> &'static str {
        "echo"
    }

    fn definition(&self) -> Command {
        EchoOptions::create_command().into()
    }

    async fn run(
        &self,
        ctx: &Context,
        interaction: &Interaction,
        data: &CommandData,
    ) -> Result<(), BotError> {
        let options = EchoOptions::from_interaction(data.clone().into())?;

        let content = match options.style.as_deref() {
            Some("shout") => format!("{}!!!", options.text.to_uppercase()),
            Some("whisper") => format!("*{}*", options.text.to_lowercase()),
            Some("reverse") => options.text.chars().rev().collect(),
            _ => options.text,
        };

        let response = InteractionResponse {
            kind: InteractionResponseType::ChannelMessageWithSource,
            data: Some(
                InteractionResponseDataBuilder::new()
                    .content(content)
                    .build(),
            ),
        };
        ctx.http
            .interaction(ctx.application_id)
            .create_response(interaction.id, &interaction.token, &response)
            .await?;
        Ok(())
    }

    async fn autocomplete(
        &self,
        _ctx: &Context,
        _interaction: &Interaction,
        data: &CommandData,
    ) -> Result<Vec<CommandOptionChoice>, BotError> {
        let options = EchoAutocompleteOptions::from_interaction(data.clone().into())?;

        let AutocompleteValue::Focused(partial) = options.style else {
            return Ok(Vec::new());
        };

        let partial = partial.to_lowercase();
        let choices = STYLES
            .iter()
            .filter(|style| style.starts_with(&partial))
            .map(|style| CommandOptionChoice {
                name: (*style).to_string(),
                name_localizations: None,
                value: CommandOptionChoiceValue::String((*style).to_string()),
            })
            .collect();
        Ok(choices)
    }
}
