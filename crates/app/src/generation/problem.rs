use crate::application::LyricsTranscriberApp;
use crate::controls::{button_with_icon, ButtonTone};
use crate::icons::Icon;
use crate::theme::Theme;
use gpui::{prelude::*, AnyElement, Context};
use serde_json::Value;

const KEY_PROBLEM_SIGNS: [&str; 7] = [
    "api key",
    "api_key",
    "401",
    "403",
    "unauthorized",
    "unauthenticated",
    "permission_denied",
];

const CONNECTION_PROBLEM_SIGNS: [&str; 4] = [
    "error sending request",
    "http request failed",
    "connection refused",
    "dns error",
];

const CONNECTING_SIGNS: [&str; 2] = ["(connect)", "connection timed out"];

const WRITE_PERMISSION_SIGNS: [&str; 4] = [
    "permission denied",
    "operation not permitted",
    "read-only file system",
    WINDOWS_ACCESS_DENIED_SIGN,
];

const DISK_FULL_SIGNS: [&str; 3] = [
    "no space left on device",
    "disk quota exceeded",
    WINDOWS_DISK_FULL_SIGN,
];

const WINDOWS_ACCESS_DENIED_SIGN: &str = if cfg!(windows) {
    "(os error 5)"
} else {
    "access is denied"
};

const WINDOWS_DISK_FULL_SIGN: &str = if cfg!(windows) {
    "(os error 112)"
} else {
    "not enough space on the disk"
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum FailureRemedy {
    CheckApiKey,
    CheckConnection,
    RaiseTimeout,
    TryAgain,
}

impl FailureRemedy {
    pub(crate) fn for_message(message: &str) -> Self {
        let message = message.to_ascii_lowercase();
        let has_any = |signs: &[&str]| signs.iter().any(|sign| message.contains(sign));
        if has_any(&KEY_PROBLEM_SIGNS) {
            Self::CheckApiKey
        } else if message.contains("timed out") && !has_any(&CONNECTING_SIGNS) {
            Self::RaiseTimeout
        } else if has_any(&CONNECTION_PROBLEM_SIGNS) {
            Self::CheckConnection
        } else {
            Self::TryAgain
        }
    }

    pub(crate) fn message_key(self, general_message_key: &'static str) -> &'static str {
        match self {
            Self::CheckApiKey => "api-key-rejected",
            Self::CheckConnection => "provider-unreachable",
            Self::RaiseTimeout => "model-took-too-long",
            Self::TryAgain => general_message_key,
        }
    }
}

impl LyricsTranscriberApp {
    pub(crate) fn failure_remedy_button(
        &self,
        theme: Theme,
        remedy: FailureRemedy,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let (icon, label_key) = match remedy {
            FailureRemedy::CheckApiKey => (Icon::Key, "check-api-key"),
            FailureRemedy::RaiseTimeout => (Icon::Clock, "change-timeout"),
            FailureRemedy::CheckConnection | FailureRemedy::TryAgain => return None,
        };
        Some(
            button_with_icon(
                theme,
                label_key,
                icon,
                self.text(label_key),
                ButtonTone::Secondary,
                true,
                cx.listener(move |this, _, window, cx| {
                    this.open_menu = None;
                    if remedy == FailureRemedy::RaiseTimeout {
                        this.edit_request_timeout(window, cx);
                    } else {
                        this.edit_api_key(window, cx);
                    }
                }),
            )
            .into_any_element(),
        )
    }
}

pub(crate) fn export_problem_key(reason: &str) -> &'static str {
    let reason = reason.to_ascii_lowercase();
    let has_any = |signs: &[&str]| signs.iter().any(|sign| reason.contains(sign));
    if has_any(&WRITE_PERMISSION_SIGNS) {
        "export-not-allowed"
    } else if has_any(&DISK_FULL_SIGNS) {
        "export-disk-full"
    } else {
        "export-failed"
    }
}

pub(crate) fn readable_failure_reason(reason: &str) -> String {
    let provider_message = reason.find('{').and_then(|start| {
        let body = serde_json::from_str::<Value>(&reason[start..]).ok()?;
        let error = body.get("error").unwrap_or(&body);
        error
            .get("message")
            .unwrap_or(error)
            .as_str()
            .map(|message| {
                format!(
                    "{}: {message}",
                    reason[..start].trim_end_matches([':', ' '])
                )
            })
    });
    provider_message.unwrap_or_else(|| reason.to_string())
}
