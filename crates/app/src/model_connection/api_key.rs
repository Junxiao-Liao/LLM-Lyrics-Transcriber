use crate::application::LyricsTranscriberApp;
use crate::notifications::NotificationKind;
use gpui::Context;
use lyrics_core::api_provider::{ApiKeyPersistenceMode, ApiProviderProfile};
use lyrics_runtime::api_keys::{resolve_api_key, ApiKeySource, ResolvedApiKey};
use lyrics_storage::encrypted_vault::masked_api_key_fingerprint;
use lyrics_storage::secret_store::{delete_profile_api_key, store_profile_api_key};

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ActiveApiKey {
    pub(super) source: ApiKeySource,
    pub(super) masked_fingerprint: String,
}

impl ActiveApiKey {
    pub(super) fn comes_from_environment(&self) -> bool {
        matches!(self.source, ApiKeySource::EnvironmentVariable(_))
    }
}

impl LyricsTranscriberApp {
    pub(crate) fn resolved_api_key(&self, profile: &ApiProviderProfile) -> Option<ResolvedApiKey> {
        let session_key = self.model_connection.session_api_keys.get(&profile.id);
        resolve_api_key(&self.paths, profile, session_key.map(String::as_str))
    }

    pub(super) fn refresh_active_api_key(&mut self, cx: &mut Context<Self>) {
        self.model_connection.active_api_key = self
            .settings
            .active_api_profile()
            .and_then(|profile| self.resolved_api_key(profile))
            .map(|key| ActiveApiKey {
                masked_fingerprint: masked_api_key_fingerprint(&key.secret),
                source: key.source,
            });
        self.show_api_key_placeholder(cx);
    }

    pub(crate) fn show_api_key_placeholder(&self, cx: &mut Context<Self>) {
        let placeholder = match &self.model_connection.active_api_key {
            Some(ActiveApiKey {
                source: ApiKeySource::EnvironmentVariable(name),
                ..
            }) => name.clone(),
            Some(key) => key.masked_fingerprint.clone(),
            None => self.text("api-key-placeholder").to_string(),
        };
        self.text_inputs
            .api_key
            .update(cx, |input, _| input.set_placeholder(&placeholder));
    }

    pub(super) fn typed_api_key(&self, cx: &gpui::App) -> Option<String> {
        let key = self.text_inputs.api_key.read(cx).content();
        let key = key.trim();
        (!key.is_empty()).then(|| key.to_string())
    }

    pub(crate) fn commit_typed_api_key(&mut self, cx: &mut Context<Self>) -> bool {
        let Some((key, profile)) = self.typed_api_key(cx).zip(self.active_profile()) else {
            return true;
        };
        if !self.keep_api_key(&profile, &key, cx) {
            return false;
        }
        self.clear_typed_api_key(cx);
        self.refresh_active_api_key(cx);
        self.forget_loaded_models();
        self.load_models_when_possible(cx);
        cx.notify();
        true
    }

    pub(crate) fn clear_typed_api_key(&self, cx: &mut Context<Self>) {
        self.text_inputs.api_key.update(cx, |input, _| {
            input.set_content("");
            input.set_mask_display(true);
        });
    }

    fn keep_api_key(
        &mut self,
        profile: &ApiProviderProfile,
        key: &str,
        cx: &mut Context<Self>,
    ) -> bool {
        if profile.persists_api_keys() {
            if let Err(error) = store_profile_api_key(&self.paths, profile.id, key) {
                self.log_runtime_error(format!("failed to save API key: {error:#}"), cx);
                self.notify_user(
                    NotificationKind::Error,
                    self.text_with("api-key-not-saved", &[("reason", &format!("{error:#}"))]),
                    cx,
                );
                return false;
            }
            self.model_connection.session_api_keys.remove(&profile.id);
        } else {
            self.model_connection
                .session_api_keys
                .insert(profile.id, key.to_string());
        }
        true
    }

    pub(super) fn remove_active_api_key(&mut self, cx: &mut Context<Self>) {
        let Some(profile) = self.active_profile() else {
            return;
        };
        if let Err(error) = delete_profile_api_key(&self.paths, profile.id) {
            self.log_runtime_error(format!("failed to delete API key: {error:#}"), cx);
            self.notify_user(NotificationKind::Error, format!("{error:#}"), cx);
            return;
        }
        self.model_connection.session_api_keys.remove(&profile.id);
        self.refresh_active_api_key(cx);
        self.forget_loaded_models();
        cx.notify();
    }

    pub(super) fn change_api_key_storage(
        &mut self,
        persistence: ApiKeyPersistenceMode,
        cx: &mut Context<Self>,
    ) {
        let Some(profile) = self
            .active_profile()
            .filter(|profile| profile.api_key_persistence != persistence)
        else {
            return;
        };
        let current_key = self
            .resolved_api_key(&profile)
            .filter(|key| !matches!(key.source, ApiKeySource::EnvironmentVariable(_)));
        let changed_profile = ApiProviderProfile {
            api_key_persistence: persistence,
            ..profile.clone()
        };
        if let Some(key) = current_key {
            if !self.keep_api_key(&changed_profile, &key.secret, cx) {
                return;
            }
        }
        if !changed_profile.persists_api_keys() {
            if let Err(error) = delete_profile_api_key(&self.paths, profile.id) {
                self.log_runtime_error(format!("failed to delete API key: {error:#}"), cx);
                self.notify_user(NotificationKind::Error, format!("{error:#}"), cx);
                return;
            }
        }
        self.settings.upsert_api_profile(changed_profile);
        self.persist_settings(cx);
        self.refresh_active_api_key(cx);
        cx.notify();
    }
}
