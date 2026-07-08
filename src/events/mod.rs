use std::sync::Arc;

use twilight_gateway::{Event, EventTypeFlags};

use crate::context::Context;
use crate::error::BotError;

mod guild_update;
mod interaction_create;

/// Implemented once per event handler file.
#[async_trait::async_trait]
pub trait EventHandler: Send + Sync {
    /// Which gateway event types this handler wants to receive.
    fn event_types(&self) -> EventTypeFlags;

    /// Handle a matching gateway event.
    async fn handle(&self, ctx: &Context, event: &Event) -> Result<(), BotError>;
}

/// -------- Register new event handlers here --------
pub fn all_handlers() -> Vec<Box<dyn EventHandler>> {
    vec![
        Box::new(interaction_create::InteractionCreateHandler),
        Box::new(guild_update::GuildUpdateHandler),
    ]
}

/// Union of every registered handler's `event_types()`, passed to the shard so
/// the gateway only decodes events some handler actually consumes. Note this
/// also limits what reaches the in-memory cache — if you start reading
/// something from `ctx.cache` that no handler subscribes to, add its event
/// types to a handler (or widen this) accordingly.
pub fn subscribed_event_types(handlers: &[Box<dyn EventHandler>]) -> EventTypeFlags {
    handlers
        .iter()
        .fold(EventTypeFlags::empty(), |flags, handler| {
            flags | handler.event_types()
        })
}

/// Called from the gateway loop for every received event. Runs each matching
/// handler on its own task so a slow or failing handler can't block the others.
pub fn dispatch(ctx: &Arc<Context>, event: Event) {
    let event_type = EventTypeFlags::from(event.kind());
    let event = Arc::new(event);

    for (index, handler) in ctx.event_handlers.iter().enumerate() {
        if !handler.event_types().contains(event_type) {
            continue;
        }

        let ctx = Arc::clone(ctx);
        let event = Arc::clone(&event);
        tokio::spawn(async move {
            let handler = &ctx.event_handlers[index];
            if let Err(err) = handler.handle(&ctx, &event).await {
                tracing::error!(?err, "event handler failed");
            }
        });
    }
}
