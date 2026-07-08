# rust-discord-bot-template

A Rust Discord bot template built on [twilight-rs](https://twilight.rs) and [sea-orm](https://www.sea-ql.org/SeaORM/), with a typed slash-command system and a database layer that works against both PostgreSQL and SQLite.

## Prerequisites

- Rust (stable toolchain)
- A Discord application/bot: create one at the [Discord Developer Portal](https://discord.com/developers/applications), grab the bot token, and invite it to a server with the `applications.commands` scope.
- Optionally, [`sea-orm-cli`](https://www.sea-ql.org/SeaORM/docs/generate-entity/sea-orm-cli/) if you want to author new migrations with `sea-orm-cli migrate generate`.

## Setup

1. Copy `.env.example` to `.env` and fill in `DISCORD_TOKEN` and `DATABASE_URL` (SQLite works out of the box with no extra setup; swap in a Postgres URL if you prefer).
2. Register slash commands:
   - `cargo run -- --register <your_dev_guild_id>` — registers instantly to one guild. Use this while developing.
   - `cargo run -- --register` — registers globally (can take up to an hour to propagate). Use this for production.
3. Run the bot: `cargo run`. Migrations run automatically on startup, and every guild the bot is currently in is upserted into the `guilds` table on boot.

## Base data model

Three entities ship by default under `src/entities/`:

- `user` (`users` table) — `user_id` (Discord snowflake, stored as a string) primary key.
- `guild` (`guilds` table) — `guild_id` primary key, `name`. Kept in sync automatically: upserted for every guild on bot startup, and updated in real time on Discord's `GuildUpdate` gateway event (see `src/guilds.rs` and the `Event::GuildUpdate` arm in `src/gateway.rs`).
- `guild_member` (`guild_members` table) — composite primary key (`user_id`, `guild_id`), with `belongs_to` relations to both `user` and `guild` (foreign keys with `ON DELETE CASCADE`).

Nothing populates `guild_members` yet — wire it up from whichever event/command tracks member join/leave for your bot.

## Adding a new command

Look at `src/commands/ping.rs` as a reference. Each command is a struct deriving `CommandModel`/`CreateCommand` from `twilight-interactions`, paired with a `SlashCommand` trait impl. To add your own:

1. Create `src/commands/your_command.rs` following the pattern in `ping.rs`.
2. Add `mod your_command;` and register it in `all_commands()` in `src/commands/mod.rs`.
3. Re-run `cargo run -- --register <guild_id>` to push the new command definition to Discord.

If your command needs to read/write the database, use `ctx.db` (a `sea_orm::DatabaseConnection`) inside `run()`.

## Adding a new migration

Add a new file under `migration/src/`, following the `mYYYYMMDD_HHMMSS_description.rs` naming convention, and add it to `Migrator::migrations()` in `migration/src/lib.rs`. Define a matching entity under `src/entities/`. Keep column types cross-database-safe: the base entities store Discord snowflake IDs as `string()` columns for simplicity; `big_integer` is also portable across Postgres/SQLite if you'd rather keep IDs numeric. Either way, avoid `.unsigned()` (no unsigned integer type in Postgres) and Postgres-only types like `jsonb`/arrays.

You can also run migrations manually against `DATABASE_URL` without starting the bot:

```
cargo run -p migration -- up
cargo run -p migration -- down
cargo run -p migration -- status
```

## Project layout

- `src/main.rs` — entrypoint: config, logging, CLI parsing, dispatch to registration or the gateway.
- `src/cli.rs` — `--register [guild_id]` flag.
- `src/commands/` — the `SlashCommand` trait, the command registry, and one file per command.
- `src/entities/` — sea-orm entities (`user`, `guild`, `guild_member` ship by default; add more alongside a migration).
- `src/guilds.rs` — guild upsert helper, used both at startup and from the `GuildUpdate` gateway handler.
- `src/gateway.rs` — shard startup and the event loop.
- `src/context.rs` — shared bot state (`http`, `db`, `cache`, command registry, config), passed around as `Arc<Context>`.
- `migration/` — sea-orm-migration crate; a separate workspace member per the standard sea-orm layout.
