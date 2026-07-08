mod cli;
mod commands;
mod config;
mod context;
mod db;
mod entities;
mod error;
mod events;
mod gateway;
mod interactions;
mod register;
mod utils;

use std::sync::Arc;

use clap::Parser;
use cli::Cli;
use config::Config;
use context::Context;
use twilight_cache_inmemory::InMemoryCache;
use twilight_model::id::Id;

#[tokio::main]
async fn main() -> color_eyre::Result<()> {
    dotenvy::dotenv().ok();
    color_eyre::install()?;
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .init();
    let _ = rustls::crypto::ring::default_provider().install_default();

    let cli = Cli::parse();
    let config = Config::from_env()?;

    let http = twilight_http::Client::new(config.discord_token.clone());
    let application_id = http.current_user_application().await?.model().await?.id;
    tracing::info!(application_id = %application_id, "fetched application id");

    if let Some(guild_id) = cli.register {
        let guild_id = guild_id.map(Id::new);
        register::register_commands(&http, application_id, guild_id).await?;
        return Ok(());
    }

    let db = db::connect_database(&config).await?;
    let registry = commands::build_registry();
    let interactions = interactions::build_registry();
    let event_handlers = events::all_handlers();

    let ctx = Arc::new(Context {
        http,
        db,
        application_id,
        cache: InMemoryCache::new(),
        registry,
        interactions,
        event_handlers,
        config,
    });

    utils::guilds::sync_all_guilds(&ctx).await?;

    gateway::run(ctx).await?;
    Ok(())
}
