use std::collections::HashMap;

use twilight_model::application::interaction::message_component::MessageComponentInteractionData;
use twilight_model::application::interaction::modal::ModalInteractionData;
use twilight_model::application::interaction::{Interaction, InteractionData};

use crate::context::Context;
use crate::error::BotError;

pub mod ping_refresh;

/// Implemented once per message interaction file in `src/interactions/`
/// (button, select menu, modal, ...).
///
/// Handlers are routed by custom id prefix: the part of the interaction's
/// `custom_id` before the first `:`. Everything after it is free-form payload
/// the handler parses itself (e.g. `ping_refresh:3` carries a counter) —
/// custom ids are the only state a component carries, so encode what you need
/// there (max 100 chars) or look it up in the database.
///
/// Replies should use Components V2 whenever possible: pass
/// `.components(...)` with top-level `Component::Container`/`TextDisplay`
/// components and set `MessageFlags::IS_COMPONENTS_V2` — see
/// `ping_refresh.rs` for the reference pattern.
#[async_trait::async_trait]
pub trait MessageInteraction: Send + Sync {
    /// Custom id prefix, used as the registry key. Components and modals
    /// created by this bot must set their `custom_id` to this value,
    /// optionally followed by `:<payload>`.
    fn custom_id(&self) -> &'static str;

    /// Handle a component interaction (button press, select menu choice, ...).
    /// Default: ignore.
    async fn handle_component(
        &self,
        _ctx: &Context,
        _interaction: &Interaction,
        _data: &MessageComponentInteractionData,
    ) -> Result<(), BotError> {
        Ok(())
    }

    /// Handle a modal submit whose modal `custom_id` matches this prefix.
    /// Default: ignore.
    async fn handle_modal(
        &self,
        _ctx: &Context,
        _interaction: &Interaction,
        _data: &ModalInteractionData,
    ) -> Result<(), BotError> {
        Ok(())
    }
}

/// -------- Register new interactions here --------
pub fn all_interactions() -> Vec<Box<dyn MessageInteraction>> {
    vec![Box::new(ping_refresh::PingRefreshInteraction)]
}

pub fn build_registry() -> HashMap<&'static str, Box<dyn MessageInteraction>> {
    all_interactions()
        .into_iter()
        .map(|i| (i.custom_id(), i))
        .collect()
}

/// The registry key part of a custom id: everything before the first `:`.
fn prefix(custom_id: &str) -> &str {
    custom_id.split(':').next().unwrap_or(custom_id)
}

/// Called from the gateway loop on `InteractionCreate` for `MessageComponent`
/// and `ModalSubmit` interactions. Routes by custom id prefix.
pub async fn dispatch(ctx: &Context, interaction: Interaction) {
    match interaction.data.clone() {
        Some(InteractionData::MessageComponent(data)) => {
            let Some(handler) = ctx.interactions.get(prefix(&data.custom_id)) else {
                tracing::warn!(custom_id = %data.custom_id, "received unknown component interaction");
                return;
            };
            if let Err(err) = handler.handle_component(ctx, &interaction, &data).await {
                tracing::error!(?err, custom_id = %data.custom_id, "component interaction failed");
            }
        }
        Some(InteractionData::ModalSubmit(data)) => {
            let Some(handler) = ctx.interactions.get(prefix(&data.custom_id)) else {
                tracing::warn!(custom_id = %data.custom_id, "received unknown modal interaction");
                return;
            };
            if let Err(err) = handler.handle_modal(ctx, &interaction, &data).await {
                tracing::error!(?err, custom_id = %data.custom_id, "modal interaction failed");
            }
        }
        _ => {}
    }
}
