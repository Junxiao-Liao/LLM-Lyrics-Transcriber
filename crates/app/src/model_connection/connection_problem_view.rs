use super::ModelSetupStep;
use crate::application::LyricsTranscriberApp;
use crate::controls::{button_with_icon, notice_bar, ButtonTone, Notice};
use crate::generation::{readable_failure_reason, FailureRemedy};
use crate::icons::Icon;
use crate::theme::Theme;
use gpui::{prelude::*, AnyElement, Context};

impl LyricsTranscriberApp {
    pub(super) fn model_list_problem_notice(
        &self,
        theme: Theme,
        reason: &str,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let key_rejected = FailureRemedy::for_message(reason) == FailureRemedy::CheckApiKey;
        let try_again = (!key_rejected).then(|| {
            button_with_icon(
                theme,
                "load-models-again",
                Icon::Refresh,
                self.text("try-again"),
                ButtonTone::Secondary,
                true,
                cx.listener(|this, _, _, cx| this.load_models(cx)),
            )
            .into_any_element()
        });
        let buttons = try_again.into_iter().collect();
        self.connection_problem_notice(theme, "models-not-loaded", reason, buttons, cx)
    }

    pub(super) fn connection_test_problem_notice(
        &self,
        theme: Theme,
        reason: &str,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let in_setup = self.model_connection.setup_step == Some(ModelSetupStep::Test);
        let choose_other_model = (in_setup
            && FailureRemedy::for_message(reason) == FailureRemedy::TryAgain)
            .then(|| {
                button_with_icon(
                    theme,
                    "choose-other-model",
                    Icon::Waveform,
                    self.text("change-model"),
                    ButtonTone::Secondary,
                    true,
                    cx.listener(|this, _, window, cx| {
                        this.show_setup_step(ModelSetupStep::Model, window, cx)
                    }),
                )
                .into_any_element()
            });
        let try_again = button_with_icon(
            theme,
            "test-connection-again",
            Icon::Refresh,
            self.text("try-again"),
            ButtonTone::Secondary,
            true,
            cx.listener(|this, _, _, cx| this.start_connection_test(cx)),
        )
        .into_any_element();
        let buttons = choose_other_model.into_iter().chain([try_again]).collect();
        self.connection_problem_notice(theme, "connection-test-failed", reason, buttons, cx)
    }

    fn connection_problem_notice(
        &self,
        theme: Theme,
        general_message_key: &str,
        reason: &str,
        buttons: Vec<AnyElement>,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let remedy = FailureRemedy::for_message(reason);
        let message_key = match remedy {
            FailureRemedy::CheckApiKey => "api-key-rejected",
            FailureRemedy::CheckConnection => "provider-unreachable",
            FailureRemedy::TryAgain => general_message_key,
        };
        let check_api_key = (remedy == FailureRemedy::CheckApiKey).then(|| {
            button_with_icon(
                theme,
                "check-connection-api-key",
                Icon::Key,
                self.text("check-api-key"),
                ButtonTone::Secondary,
                true,
                cx.listener(|this, _, window, cx| {
                    this.open_menu = None;
                    this.edit_api_key(window, cx);
                }),
            )
            .into_any_element()
        });
        notice_bar(
            theme,
            Notice {
                icon: Icon::ExclamationCircle,
                color: theme.status_error,
                message: self.text(message_key).to_string(),
                detail: Some(readable_failure_reason(reason)),
                buttons: check_api_key.into_iter().chain(buttons).collect(),
            },
        )
        .into_any_element()
    }
}
