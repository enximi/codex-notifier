# codex-notifier

[中文说明](./README.zh.md)

A small Windows notifier that turns Codex events or manual messages into desktop alerts.

It currently does two things:

- Sends Windows Toast notifications
- Runs one default full-screen flash effect when a notification is sent

The goal of this project is simple: stay lightweight, direct, and easy to integrate into a local development setup.

## Platform

- Windows only

## Features

- Send manual notifications
- Accept Codex JSON payloads
- Convert `agent-turn-complete` events into readable notification titles and messages
- Always run the default flash effect when sending a notification

## CLI

Show help:

```powershell
codex-notifier --help
```

Send a manual notification:

```powershell
codex-notifier manual "Build finished" "The release build completed successfully."
```

Handle a Codex payload:

```powershell
codex-notifier codex --json "{...}"
```

If no subcommand is provided, the program sends a default test notification:

```powershell
codex-notifier
```

## Codex Integration

Build the release binary first:

```powershell
cargo build --release
```

Then point `notify` in `~/.codex/config.toml` to the release binary in this project, for example:

```toml
notify = [
  "D:\\path\\to\\codex-notifier\\target\\release\\codex-notifier.exe",
  "codex",
  "--json"
]
```

Codex passes the payload as the final argument to `--json`.

## Development

Run locally:

```powershell
cargo run -- manual "Test" "Hello from codex-notifier"
```

Format check:

```powershell
cargo fmt -- --check
```

Lint:

```powershell
cargo clippy --all-targets --all-features -- -D warnings
```

Tests:

```powershell
cargo test
```

Build release:

```powershell
cargo build --release
```

## Implementation Notes

- CLI parsing uses `clap`
- Codex payload parsing uses `serde` / `serde_json`
- Toast notifications use `winrt-notification`
- Full-screen flash uses `screen-flash = "0.1.1"`

## Project Layout

```text
src/
  app.rs            # Main application flow
  cli.rs            # Command-line argument definitions
  codex.rs          # Codex payload -> NotificationContent
  lib.rs            # Library entry point and exports
  main.rs           # Binary entry point
  notification.rs   # Windows Toast notification sending
```

## License

Licensed under either of the following, at your option:

- MIT License
- Apache License, Version 2.0
