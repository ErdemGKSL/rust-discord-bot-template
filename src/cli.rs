use clap::Parser;

#[derive(Parser)]
#[command(name = "bot")]
pub struct Cli {
    /// Register slash commands and exit. Omit a value for global registration
    /// (up to 1h to propagate); pass a guild ID for instant guild-scoped
    /// registration (recommended during development).
    #[arg(long, num_args = 0..=1)]
    pub register: Option<Option<u64>>,
}
