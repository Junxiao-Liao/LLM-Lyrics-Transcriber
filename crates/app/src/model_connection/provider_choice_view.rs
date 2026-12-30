use super::provider_groups::{provider_kind_key, ProviderGroup};
use crate::application::LyricsTranscriberApp;
use crate::controls::{body_text, pressable, segmented_control, tooltip};
use crate::icons::{icon, Icon};
use crate::theme::Theme;
use gpui::{div, prelude::*, px, AnyElement, Context, Window};
use lyrics_core::api_provider::ApiProviderPreset;
use std::rc::Rc;

type AfterProviderChoice =
    Rc<dyn Fn(&mut LyricsTranscriberApp, &mut Window, &mut Context<LyricsTranscriberApp>)>;

impl LyricsTranscriberApp {
    pub(super) fn provider_card(
        &self,
        theme: Theme,
        group: ProviderGroup,
        cx: &mut Context<Self>,
        after_choice: AfterProviderChoice,
    ) -> gpui::Stateful<gpui::Div> {
        let selected = self.active_provider_group() == Some(group);
        let card = div()
            .id(self.text(group.name_key()))
            .relative()
            .flex_1()
            .min_w_0()
            .px_2()
            .py_4()
            .flex()
            .flex_col()
            .items_center()
            .gap_3()
            .rounded(px(12.0))
            .border_1()
            .border_color(if selected {
                theme.accent_text
            } else {
                theme.border_default
            })
            .when(selected, |element| element.bg(theme.accent_subtle))
            .when(!selected, |element| {
                element.hover(move |style| style.bg(theme.elevated))
            })
            .tooltip(tooltip(theme, self.text(group.description_key())))
            .child(icon(
                group.icon(),
                theme.control_size(28.0),
                if selected || group.is_recommended() {
                    theme.accent_text
                } else {
                    theme.text_secondary
                },
            ))
            .child(body_text(theme, self.text(group.name_key())).text_center())
            .when(group.is_recommended(), |element| {
                element.child(div().absolute().top_2().right_2().child(icon(
                    Icon::Star,
                    theme.control_size(16.0),
                    theme.accent_text,
                )))
            });
        pressable(
            card,
            theme,
            true,
            cx.listener(move |this, _, window, cx| {
                this.choose_provider_group(group, cx);
                after_choice(this, window, cx);
            }),
        )
    }

    pub(super) fn provider_kind_choice(
        &self,
        theme: Theme,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let selected = self.settings.active_api_profile()?.preset;
        let presets = ProviderGroup::of(selected).presets();
        (presets.len() > 1).then(|| {
            segmented_control(
                theme,
                "provider-kind",
                presets
                    .iter()
                    .map(|preset| {
                        let label_key = provider_kind_key(*preset);
                        (
                            *preset,
                            self.text(label_key).into(),
                            Some(self.text(&format!("{label_key}-tooltip")).into()),
                        )
                    })
                    .collect(),
                selected,
                true,
                cx.listener(|this, preset: &ApiProviderPreset, _, cx| {
                    this.choose_provider_kind(*preset, cx)
                }),
            )
        })
    }
}
