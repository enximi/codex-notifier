use clap::{Parser, Subcommand};

#[derive(Debug, Parser)]
#[command(name = "codex-notifier")]
#[command(about = "Send Windows notifications for Codex events or manual messages.")]
pub struct Cli {
    /// Select the notification mode to run.
    #[command(subcommand)]
    pub command: Option<Command>,
}

#[derive(Debug, Subcommand)]
pub enum Command {
    /// Send a manual notification.
    Manual {
        /// Notification title.
        #[arg(value_name = "TITLE")]
        title: Option<String>,

        /// Notification body.
        #[arg(value_name = "MESSAGE")]
        message: Option<String>,
    },

    /// Handle a Codex event notification.
    Codex {
        /// Pass the Codex event payload as a single JSON string.
        #[arg(long, value_name = "JSON")]
        json: String,
    },
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_manual_notification_args() {
        let cli = Cli::try_parse_from(["codex-notifier", "manual", "Hello", "World"]).unwrap();

        match cli.command.unwrap() {
            Command::Manual { title, message } => {
                assert_eq!(title.as_deref(), Some("Hello"));
                assert_eq!(message.as_deref(), Some("World"));
            }
            Command::Codex { .. } => panic!("expected the manual subcommand"),
        }
    }

    #[test]
    fn parses_explicit_codex_json_arg() {
        let cli = Cli::try_parse_from([
            "codex-notifier",
            "codex",
            "--json",
            r#"{"type":"agent-turn-complete"}"#,
        ])
        .unwrap();

        match cli.command.unwrap() {
            Command::Codex { json } => {
                assert_eq!(json, r#"{"type":"agent-turn-complete"}"#);
            }
            Command::Manual { .. } => panic!("expected the codex subcommand"),
        }
    }
}
