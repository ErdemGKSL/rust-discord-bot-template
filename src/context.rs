use std::collections::HashMap;

use sea_orm::DatabaseConnection;
use twilight_cache_inmemory::InMemoryCache;
use twilight_model::id::{marker::ApplicationMarker, Id};

use crate::commands::SlashCommand;
use crate::config::Config;
use crate::events::EventHandler;
use crate::interactions::MessageInteraction;

pub struct Context {
    pub http: twilight_http::Client,
    pub db: DatabaseConnection,
    pub application_id: Id<ApplicationMarker>,
    pub cache: InMemoryCache,
    pub registry: HashMap<&'static str, Box<dyn SlashCommand>>,
    pub interactions: HashMap<&'static str, Box<dyn MessageInteraction>>,
    pub event_handlers: Vec<Box<dyn EventHandler>>,
    pub config: Config,
}
