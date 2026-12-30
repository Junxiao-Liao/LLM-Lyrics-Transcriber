use super::provider_groups::ProviderGroup;
use super::{ConnectionTestState, ModelSetupStep};
use crate::application::LyricsTranscriberApp;
use crate::controls::{
    button_with_icon, button_with_id, icon_button, pressable, segmented_control, tooltip,
    ButtonTone, IconButton,
};
use crate::icons::{icon, turning_ring, Icon};
use crate::theme::Theme;
use gpui::{div, prelude::*, px, AnyElement, Context, SharedString};
use lyrics_storage::localization::UiLanguage;
use std::rc::Rc;

const SETUP_WIDTH: f32 = 600.0;
const SETUP_MODEL_LIST_HEIGHT: f32 = 296.0;

impl LyricsTranscriberApp {
    pub(crate) fn model_setup_view(
        &self,
        theme: Theme,
        step: ModelSetupStep,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let content = match step {
            ModelSetupStep::Provider => self.provider_step(theme, cx),
            ModelSetupStep::ApiKey => self.api_key_step(theme, cx),
            ModelSetupStep::Model => self.model_step(theme, cx),
            ModelSetupStep::Test => self.test_step(theme, cx),
        };
        div()
            .id("model-setup")
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .child(
                div()
                    .min_h_full()
                    .p_6()
                    .flex()
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .child(
                        div()
                            .w_full()
                            .max_w(theme.panel_size(SETUP_WIDTH))
                            .flex()
                            .flex_col()
                            .gap_6()
                            .child(self.setup_progress(theme, step, cx))
                            .child(
                                div()
                                    .text_center()
                                    .text_size(theme.heading_text_size())
                                    .line_height(theme.heading_text_size() * 1.35)
                                    .child(self.text(self.setup_title_key(step))),
                            )
                            .child(content)
                            .child(self.setup_navigation(theme, step, cx)),
                    ),
            )
            .into_any_element()
    }

    pub(crate) fn setup_language_choice(&self, theme: Theme, cx: &mut Context<Self>) -> AnyElement {
        div()
            .w(theme.panel_size(212.0))
            .child(segmented_control(
                theme,
                "setup-language",
                UiLanguage::ordered()
                    .iter()
                    .map(|language| (*language, language.label().into(), None))
                    .collect(),
                self.settings.ui.language,
                true,
                cx.listener(|this, language: &UiLanguage, _, cx| {
                    this.change_interface_language(*language, cx)
                }),
            ))
            .into_any_element()
    }

    fn setup_progress(
        &self,
        theme: Theme,
        current: ModelSetupStep,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let marks = ModelSetupStep::ALL
            .into_iter()
            .flat_map(|step| {
                let connector = step.previous().map(|_| {
                    div()
                        .w(theme.control_size(40.0))
                        .h(px(2.0))
                        .rounded_full()
                        .bg(if step <= current {
                            theme.accent_text
                        } else {
                            theme.border_default
                        })
                        .into_any_element()
                });
                connector
                    .into_iter()
                    .chain([self.setup_progress_mark(theme, step, current, cx)])
            })
            .collect::<Vec<_>>();
        div()
            .flex()
            .items_center()
            .justify_center()
            .gap_2()
            .children(marks)
            .into_any_element()
    }

    fn setup_progress_mark(
        &self,
        theme: Theme,
        step: ModelSetupStep,
        current: ModelSetupStep,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let done = step < current;
        let color = if step <= current {
            theme.accent_text
        } else {
            theme.text_secondary
        };
        let mark = div()
            .id(SharedString::from(format!("setup-step-{step:?}")))
            .size(theme.control_size(36.0))
            .flex()
            .items_center()
            .justify_center()
            .rounded_full()
            .border_1()
            .border_color(if step <= current {
                theme.accent_text
            } else {
                theme.border_default
            })
            .when(step == current, |element| element.bg(theme.accent_subtle))
            .tooltip(tooltip(theme, self.text(step.title_key())))
            .child(icon(
                if done { Icon::Check } else { step.icon() },
                theme.control_size(18.0),
                color,
            ));
        pressable(
            mark,
            theme,
            step != current && self.setup_step_is_reachable(step),
            cx.listener(move |this, _, window, cx| {
                if this.commit_typed_api_key(cx) {
                    this.show_setup_step(step, window, cx)
                }
            }),
        )
        .into_any_element()
    }

