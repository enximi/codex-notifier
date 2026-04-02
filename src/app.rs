use std::process::ExitCode;

use screen_flash::{DefaultFlashEffect, flash_screen};

use crate::cli::{Cli, Command};
use crate::codex::parse_codex_notification_content;
use crate::notification::{NotificationContent, send_toast_notification};

const DEFAULT_TITLE: &str = "Codex Notifier";
const DEFAULT_MESSAGE: &str = "Test notification from codex-notifier.";

pub fn run(cli: Cli) -> ExitCode {
    let Some(content) = build_notification_content(cli) else {
        return ExitCode::SUCCESS;
    };

    let notify_result = send_toast_notification(&content);
    let flash_result =
        flash_screen(DefaultFlashEffect::default()).map_err(|error| error.to_string());

    match (notify_result, flash_result) {
        (Ok(()), Ok(())) => {
            println!("Notification sent: {}", content.title);
            ExitCode::SUCCESS
        }
        (Ok(()), Err(error)) => {
            println!("Notification sent: {}", content.title);
            eprintln!("Screen flash skipped: {error}");
            ExitCode::SUCCESS
        }
        (Err(error), Ok(())) => {
            eprintln!("Toast notification skipped: {error}");
            ExitCode::SUCCESS
        }
        (Err(notify_error), Err(flash_error)) => {
            eprintln!("Failed to send toast notification: {notify_error}");
            eprintln!("Failed to flash screen: {flash_error}");
            ExitCode::FAILURE
        }
    }
}

fn build_notification_content(cli: Cli) -> Option<NotificationContent> {
    match cli.command {
        Some(Command::Codex { json }) => parse_codex_notification_content(&json),
        Some(Command::Manual { title, message }) => {
            let title = title.unwrap_or_else(|| DEFAULT_TITLE.to_string());
            let message = message.unwrap_or_else(|| DEFAULT_MESSAGE.to_string());
            Some(NotificationContent::new(title, message))
        }
        None => Some(NotificationContent::new(DEFAULT_TITLE, DEFAULT_MESSAGE)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ignores_invalid_codex_payloads() {
        let cli = Cli {
            command: Some(Command::Codex {
                json: "not json".to_string(),
            }),
        };

        assert!(build_notification_content(cli).is_none());
    }

    #[test]
    fn uses_manual_title_and_message_when_plain_args_are_provided() {
        let cli = Cli {
            command: Some(Command::Manual {
                title: Some("Hello".to_string()),
                message: Some("World".to_string()),
            }),
        };

        let content = build_notification_content(cli).unwrap();
        assert_eq!(content.title, "Hello");
        assert_eq!(content.message, "World");
    }

    #[test]
    fn uses_default_manual_notification_when_no_subcommand_is_provided() {
        let cli = Cli { command: None };

        let content = build_notification_content(cli).unwrap();
        assert_eq!(content.title, DEFAULT_TITLE);
        assert_eq!(content.message, DEFAULT_MESSAGE);
    }
}
