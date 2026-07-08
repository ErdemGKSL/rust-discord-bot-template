# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Commands

```sh
cargo build                              # build
cargo run                                # run the bot (migrations run automatically on startup)
cargo run -- --register <guild_id>       # register slash commands to one guild (instant; use during dev)
cargo run -- --register                  # register slash commands globally (up to 1h to propagate)
cargo run -p migration -- up|down|status # run migrations manually without starting the bot
cargo clippy                             # lint
cargo fmt                                # format
```

Requires a `.env` (copy from `.env.example`) with `DISCORD_TOKEN` and `DATABASE_URL`. SQLite (`sqlite://bot.db?mode=rwc`) works with no setup; Postgres URLs also work. `RUST_LOG` controls tracing verbosity.

## Architecture

Cargo workspace with two members: the bot crate (root) and `migration/` (sea-orm-migration crate). Built on twilight 0.17 (Discord) and sea-orm 1.1 (database, works against both PostgreSQL and SQLite).

**Startup flow** (`src/main.rs`): load config from env → create twilight HTTP client and fetch application id → if `--register` (`src/cli.rs`), push command definitions to Discord via `src/register.rs` and exit → otherwise connect DB and run migrations (`src/db.rs`), build the command registry and event handler list, wrap everything in `Arc<Context>` (`src/context.rs`: `http`, `db`, `cache`, `registry`, `event_handlers`, `config`), upsert all current guilds (`src/guilds.rs`), then enter the gateway loop.

**Gateway** (`src/gateway.rs`): spawns one tokio task per recommended shard with a `watch`-channel shutdown on ctrl-c. Runs with only the non-privileged `GUILDS` intent. The shard's `EventTypeFlags` are not `all()` but computed by `events::subscribed_event_types` — the union of every registered handler's `event_types()` — so only subscribed events are decoded. Received events update the in-memory cache, then go to `events::dispatch`.

**Command system** (`src/commands/mod.rs`): each command is a file in `src/commands/` implementing the `SlashCommand` trait (`name`, `definition`, `run`, and optional `autocomplete`). Commands are looked up by name in a `HashMap` registry built from `all_commands()`. To add a command: create the file, add `mod` + entry in `all_commands()`, then re-run `cargo run -- --register <guild_id>`. Command errors (`BotError`, `src/error.rs`) are logged, not surfaced to the Discord user.

- *No options*: derive `CreateCommand` on the trait struct itself — see `ping.rs`.
- *Options*: declare a separate options struct deriving `CommandModel` + `CreateCommand` (doc comments become option descriptions), return `Options::create_command().into()` from `definition()`, and parse with `Options::from_interaction(data.clone().into())?` inside `run` — see `echo.rs` for the reference pattern.
- *Autocomplete*: mark the option `#[command(autocomplete = true)]`, add a partial model deriving `CommandModel` with `#[command(autocomplete = true)]` whose fields are `AutocompleteValue<T>`, and override the trait's `autocomplete()` to return `Vec<CommandOptionChoice>` — `commands::dispatch` routes `ApplicationCommandAutocomplete` interactions to it and sends the response (capped at Discord's 25-choice limit) automatically; see `echo.rs`.

**Event system** (`src/events/mod.rs`): each handler is a file in `src/events/` implementing the `EventHandler` trait (`event_types`, `handle`) — see `guild_update.rs` for the reference pattern (`interaction_create.rs` is the one that forwards `InteractionCreate` into the command registry). `event_types()` returns the `EventTypeFlags` the handler cares about; `events::dispatch` runs every handler whose flags match the incoming event, each on its own spawned task, so one handler failing or blocking doesn't affect the others. To add a handler: create the file, add an entry in `all_handlers()` — its `event_types()` are automatically included in what the shard receives. Handler errors are logged, not propagated. Caveat: because the shard only receives subscribed event types, `ctx.cache` is only populated from those events — if you read something from the cache, make sure a handler subscribes to the event types that populate it.

**Data layer**: entities live in `src/entities/` (`user`, `guild`, `guild_member`); Discord snowflake IDs are stored as strings. `guild_member` has a composite PK (`user_id`, `guild_id`) with `ON DELETE CASCADE` FKs to both. Nothing populates `guild_members` yet — it's a template hook. Migrations live in `migration/src/` named `mYYYYMMDD_HHMMSS_description.rs` and must be added to `Migrator::migrations()` in `migration/src/lib.rs`; each migration should have a matching entity.

**Utils** (`src/utils/`): standalone helper modules that aren't commands, event handlers, or entities go here as their own file (e.g. `src/utils/guilds.rs`), re-exported from `src/utils/mod.rs` (`pub mod <name>;`) and called as `utils::<name>::...`. The root (`src/main.rs` and friends) should only hold the essential top-level files — new non-trivial logic modules belong in `utils/`, not the crate root.

**Cross-database constraint**: migrations must stay portable between Postgres and SQLite — use `string()` (or `big_integer`) for snowflakes, avoid `.unsigned()` and Postgres-only types like `jsonb`/arrays.
