use super::provider_groups::{provider_kind_key, ProviderGroup};
use super::{ConnectionTestState, ModelListState};
use crate::application::LyricsTranscriberApp;
use crate::notifications::{NotificationAction, NotificationKind};
use gpui::Context;
use lyrics_core::api_provider::{ApiProviderPreset, ApiProviderProfile, DiscoveredThinkingSupport};
use lyrics_core::thinking_effort::ThinkingEffort;
use lyrics_runtime::http::{is_loopback_url, normalize_base_url};
use lyrics_storage::secret_store::{
    delete_profile_api_key, load_profile_api_key, store_profile_api_key,
};
use uuid::Uuid;

const REQUEST_TIMEOUT_SECONDS: std::ops::RangeInclusive<u64> = 15..=3_600;

pub(crate) struct RemovedProviderProfile {
    profile: ApiProviderProfile,
    position: usize,
    was_active: bool,
    saved_api_key: Option<String>,
    session_api_key: Option<String>,
}

#[derive(Clone, Debug, Default)]
pub(crate) struct ChosenModel {
    model_id: String,
    thinking_support: Option<DiscoveredThinkingSupport>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum ServerAddressProblem {
    NotAnAddress,
    NotEncrypted,
}

impl LyricsTranscriberApp {
    pub(crate) fn active_profile(&self) -> Option<ApiProviderProfile> {
        self.settings.active_api_profile().cloned()
    }

    pub(crate) fn model_connection_is_ready(&self) -> bool {
        self.settings
            .active_api_profile()
            .is_some_and(|profile| profile.is_configured() && self.api_key_is_available(profile))
    }

    pub(super) fn api_key_is_available(&self, profile: &ApiProviderProfile) -> bool {
        self.model_connection.active_api_key.is_some()
            || normalize_base_url(&profile.base_url).is_ok_and(|url| is_loopback_url(&url))
    }

    pub(super) fn active_provider_group(&self) -> Option<ProviderGroup> {
        self.settings
            .active_api_profile()
            .map(|profile| ProviderGroup::of(profile.preset))
    }

    pub(super) fn provider_profile_name(&self, profile: &ApiProviderProfile) -> String {
        let group = ProviderGroup::of(profile.preset);
        let group_name = self.text(group.name_key());
        if group.presets().len() > 1 {
            format!(
                "{group_name} · {}",
                self.text(provider_kind_key(profile.preset))
            )
        } else {
            group_name.to_string()
        }
    }

    pub(super) fn choose_provider_group(&mut self, group: ProviderGroup, cx: &mut Context<Self>) {
        if self.active_provider_group() == Some(group) {
            return;
        }
        let preset = group
            .presets()
            .iter()
            .copied()
            .find(|preset| {
                self.settings
                    .api_profiles
                    .iter()
                    .any(|profile| profile.preset == *preset)
            })
            .unwrap_or(group.presets()[0]);
        self.choose_provider_preset(preset, cx);
    }

    pub(super) fn choose_provider_preset(
        &mut self,
        preset: ApiProviderPreset,
        cx: &mut Context<Self>,
    ) {
        let profile_id = self
            .settings
            .api_profiles
            .iter()
            .find(|profile| profile.preset == preset)
            .map(|profile| profile.id)
            .unwrap_or_else(|| {
                let profile = ApiProviderProfile::new(preset);
                let profile_id = profile.id;
                self.settings.upsert_api_profile(profile);
                profile_id
            });
        self.use_provider_profile(profile_id, cx);
    }

    pub(super) fn choose_provider_kind(
        &mut self,
        preset: ApiProviderPreset,
        cx: &mut Context<Self>,
    ) {
        let kind_has_profile = self
            .settings
            .api_profiles
            .iter()
            .any(|profile| profile.preset == preset);
        if kind_has_profile {
            self.choose_provider_preset(preset, cx);
            return;
        }
        self.commit_typed_api_key(cx);
        let Some(profile) = self.active_profile() else {
            return;
        };
        self.model_connection.models_chosen_before.insert(
            (profile.id, profile.preset),
            ChosenModel {
                model_id: profile.selected_model_id,
                thinking_support: profile.discovered_thinking_support,
            },
        );
        let chosen_model = self
            .model_connection
            .models_chosen_before
            .get(&(profile.id, preset))
            .cloned()
            .unwrap_or_default();
        self.change_active_profile(
            |profile| {
                profile.preset = preset;
                profile.protocol = preset.protocol();
                profile.display_name = preset.label().to_string();
                profile.selected_model_id = chosen_model.model_id;
                profile.discovered_thinking_support = chosen_model.thinking_support;
            },
            cx,
        );
        self.show_active_profile(cx);
        self.load_models_when_possible(cx);
    }

