use crate::error::BotError;

pub struct Config {
    pub discord_token: String,
    pub database_url: String,
}

impl Config {
    pub fn from_env() -> Result<Self, BotError> {
        Ok(Self {
            discord_token: env_var("DISCORD_TOKEN")?,
            database_url: env_var("DATABASE_URL")?,
        })
    }
}

fn env_var(key: &'static str) -> Result<String, BotError> {
    std::env::var(key).map_err(|_| BotError::MissingEnvVar(key))
}
