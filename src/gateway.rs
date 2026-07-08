use std::sync::Arc;

use tokio::sync::watch;
use twilight_gateway::{Config, Intents, Shard, StreamExt as _};

use crate::context::Context;
use crate::events;

pub async fn run(ctx: Arc<Context>) -> color_eyre::Result<()> {
    // GUILDS is required to receive GuildUpdate events (used to keep guild
    // names in sync); it is not a privileged intent. Slash commands
    // otherwise don't need any privileged or message intents.
    let gateway_config = Config::new(ctx.config.discord_token.clone(), Intents::GUILDS);

    let shards: Vec<Shard> =
        twilight_gateway::create_recommended(&ctx.http, gateway_config, |_, builder| {
            builder.build()
        })
        .await?
        .collect();

    tracing::info!(shard_count = shards.len(), "starting shards");

    let (shutdown_tx, shutdown_rx) = watch::channel(false);
    let tasks: Vec<_> = shards
        .into_iter()
        .map(|shard| tokio::spawn(run_shard(Arc::clone(&ctx), shard, shutdown_rx.clone())))
        .collect();

    tokio::signal::ctrl_c().await?;
    tracing::info!("shutting down");
    let _ = shutdown_tx.send(true);

    for task in tasks {
        let _ = task.await;
    }

    Ok(())
}

async fn run_shard(ctx: Arc<Context>, mut shard: Shard, mut shutdown: watch::Receiver<bool>) {
    let event_types = events::subscribed_event_types(&ctx.event_handlers);
    loop {
        tokio::select! {
            _ = shutdown.changed() => break,
            Some(item) = shard.next_event(event_types) => {
                let event = match item {
                    Ok(event) => event,
                    Err(source) => {
                        tracing::warn!(?source, "error receiving event");
                        continue;
                    }
                };

                ctx.cache.update(&event);
                events::dispatch(&ctx, event);
            }
        }
    }
}
