use crate::application::LyricsTranscriberApp;
use crate::controls::{body_text, icon_button, step_bars, IconButton, StepBars};
use crate::icons::Icon;
use crate::theme::Theme;
use gpui::{div, prelude::*, AnyElement, Context};

impl LyricsTranscriberApp {
    pub(super) fn thinking_effort_control(
        &self,
        theme: Theme,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let profile = self.settings.active_api_profile()?;
        let support = profile.selected_model_thinking_support()?;
        let chosen_effort = profile.effective_thinking_effort();
        let shown_effort = chosen_effort.or(support.default_effort);
        let label = [
            chosen_effort
                .is_none()
                .then(|| self.text("thinking-effort-model-default")),
            shown_effort.map(|effort| self.text(effort.localization_key())),
        ]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join(" · ");
        let efforts = support.supported_efforts;
        let bars = StepBars {
            labels: efforts
                .iter()
                .map(|effort| self.text(effort.localization_key()).into())
                .collect(),
            filled_up_to: shown_effort
                .and_then(|shown| efforts.iter().position(|effort| *effort == shown)),
            chosen: chosen_effort.is_some(),
        };
        Some(
            div()
                .w_full()
                .flex()
                .items_center()
                .gap_3()
                .child(step_bars(
                    theme,
                    "thinking-effort",
                    bars,
                    cx.listener(move |this, index: &usize, _, cx| {
                        this.choose_thinking_effort(efforts.get(*index).copied(), cx)
                    }),
                ))
                .child(
                    body_text(theme, label)
                        .flex_1()
                        .min_w_0()
                        .when(chosen_effort.is_none(), |element| {
                            element.text_color(theme.text_secondary)
                        }),
                )
                .when(chosen_effort.is_some(), |element| {
                    element.child(icon_button(
                        theme,
                        IconButton::new(
                            "use-default-thinking-effort",
                            Icon::Undo,
                            self.text("thinking-effort-model-default"),
                        ),
                        cx.listener(|this, _, _, cx| this.choose_thinking_effort(None, cx)),
                    ))
                })
                .into_any_element(),
        )
    }
}