    pub(super) fn use_provider_profile(&mut self, profile_id: Uuid, cx: &mut Context<Self>) {
        if self.settings.active_api_profile_id == Some(profile_id) {
            return;
        }
        self.commit_typed_api_key(cx);
        self.forget_active_profile_without_details();
        self.settings.active_api_profile_id = Some(profile_id);
        self.persist_settings(cx);
        self.show_active_profile(cx);
        self.load_models_when_possible(cx);
    }

    fn forget_active_profile_without_details(&mut self) {
        let empty_profile_id = self
            .settings
            .active_api_profile()
            .filter(|profile| {
                profile.selected_model_id.is_empty()
                    && profile.base_url == profile.preset.default_base_url()
                    && self
                        .model_connection
                        .active_api_key
                        .as_ref()
                        .is_none_or(|key| key.comes_from_environment())
            })
            .map(|profile| profile.id);
        self.settings
            .api_profiles
            .retain(|profile| Some(profile.id) != empty_profile_id);
    }

    pub(crate) fn show_active_profile(&mut self, cx: &mut Context<Self>) {
        self.refresh_active_api_key(cx);
        self.forget_loaded_models();
        let (base_url, timeout_seconds) = self
            .settings
            .active_api_profile()
            .map(|profile| (profile.base_url.clone(), profile.request_timeout_seconds))
            .unwrap_or_default();
        self.text_inputs
            .api_key
            .update(cx, |input, _| input.set_content(""));
        self.text_inputs
            .server_address
            .update(cx, |input, _| input.set_content(&base_url));
        self.text_inputs.request_timeout.update(cx, |input, _| {
            input.set_content(&timeout_seconds.to_string())
        });
        cx.notify();
    }

    pub(super) fn forget_loaded_models(&mut self) {
        self.model_connection.models.clear();
        self.model_connection.model_list = ModelListState::NotLoaded;
        self.model_connection.model_list_request_number += 1;
        self.forget_connection_test();
    }

    pub(super) fn forget_connection_test(&mut self) {
        self.model_connection.connection_test = ConnectionTestState::NotTested;
        self.model_connection.connection_test_request_number += 1;
    }

    pub(super) fn change_active_profile(
        &mut self,
        change: impl FnOnce(&mut ApiProviderProfile),
        cx: &mut Context<Self>,
    ) {
        if let Some(profile) = self.settings.active_api_profile_mut() {
            change(profile);
            self.forget_connection_test();
            self.persist_settings(cx);
        }
        cx.notify();
    }

    pub(super) fn choose_model(&mut self, model_id: &str, cx: &mut Context<Self>) {
        let models = self.model_connection.models.clone();
        self.change_active_profile(
            |profile| {
                profile.selected_model_id = model_id.to_string();
                profile.remember_selected_model_thinking_support(&models);
            },
            cx,
        );
    }

    pub(super) fn choose_thinking_effort(
        &mut self,
        effort: Option<ThinkingEffort>,
        cx: &mut Context<Self>,
    ) {
        self.change_active_profile(|profile| profile.thinking_effort = effort, cx);
    }

    pub(super) fn server_address_problem(&self, cx: &gpui::App) -> Option<ServerAddressProblem> {
        let address = self.text_inputs.server_address.read(cx).content();
        if address.trim().is_empty() {
            return None;
        }
        match normalize_base_url(&address) {
            Ok(url) if url.scheme() == "https" || is_loopback_url(&url) => None,
            Ok(url) if url.scheme() == "http" => Some(ServerAddressProblem::NotEncrypted),
            _ => Some(ServerAddressProblem::NotAnAddress),
        }
    }

