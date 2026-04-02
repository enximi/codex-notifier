use winrt_notification::{Duration, Sound, Toast};

pub struct NotificationContent {
    pub title: String,
    pub message: String,
}

impl NotificationContent {
    pub fn new(title: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            message: message.into(),
        }
    }
}

pub fn send_toast_notification(content: &NotificationContent) -> winrt_notification::Result<()> {
    Toast::new(Toast::POWERSHELL_APP_ID)
        .title(&content.title)
        .text1(&content.message)
        .sound(Some(Sound::Default))
        .duration(Duration::Short)
        .show()
}