    fn provider_step(&self, theme: Theme, cx: &mut Context<Self>) -> AnyElement {
        let mut cards = ProviderGroup::ALL
            .into_iter()
            .map(|group| {
                self.provider_card(
                    theme,
                    group,
                    cx,
                    Rc::new(|this, window, cx| {
                        this.show_setup_step(ModelSetupStep::ApiKey, window, cx)
                    }),
                )
            })
            .collect::<Vec<_>>();
        let recommended = cards.remove(0);
        div()
            .flex()
            .flex_col()
            .gap_3()
            .child(div().flex().child(recommended.py_6()))
            .child(div().flex().gap_3().children(cards))
            .into_any_element()
    }

    fn api_key_step(&self, theme: Theme, cx: &mut Context<Self>) -> AnyElement {
        let custom_address = self
            .settings
            .active_api_profile()
            .is_some_and(|profile| profile.preset.has_custom_address());
        div()
            .flex()
            .flex_col()
            .gap_3()
            .children(self.provider_kind_choice(theme, cx))
            .when(custom_address, |element| {
                element.child(self.server_address_field(theme, cx))
            })
            .child(self.api_key_field(theme, cx))
            .children(
                self.api_key_page_button(theme, cx)
                    .map(|button| div().flex().justify_center().child(button)),
            )
            .into_any_element()
    }

    fn setup_title_key(&self, step: ModelSetupStep) -> &'static str {
        match (step, &self.model_connection.connection_test) {
            (ModelSetupStep::Test, ConnectionTestState::Passed(_)) => "model-is-ready",
            (ModelSetupStep::Test, ConnectionTestState::Failed(_)) => "connection-test-failed",
            _ => step.title_key(),
        }
    }

    fn model_step(&self, theme: Theme, cx: &mut Context<Self>) -> AnyElement {
        div()
            .flex()
            .flex_col()
            .gap_3()
            .child(self.model_search_and_list(theme, SETUP_MODEL_LIST_HEIGHT, cx))
            .children(
                self.price_page_button(theme, cx)
                    .map(|button| div().flex().justify_center().child(button)),
            )
            .into_any_element()
    }

    fn test_step(&self, theme: Theme, cx: &mut Context<Self>) -> AnyElement {
        let size = theme.control_size(72.0);
        let mark = match &self.model_connection.connection_test {
            ConnectionTestState::Failed(reason) => {
                return self.connection_test_problem_notice(theme, reason, cx)
            }
            ConnectionTestState::Passed(_) => icon(Icon::CheckCircle, size, theme.status_success),
            ConnectionTestState::NotTested | ConnectionTestState::Testing => {
                turning_ring(size, theme.accent_text)
            }
        };
        div()
            .h(theme.control_size(140.0))
            .flex()
            .items_center()
            .justify_center()
            .child(mark)
            .into_any_element()
    }

    fn setup_navigation(
        &self,
        theme: Theme,
        step: ModelSetupStep,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        div()
            .min_h(theme.control_size(38.0))
            .flex()
            .items_center()
            .gap_2()
            .children(step.previous().map(|previous| {
                icon_button(
                    theme,
                    IconButton::new("previous-setup-step", Icon::ArrowLeft, self.text("back")),
                    cx.listener(move |this, _, window, cx| {
                        this.show_setup_step(previous, window, cx)
                    }),
                )
            }))
            .child(div().flex_1())
            .child(button_with_id(
                theme,
                "skip-model-setup".into(),
                self.text("skip-setup").into(),
                ButtonTone::Ghost,
                true,
                cx.listener(|this, _, window, cx| {
                    this.close_model_setup(cx);
                    this.focus_main_screen(window, cx);
                }),
            ))
            .when(step == ModelSetupStep::ApiKey, |element| {
                element.child(
                    button_with_icon(
                        theme,
                        "continue-setup",
                        Icon::ArrowRight,
                        self.text("continue"),
                        ButtonTone::Primary,
                        self.api_key_step_is_complete(cx),
                        cx.listener(|this, _, window, cx| this.finish_api_key_step(window, cx)),
                    )
                    .h(theme.control_size(38.0)),
                )
            })
            .into_any_element()
    }
}