    pub(crate) fn save_typed_server_address(&mut self, cx: &mut Context<Self>) {
        let address = self
            .text_inputs
            .server_address
            .read(cx)
            .content()
            .trim()
            .to_string();
        let changed = self
            .settings
            .active_api_profile()
            .is_some_and(|profile| profile.base_url != address);
        if changed && self.server_address_problem(cx).is_none() {
            self.forget_loaded_models();
            self.change_active_profile(|profile| profile.base_url = address, cx);
        }
        cx.notify();
    }

    pub(super) fn connection_can_be_tested(&self, cx: &gpui::App) -> bool {
        self.model_connection_is_ready()
            && self.server_address_problem(cx).is_none()
            && self.typed_request_timeout(cx).is_some()
    }

    pub(super) fn typed_request_timeout(&self, cx: &gpui::App) -> Option<u64> {
        self.text_inputs
            .request_timeout
            .read(cx)
            .content()
            .trim()
            .parse::<u64>()
            .ok()
            .filter(|seconds| REQUEST_TIMEOUT_SECONDS.contains(seconds))
    }

    pub(crate) fn save_typed_request_timeout(&mut self, cx: &mut Context<Self>) {
        if let Some(seconds) = self.typed_request_timeout(cx) {
            self.change_active_profile(|profile| profile.request_timeout_seconds = seconds, cx);
        }
        cx.notify();
    }

    pub(super) fn remove_provider_profile(&mut self, profile_id: Uuid, cx: &mut Context<Self>) {
        let Some(position) = self
            .settings
            .api_profiles
            .iter()
            .position(|profile| profile.id == profile_id)
        else {
            return;
        };
        let saved_api_key = load_profile_api_key(&self.paths, profile_id)
            .ok()
            .flatten()
            .map(|(secret, _)| secret);
        if let Err(error) = delete_profile_api_key(&self.paths, profile_id) {
            self.log_runtime_error(format!("failed to delete API key: {error:#}"), cx);
            self.notify_user(NotificationKind::Error, format!("{error:#}"), cx);
            return;
        }
        let was_active = self.settings.active_api_profile_id == Some(profile_id);
        let profile = self.settings.api_profiles.remove(position);
        let name = self.provider_profile_name(&profile);
        let removed_profile = RemovedProviderProfile {
            profile,
            position,
            was_active,
            saved_api_key,
            session_api_key: self.model_connection.session_api_keys.remove(&profile_id),
        };
        if was_active {
            self.settings.active_api_profile_id =
                self.settings.api_profiles.first().map(|profile| profile.id);
            self.show_active_profile(cx);
            self.load_models_when_possible(cx);
        }
        self.persist_settings(cx);
        let notification_id = self.notify_user_with_action(
            NotificationKind::Info,
            self.text_with("connection-removed", &[("name", &name)]),
            Some(NotificationAction::RestoreRemovedProviderProfile),
            cx,
        );
        self.model_connection
            .removed_profiles
            .insert(notification_id, removed_profile);
    }

    pub(crate) fn restore_removed_provider_profile(
        &mut self,
        notification_id: u64,
        cx: &mut Context<Self>,
    ) {
        let Some(removed) = self
            .model_connection
            .removed_profiles
            .remove(&notification_id)
        else {
            return;
        };
        let profile_id = removed.profile.id;
        if let Some(secret) = removed.saved_api_key {
            if let Err(error) = store_profile_api_key(&self.paths, profile_id, &secret) {
                self.log_runtime_error(format!("failed to restore API key: {error:#}"), cx);
                self.model_connection
                    .session_api_keys
                    .insert(profile_id, secret);
            }
        }
        if let Some(secret) = removed.session_api_key {
            self.model_connection
                .session_api_keys
                .insert(profile_id, secret);
        }
        let position = removed.position.min(self.settings.api_profiles.len());
        self.settings.api_profiles.insert(position, removed.profile);
        if removed.was_active {
            self.settings.active_api_profile_id = Some(profile_id);
            self.show_active_profile(cx);
            self.load_models_when_possible(cx);
        }
        self.persist_settings(cx);
        cx.notify();
    }
}
