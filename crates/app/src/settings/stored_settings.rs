use crate::application::{BackgroundEvent, LyricsTranscriberApp};
use crate::notifications::{NotificationAction, NotificationKind};
use gpui::Context;
use lyrics_core::api_provider::ApiProviderPreset;
use lyrics_runtime::api_keys::environment_variable_names;
use lyrics_storage::app_paths::{clear_directory_contents, open_in_file_manager, open_url};
use lyrics_storage::app_settings::save_settings;
use lyrics_storage::application_log::{append_application_log, redact_application_log_message};
use lyrics_storage::secret_store::load_profile_api_key;
use std::path::PathBuf;

impl LyricsTranscriberApp {
    pub(crate) fn persist_settings(&mut self, cx: &mut Context<Self>) {
        if let Err(error) = save_settings(&self.paths, &self.settings) {
            self.log_runtime_error(format!("failed to save settings: {error:#}"), cx);
            self.notify_user(
                NotificationKind::Error,
                format!("{}: {error}", self.text("settings-save-failed")),
                cx,
            );
        }
    }

    pub(crate) fn warn_about_reset_settings(&mut self, cx: &mut Context<Self>) {
        self.notify_user_with_action(
            NotificationKind::Warning,
            self.text("settings-load-warning"),
            Some(NotificationAction::OpenFolder(
                self.paths.config_dir.clone(),
            )),
            cx,
        );
    }

    pub(crate) fn log_runtime_error(&self, message: impl AsRef<str>, cx: &gpui::App) {
        let redacted_message =
            redact_application_log_message(message.as_ref(), &self.application_log_secrets(cx));
        append_application_log(&self.paths, "error", &redacted_message);
    }

    fn application_log_secrets(&self, cx: &gpui::App) -> Vec<String> {
        let mut secrets = Vec::new();
        let session_key = self
            .text_inputs
            .api_key
            .read(cx)
            .content()
            .trim()
            .to_string();
        if !session_key.is_empty() {
            secrets.push(session_key);
        }
        secrets.extend(self.settings.api_profiles.iter().filter_map(|profile| {
            load_profile_api_key(&self.paths, profile.id)
                .ok()
                .flatten()
                .map(|(secret, _backend)| secret)
        }));
        secrets.extend(self.model_connection.session_api_keys.values().cloned());
        for preset in ApiProviderPreset::ordered() {
            for variable_name in environment_variable_names(*preset) {
                if let Ok(secret) = std::env::var(variable_name) {
                    let secret = secret.trim().to_string();
                    if !secret.is_empty() {
                        secrets.push(secret);
                    }
                }
            }
        }
        secrets.sort();
        secrets.dedup();
        secrets
    }

    pub(crate) fn clear_cache(&mut self) {
        let cache_directory = self.paths.cache_dir.clone();
        let sender = self.background_event_sender.clone();
        std::thread::spawn(move || {
            let result =
                clear_directory_contents(&cache_directory).map_err(|error| format!("{error:#}"));
            let _ = sender.send_blocking(BackgroundEvent::CacheCleared { result });
        });
    }

    pub(crate) fn finish_clearing_cache(
        &mut self,
        result: Result<(), String>,
        cx: &mut Context<Self>,
    ) {
        match result {
            Ok(()) => {
                self.notify_user(NotificationKind::Success, self.text("cache-cleared"), cx);
            }
            Err(error) => {
                self.log_runtime_error(format!("cache clearing failed: {error}"), cx);
                self.notify_user(NotificationKind::Error, error, cx);
            }
        }
    }

    pub(crate) fn open_web_page(&mut self, page: &str, cx: &mut Context<Self>) {
        if let Err(error) = open_url(page) {
            self.log_runtime_error(format!("failed to open {page}: {error:#}"), cx);
            self.notify_user_with_action(
                NotificationKind::Error,
                self.text_with("open-page-failed", &[("page", page)]),
                Some(NotificationAction::CopyText(page.to_string())),
                cx,
            );
        }
    }

    pub(crate) fn open_storage_path(&mut self, path: PathBuf, _cx: &mut Context<Self>) {
        let sender = self.background_event_sender.clone();
        std::thread::spawn(move || {
            let result = open_in_file_manager(&path).map_err(|error| format!("{error:#}"));
            let _ = sender.send_blocking(BackgroundEvent::StoragePathOpenFinished { path, result });
        });
    }

    pub(crate) fn finish_opening_storage_path(
        &mut self,
        path: PathBuf,
        result: Result<(), String>,
        cx: &mut Context<Self>,
    ) {
        if let Err(error) = result {
            self.log_runtime_error(format!("failed to open {}: {error}", path.display()), cx);
            self.notify_user_with_action(
                NotificationKind::Error,
                format!("{}: {}", self.text("open-folder-failed"), path.display()),
                Some(NotificationAction::CopyText(path.display().to_string())),
                cx,
            );
        }
    }
}
