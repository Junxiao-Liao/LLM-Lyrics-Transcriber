use super::ConnectionTestState;
use crate::application::{AppScreen, LyricsTranscriberApp};
use crate::icons::Icon;
use gpui::{Context, Window};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum ModelSetupStep {
    Provider,
    ApiKey,
    Model,
    Test,
}

impl ModelSetupStep {
    pub(super) const ALL: [Self; 4] = [Self::Provider, Self::ApiKey, Self::Model, Self::Test];

    pub(super) fn icon(self) -> Icon {
        match self {
            Self::Provider => Icon::Cloud,
            Self::ApiKey => Icon::Key,
            Self::Model => Icon::Waveform,
            Self::Test => Icon::Bolt,
        }
    }

    pub(super) fn title_key(self) -> &'static str {
        match self {
            Self::Provider => "choose-provider",
            Self::ApiKey => "enter-api-key",
            Self::Model => "choose-model",
            Self::Test => "testing-connection",
        }
    }

    pub(super) fn previous(self) -> Option<Self> {
        Self::ALL.into_iter().rev().find(|step| *step < self)
    }
}

impl LyricsTranscriberApp {
    pub(crate) fn open_model_setup(&mut self, cx: &mut Context<Self>) {
        self.show_screen(AppScreen::Main, cx);
        self.open_side_panel = None;
        self.model_connection.setup_step = Some(self.first_incomplete_setup_step());
        self.load_models_when_possible(cx);
        cx.notify();
    }

    fn first_incomplete_setup_step(&self) -> ModelSetupStep {
        match self.settings.active_api_profile() {
            None => ModelSetupStep::Provider,
            Some(profile) if !profile.has_endpoint() || !self.api_key_is_available(profile) => {
                ModelSetupStep::ApiKey
            }
            Some(_) => ModelSetupStep::Model,
        }
    }

    pub(super) fn show_setup_step(
        &mut self,
        step: ModelSetupStep,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.model_connection.setup_step = Some(step);
        match step {
            ModelSetupStep::Provider => self.focus_main_screen(window, cx),
            ModelSetupStep::ApiKey => self.focus_first_connection_field(window, cx),
            ModelSetupStep::Model => {
                self.load_models_when_possible(cx);
                self.focus_model_search(window, cx);
            }
            ModelSetupStep::Test => {
                self.focus_main_screen(window, cx);
                self.start_connection_test(cx);
            }
        }
        cx.notify();
    }

    fn focus_first_connection_field(&self, window: &mut Window, cx: &mut Context<Self>) {
        let needs_address = self
            .settings
            .active_api_profile()
            .is_some_and(|profile| profile.preset.has_custom_address() && !profile.has_endpoint());
        let input = if needs_address {
            &self.text_inputs.server_address
        } else {
            &self.text_inputs.api_key
        };
        input.update(cx, |input, cx| input.focus_and_select_all(window, cx));
    }

    pub(crate) fn focus_model_search(&self, window: &mut Window, cx: &mut Context<Self>) {
        self.text_inputs.model_search.update(cx, |input, cx| {
            input.set_content("");
            input.focus_and_select_all(window, cx);
        });
    }

    pub(super) fn api_key_step_is_complete(&self, cx: &gpui::App) -> bool {
        self.server_address_problem(cx).is_none()
            && self.settings.active_api_profile().is_some_and(|profile| {
                profile.has_endpoint()
                    && (self.typed_api_key(cx).is_some() || self.api_key_is_available(profile))
            })
    }

    pub(super) fn setup_step_is_reachable(&self, step: ModelSetupStep) -> bool {
        let Some(profile) = self.settings.active_api_profile() else {
            return step == ModelSetupStep::Provider;
        };
        match step {
            ModelSetupStep::Provider | ModelSetupStep::ApiKey => true,
            ModelSetupStep::Model => profile.has_endpoint() && self.api_key_is_available(profile),
            ModelSetupStep::Test => self.model_connection_is_ready(),
        }
    }

    pub(super) fn finish_api_key_step(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.api_key_step_is_complete(cx) && self.commit_typed_api_key(cx) {
            self.show_setup_step(ModelSetupStep::Model, window, cx);
        }
    }

    pub(crate) fn submit_connection_field(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.model_connection.setup_step == Some(ModelSetupStep::ApiKey)
            && self.active_screen == AppScreen::Main
        {
            if self.api_key_step_is_complete(cx) {
                self.finish_api_key_step(window, cx);
            } else {
                self.focus_first_connection_field(window, cx);
            }
        } else if self.commit_typed_api_key(cx) {
            self.load_models_when_possible(cx);
            self.focus_main_screen(window, cx);
        }
    }

    pub(super) fn choose_model_and_continue(
        &mut self,
        model_id: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.choose_model(model_id, cx);
        self.open_menu = None;
        if self.model_connection.setup_step.is_some() && self.active_screen == AppScreen::Main {
            self.show_setup_step(ModelSetupStep::Test, window, cx);
        } else {
            self.focus_main_screen(window, cx);
        }
    }

    pub(crate) fn submit_model_search(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(model_id) = self.first_searched_model_id(cx) {
            self.choose_model_and_continue(&model_id, window, cx);
        }
    }

    pub(super) fn close_model_setup(&mut self, cx: &mut Context<Self>) {
        self.commit_typed_api_key(cx);
        self.model_connection.setup_step = None;
        if self.model_connection.connection_test == ConnectionTestState::Testing {
            self.forget_connection_test();
        }
        cx.notify();
    }

    pub(crate) fn edit_request_timeout(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.show_screen(AppScreen::Settings, cx);
        self.model_connection.advanced_details_open = true;
        self.text_inputs
            .request_timeout
            .update(cx, |input, cx| input.focus_and_select_all(window, cx));
    }

    pub(crate) fn edit_api_key(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.model_connection.setup_step.is_some() && self.active_screen == AppScreen::Main {
            self.show_setup_step(ModelSetupStep::ApiKey, window, cx);
        } else {
            self.show_screen(AppScreen::Settings, cx);
            self.text_inputs
                .api_key
                .update(cx, |input, cx| input.focus_and_select_all(window, cx));
        }
    }
}
