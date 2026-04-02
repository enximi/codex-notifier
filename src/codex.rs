use serde::Deserialize;
use serde_json::Value;

use crate::notification::NotificationContent;

const CODEX_DEFAULT_TITLE: &str = "Codex";
const CODEX_DEFAULT_MESSAGE: &str = "Agent turn complete.";
const TITLE_LIMIT: usize = 80;
const INPUT_LIMIT: usize = 220;

#[derive(Debug, Deserialize)]
struct CodexPayload {
    #[serde(default)]
    r#type: String,
    #[serde(default, rename = "last-assistant-message")]
    last_assistant_message: String,
    #[serde(default)]
    cwd: String,
    #[serde(default, rename = "input-messages")]
    input_messages: Vec<Value>,
}

pub fn parse_codex_notification_content(json: &str) -> Option<NotificationContent> {
    let payload = serde_json::from_str::<CodexPayload>(json).ok()?;
    build_codex_notification_content(payload)
}

fn build_codex_notification_content(payload: CodexPayload) -> Option<NotificationContent> {
    if payload.r#type != "agent-turn-complete" {
        return None;
    }

    let title = if payload.last_assistant_message.trim().is_empty() {
        CODEX_DEFAULT_TITLE.to_string()
    } else {
        format!(
            "{CODEX_DEFAULT_TITLE}: {}",
            truncate(
                &collapse_whitespace(&payload.last_assistant_message),
                TITLE_LIMIT
            )
        )
    };

    let mut message_parts = Vec::new();

    if !payload.cwd.trim().is_empty() {
        message_parts.push(format!("cwd: {}", payload.cwd.trim()));
    }

    let joined_input = payload
        .input_messages
        .iter()
        .map(json_value_to_text)
        .collect::<Vec<_>>()
        .join(" ");
    let joined_input = truncate(&collapse_whitespace(&joined_input), INPUT_LIMIT);
    if !joined_input.is_empty() {
        message_parts.push(joined_input);
    }

    let message = if message_parts.is_empty() {
        CODEX_DEFAULT_MESSAGE.to_string()
    } else {
        message_parts.join("\n")
    };

    Some(NotificationContent::new(title, message))
}

fn json_value_to_text(value: &Value) -> String {
    match value {
        Value::Null => String::new(),
        Value::String(text) => text.clone(),
        other => other.to_string(),
    }
}

fn collapse_whitespace(input: &str) -> String {
    input.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn truncate(input: &str, max_len: usize) -> String {
    let mut chars = input.chars();
    let truncated: String = chars.by_ref().take(max_len).collect();

    if chars.next().is_some() {
        let keep_len = max_len.saturating_sub(3);
        format!("{}...", input.chars().take(keep_len).collect::<String>())
    } else {
        truncated
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn ignores_non_completion_payloads() {
        let payload = CodexPayload {
            r#type: "assistant-message".to_string(),
            last_assistant_message: String::new(),
            cwd: String::new(),
            input_messages: Vec::new(),
        };

        assert!(build_codex_notification_content(payload).is_none());
    }

    #[test]
    fn builds_codex_notification_from_payload() {
        let payload = CodexPayload {
            r#type: "agent-turn-complete".to_string(),
            last_assistant_message: " Finished  writing   the feature ".to_string(),
            cwd: "D:\\projects\\codex-notifier".to_string(),
            input_messages: vec![
                Value::String("please add notifications".to_string()),
                Value::String("and keep it simple".to_string()),
            ],
        };

        let content = build_codex_notification_content(payload).unwrap();
        assert_eq!(content.title, "Codex: Finished writing the feature");
        assert_eq!(
            content.message,
            "cwd: D:\\projects\\codex-notifier\nplease add notifications and keep it simple"
        );
    }

    #[test]
    fn falls_back_to_default_title_and_message_when_payload_has_no_display_content() {
        let payload = CodexPayload {
            r#type: "agent-turn-complete".to_string(),
            last_assistant_message: "   ".to_string(),
            cwd: String::new(),
            input_messages: Vec::new(),
        };

        let content = build_codex_notification_content(payload).unwrap();
        assert_eq!(content.title, CODEX_DEFAULT_TITLE);
        assert_eq!(content.message, CODEX_DEFAULT_MESSAGE);
    }

    #[test]
    fn serializes_non_string_input_messages() {
        let payload = CodexPayload {
            r#type: "agent-turn-complete".to_string(),
            last_assistant_message: String::new(),
            cwd: String::new(),
            input_messages: vec![json!({"role": "user", "content": "hello"}), json!(42)],
        };

        let content = build_codex_notification_content(payload).unwrap();
        assert_eq!(content.message, r#"{"content":"hello","role":"user"} 42"#);
    }

    #[test]
    fn truncates_long_assistant_messages() {
        let payload = CodexPayload {
            r#type: "agent-turn-complete".to_string(),
            last_assistant_message: "a".repeat(TITLE_LIMIT + 20),
            cwd: String::new(),
            input_messages: Vec::new(),
        };

        let content = build_codex_notification_content(payload).unwrap();
        let expected_prefix = format!("{CODEX_DEFAULT_TITLE}: ");

        assert!(content.title.starts_with(&expected_prefix));
        assert!(content.title.ends_with("..."));
        assert_eq!(
            content.title.chars().count(),
            expected_prefix.chars().count() + TITLE_LIMIT
        );
    }
}
