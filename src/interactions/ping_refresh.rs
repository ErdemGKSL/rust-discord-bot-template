use twilight_model::application::interaction::message_component::MessageComponentInteractionData;
use twilight_model::application::interaction::Interaction;
use twilight_model::channel::message::component::{
    ActionRow, Button, ButtonStyle, Container, TextDisplay,
};
use twilight_model::channel::message::{Component, MessageFlags};
use twilight_model::http::interaction::{InteractionResponse, InteractionResponseType};
use twilight_util::builder::InteractionResponseDataBuilder;

use crate::context::Context;
use crate::error::BotError;
use crate::interactions::MessageInteraction;

/// Components V2 body of the pong message: a container with the pong text and
/// a refresh button whose custom id payload carries the click count. Shared
/// with the `/ping` command, which sends the initial message.
pub fn pong_components(count: u64) -> Vec<Component> {
    let text = if count == 0 {
        "🏓 **Pong!**".to_string()
    } else {
        format!("🏓 **Pong!** (refreshed {count} times)")
    };
    vec![Component::Container(Container {
        id: None,
        accent_color: None,
        spoiler: None,
        components: vec![
            Component::TextDisplay(TextDisplay {
                id: None,
                content: text,
            }),
            Component::ActionRow(ActionRow {
                id: None,
                components: vec![Component::Button(Button {
                    id: None,
                    custom_id: Some(format!("ping_refresh:{}", count + 1)),
                    disabled: false,
                    emoji: None,
                    label: Some("Ping again".to_string()),
                    style: ButtonStyle::Secondary,
                    url: None,
                    sku_id: None,
                })],
            }),
        ],
    })]
}

pub struct PingRefreshInteraction;

#[async_trait::async_trait]
impl MessageInteraction for PingRefreshInteraction {
    fn custom_id(&self) -> &'static str {
        "ping_refresh"
    }

    async fn handle_component(
        &self,
        ctx: &Context,
        interaction: &Interaction,
        data: &MessageComponentInteractionData,
    ) -> Result<(), BotError> {
        // The payload after the prefix carries how many times the button was
        // pressed; the message itself is the only state we need.
        let count: u64 = data
            .custom_id
            .split_once(':')
            .and_then(|(_, payload)| payload.parse().ok())
            .unwrap_or(1);

        let response = InteractionResponse {
            kind: InteractionResponseType::UpdateMessage,
            data: Some(
                InteractionResponseDataBuilder::new()
                    .components(pong_components(count))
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
