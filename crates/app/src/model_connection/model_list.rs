use crate::application::{BackgroundEvent, LyricsTranscriberApp};
use gpui::Context;
use lyrics_core::api_provider::{ApiProviderPreset, AudioModelDescriptor};
use lyrics_runtime::model_catalog::discover_audio_models;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) enum ModelListState {
    #[default]
    NotLoaded,
    Loading,
    Loaded,
    Failed(String),
}

impl LyricsTranscriberApp {
    pub(crate) fn load_models_when_possible(&mut self, cx: &mut Context<Self>) {
        let possible = self.settings.active_api_profile().is_some_and(|profile| {
            profile.has_endpoint()
                && (profile.preset == ApiProviderPreset::OpenRouter
                    || self.api_key_is_available(profile))
        });
        let needed = matches!(
            self.model_connection.model_list,
            ModelListState::NotLoaded | ModelListState::Failed(_)
        );
        if possible && needed {
            self.load_models(cx);
        }
    }

    pub(super) fn load_models(&mut self, cx: &mut Context<Self>) {
        let Some(profile) = self.active_profile() else {
            return;
        };
        self.model_connection.model_list = ModelListState::Loading;
        self.model_connection.model_list_request_number += 1;
        let request_number = self.model_connection.model_list_request_number;
        let api_key = self.resolved_api_key(&profile);
        let sender = self.background_event_sender.clone();
        std::thread::spawn(move || {
            let result = discover_audio_models(&profile, api_key.as_ref())
                .map_err(|error| format!("{error:#}"));
            let _ = sender.send_blocking(BackgroundEvent::ModelDiscoveryFinished {
                request_number,
                result,
            });
        });
        cx.notify();
    }

    pub(crate) fn finish_model_discovery(
        &mut self,
        request_number: u64,
        result: Result<Vec<AudioModelDescriptor>, String>,
        cx: &mut Context<Self>,
    ) {
        if request_number != self.model_connection.model_list_request_number {
            return;
        }
        match result {
            Ok(models) => {
                if let Some(profile) = self.settings.active_api_profile_mut() {
                    let previous_support = profile.discovered_thinking_support.clone();
                    profile.remember_selected_model_thinking_support(&models);
                    if profile.discovered_thinking_support != previous_support {
                        self.persist_settings(cx);
                    }
                }
                self.model_connection.models = models;
                self.model_connection.model_list = ModelListState::Loaded;
            }
            Err(error) => {
                self.log_runtime_error(format!("model list failed: {error}"), cx);
                self.model_connection.models.clear();
                self.model_connection.model_list = ModelListState::Failed(error);
            }
        }
    }

    pub(super) fn searched_models(&self, cx: &gpui::App) -> Vec<&AudioModelDescriptor> {
        let search = self
            .text_inputs
            .model_search
            .read(cx)
            .content()
            .trim()
            .to_lowercase();
        self.model_connection
            .models
            .iter()
            .filter(|model| {
                model.model_id.to_lowercase().contains(&search)
                    || model.display_name.to_lowercase().contains(&search)
            })
            .collect()
    }

    pub(super) fn typed_unlisted_model_id(&self, cx: &gpui::App) -> Option<String> {
        let typed = self.text_inputs.model_search.read(cx).content();
        let typed = typed.trim();
        let listed = self
            .model_connection
            .models
            .iter()
            .any(|model| model.model_id == typed);
        (!typed.is_empty() && !listed && !typed.contains(char::is_whitespace))
            .then(|| typed.to_string())
    }

    pub(super) fn first_searched_model_id(&self, cx: &gpui::App) -> Option<String> {
        self.searched_models(cx)
            .first()
            .map(|model| model.model_id.clone())
            .or_else(|| self.typed_unlisted_model_id(cx))
    }
}
