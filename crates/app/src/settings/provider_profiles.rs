use crate::application::LyricsTranscriberApp;
use gpui::Context;
use lyrics_core::api_provider::{
    ApiKeyPersistenceMode, ApiProviderPreset, ApiProviderProfile, AudioModelDescriptor,
};
use lyrics_runtime::api_keys::{resolve_api_key, ResolvedApiKey};
use lyrics_runtime::model_testing::{ConnectionTestDetail, ConnectionTestResult};
use uuid::Uuid;

impl LyricsTranscriberApp {
    pub(crate) fn provider_preset_label(&self, preset: ApiProviderPreset) -> &'static str {
        match preset {
            ApiProviderPreset::CustomOpenAiChatAudio => self.text("provider-custom-chat"),
            ApiProviderPreset::CustomOpenAiTranscription => self.text("provider-custom-whisper"),
            _ => preset.label(),
        }
    }

    pub(crate) fn provider_preset_description(&self, preset: ApiProviderPreset) -> &'static str {
        match preset {
            ApiProviderPreset::GoogleGemini => self.text("provider-description-gemini"),
            ApiProviderPreset::OpenRouter => self.text("provider-description-openrouter"),
            ApiProviderPreset::OpenAiChatAudio => self.text("provider-description-openai-chat"),
            ApiProviderPreset::OpenAiTranscription | ApiProviderPreset::GroqTranscription => {
                self.text("provider-description-whisper")
            }
            ApiProviderPreset::CustomOpenAiChatAudio
            | ApiProviderPreset::CustomOpenAiTranscription
            | ApiProviderPreset::CustomGemini => self.text("provider-description-custom"),
        }
    }

    pub(crate) fn active_profile(&self) -> Option<ApiProviderProfile> {
        self.settings.active_api_profile().cloned()
    }

    pub(crate) fn request_timeout_input_value(&self, cx: &gpui::App) -> Option<u64> {
        self.text_inputs
            .request_timeout
            .read(cx)
            .content()
            .trim()
            .parse::<u64>()
            .ok()
            .filter(|seconds| (15..=3_600).contains(seconds))
    }

    pub(crate) fn editing_profile(&self, cx: &gpui::App) -> ApiProviderProfile {
        let mut profile = self
            .settings
            .api_profiles
            .iter()
            .find(|profile| profile.id == self.editing_profile_id)
            .or_else(|| {
                self.settings
                    .api_profiles
                    .iter()
                    .find(|profile| profile.preset == self.active_preset)
            })
            .cloned()
            .unwrap_or_else(|| {
                let mut profile = ApiProviderProfile::new(self.active_preset);
                profile.id = self.editing_profile_id;
                profile
            });
        profile.base_url = self
            .text_inputs
            .api_endpoint
            .read(cx)
            .content()
            .trim()
            .to_string();
        profile.selected_model_id = self
            .text_inputs
            .model_id
            .read(cx)
            .content()
            .trim()
            .to_string();
        if let Some(timeout_seconds) = self.request_timeout_input_value(cx) {
            profile.request_timeout_seconds = timeout_seconds;
        }
        profile.api_key_persistence = if self.save_api_key_encrypted {
            ApiKeyPersistenceMode::Encrypted
        } else {
            ApiKeyPersistenceMode::SessionOnly
        };
        profile.thinking_effort = self.editing_thinking_effort;
        profile.discovered_thinking_support = self.editing_discovered_thinking_support.clone();
        profile.remember_selected_model_thinking_support(&self.discovered_models);
        profile
    }

    pub(crate) fn remember_discovered_thinking_support(&mut self, cx: &mut Context<Self>) {
        self.editing_discovered_thinking_support =
            self.editing_profile(cx).discovered_thinking_support;
        let Some(saved_profile) = self
            .settings
            .api_profiles
            .iter_mut()
            .find(|profile| profile.id == self.editing_profile_id)
        else {
            return;
        };
        let previous_support = saved_profile.discovered_thinking_support.clone();
        saved_profile.remember_selected_model_thinking_support(&self.discovered_models);
        if saved_profile.discovered_thinking_support != previous_support {
            self.persist_settings(cx);
        }
    }

    pub(crate) fn resolved_api_key(
        &self,
        profile: &ApiProviderProfile,
        cx: &gpui::App,
    ) -> Option<ResolvedApiKey> {
        let input_key = self
            .text_inputs
            .api_key
            .read(cx)
            .content()
            .trim()
            .to_string();
        let session_key = if input_key.is_empty() {
            self.session_api_keys.get(&profile.id).cloned()
        } else {
            Some(input_key)
        };
        resolve_api_key(&self.paths, profile, session_key.as_deref())
    }

    pub(crate) fn profile_ready_for_generation(
        &self,
        profile: &ApiProviderProfile,
        cx: &gpui::App,
    ) -> bool {
        profile.is_configured()
            && (self.resolved_api_key(profile, cx).is_some()
                || endpoint_allows_missing_api_key(&profile.base_url))
    }

    pub(crate) fn active_profile_ready_for_generation(&self, cx: &gpui::App) -> bool {
        self.active_profile()
            .is_some_and(|profile| self.profile_ready_for_generation(&profile, cx))
    }

    pub(crate) fn finish_model_discovery(
        &mut self,
        profile_id: Uuid,
        result: Result<Vec<AudioModelDescriptor>, String>,
        cx: &mut Context<Self>,
    ) {
        self.model_discovery_running = false;
        if profile_id != self.editing_profile_id {
            return;
        }
        match result {
            Ok(models) => {
                self.model_discovery_message =
                    Some(format!("{} {}", models.len(), self.text("models-found")));
                self.discovered_models = models;
                self.remember_discovered_thinking_support(cx);
            }
            Err(error) => {
                self.discovered_models.clear();
                self.log_runtime_error(format!("audio model discovery failed: {error}"), cx);
                self.model_discovery_message = Some(error);
            }
        }
    }

    pub(crate) fn finish_connection_test(
        &mut self,
        result: Result<ConnectionTestResult, String>,
        cx: &mut Context<Self>,
    ) {
        self.connection_test_running = false;
        self.connection_test_message = Some(match result {
            Ok(test) => format!(
                "{} · {} ({:.1}s)",
                self.text("connection-succeeded"),
                self.text(match test.detail {
                    ConnectionTestDetail::ReturnedTimestampedLyrics => "connection-detail-lyrics",
                    ConnectionTestDetail::SilentProbeReturnedNoLyrics => {
                        "connection-detail-silent"
                    }
                }),
                test.latency.as_secs_f32()
            ),
            Err(error) => {
                self.log_runtime_error(format!("provider connection test failed: {error}"), cx);
                error
            }
        });
    }
}

fn endpoint_allows_missing_api_key(base_url: &str) -> bool {
    lyrics_runtime::http::normalize_base_url(base_url)
        .map(|url| lyrics_runtime::http::is_loopback_url(&url))
        .unwrap_or(false)
}
