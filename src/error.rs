#[derive(Debug, thiserror::Error)]
pub enum BotError {
    #[error("missing required environment variable: {0}")]
    MissingEnvVar(&'static str),

    #[error("discord http error: {0}")]
    Http(#[from] twilight_http::Error),

    #[error("discord api response error: {0}")]
    HttpResponse(#[from] twilight_http::response::DeserializeBodyError),

    #[error("database error: {0}")]
    Database(#[from] sea_orm::DbErr),

    #[error("failed to parse command options: {0}")]
    CommandParse(#[from] twilight_interactions::error::ParseError),
}
