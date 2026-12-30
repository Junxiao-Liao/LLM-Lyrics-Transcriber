use crate::application::{DraggedSlider, LyricsTranscriberApp};
use crate::controls::{
    body_text, icon_button, segmented_control, setting_row, settings_card, slider, tabular_digits,
    IconButton, SliderEvent, SliderTrack,
};
use crate::icons::Icon;
use crate::theme::Theme;
use gpui::{div, prelude::*, AnyElement, Context};
use lyrics_storage::app_settings::{
    normalize_font_scale_percent, ThemePreference, DEFAULT_FONT_SCALE_PERCENT,
    MAX_FONT_SCALE_PERCENT, MIN_FONT_SCALE_PERCENT,
};
use lyrics_storage::localization::UiLanguage;

const SONGS_AT_ONCE_CHOICES: std::ops::RangeInclusive<usize> = 1..=4;

impl LyricsTranscriberApp {
    pub(super) fn general_settings(&self, theme: Theme, cx: &mut Context<Self>) -> AnyElement {
        settings_card(theme)
            .child(setting_row(
                theme,
                Icon::Globe,
                self.text("language"),
                self.interface_language_choice(theme, cx),
            ))
            .child(setting_row(
                theme,
                Icon::Contrast,
                self.text("theme"),
                self.interface_theme_choice(theme, cx),
            ))
            .child(setting_row(
                theme,
                Icon::TextSize,
                self.text("text-size"),
                self.text_size_control(theme, cx),
            ))
            .child(setting_row(
                theme,
                Icon::Layers,
                self.text("songs-at-once"),
                self.songs_at_once_choice(theme, cx),
            ))
            .into_any_element()
    }

    fn interface_language_choice(&self, theme: Theme, cx: &mut Context<Self>) -> AnyElement {
        segmented_control(
            theme,
            "interface-language",
            UiLanguage::ordered()
                .iter()
                .map(|language| (*language, language.label().into(), None))
                .collect(),
            self.settings.ui.language,
            true,
            cx.listener(|this, language: &UiLanguage, _, cx| {
                this.change_interface_language(*language, cx)
            }),
        )
    }

    pub(crate) fn change_interface_language(
        &mut self,
        language: UiLanguage,
        cx: &mut Context<Self>,
    ) {
        self.settings.ui.language = language;
        self.apply_input_placeholders(cx);
        self.persist_settings(cx);
        cx.notify();
    }

    fn interface_theme_choice(&self, theme: Theme, cx: &mut Context<Self>) -> AnyElement {
        segmented_control(
            theme,
            "interface-theme",
            [
                (ThemePreference::System, "theme-system"),
                (ThemePreference::Light, "theme-light"),
                (ThemePreference::Dark, "theme-dark"),
            ]
            .into_iter()
            .map(|(preference, key)| (preference, self.text(key).into(), None))
            .collect(),
            self.settings.ui.theme,
            true,
            cx.listener(|this, preference: &ThemePreference, _, cx| {
                this.settings.ui.theme = *preference;
                this.apply_input_theme(cx);
                this.persist_settings(cx);
                cx.notify();
            }),
        )
    }

    fn text_size_control(&self, theme: Theme, cx: &mut Context<Self>) -> AnyElement {
        let percent = self.settings.ui.font_scale_percent;
        let shown_percent = self.font_scale_preview_percent.unwrap_or(percent);
        div()
            .w_full()
            .flex()
            .items_center()
            .gap_3()
            .child(div().flex_1().min_w_0().child(slider(
                theme,
                SliderTrack {
                    fraction: font_scale_fraction(shown_percent),
                    tick_fractions: vec![font_scale_fraction(DEFAULT_FONT_SCALE_PERCENT)],
                    dragging: self.dragged_slider == Some(DraggedSlider::FontScale),
                    enabled: true,
                },
                cx.listener(|this, event: &SliderEvent, _, cx| match *event {
                    SliderEvent::Started(fraction) | SliderEvent::Moved(fraction) => {
                        this.dragged_slider = Some(DraggedSlider::FontScale);
                        this.font_scale_preview_percent = Some(font_scale_percent_at(fraction));
                        cx.notify();
                    }
                    SliderEvent::Finished => {
                        this.dragged_slider = None;
                        if let Some(percent) = this.font_scale_preview_percent.take() {
                            this.change_font_scale_percent(percent, cx);
                        }
                        cx.notify();
                    }
                }),
            )))
            .child(
                body_text(theme, format!("{shown_percent}%"))
                    .flex_none()
                    .font_features(tabular_digits()),
            )
            .child(icon_button(
                theme,
                IconButton::new("reset-text-size", Icon::Undo, self.text("reset"))
                    .enabled(percent != DEFAULT_FONT_SCALE_PERCENT),
                cx.listener(|this, _, _, cx| {
                    this.change_font_scale_percent(DEFAULT_FONT_SCALE_PERCENT, cx)
                }),
            ))
            .into_any_element()
    }

    fn change_font_scale_percent(&mut self, percent: u16, cx: &mut Context<Self>) {
        self.settings.ui.font_scale_percent = normalize_font_scale_percent(percent);
        self.apply_input_theme(cx);
        self.persist_settings(cx);
        cx.notify();
    }

    fn songs_at_once_choice(&self, theme: Theme, cx: &mut Context<Self>) -> AnyElement {
        segmented_control(
            theme,
            "songs-at-once",
            SONGS_AT_ONCE_CHOICES
                .map(|count| (count, count.to_string().into(), None))
                .collect(),
            self.settings.max_concurrent_jobs,
            true,
            cx.listener(|this, count: &usize, _, cx| {
                this.settings.max_concurrent_jobs = *count;
                this.persist_settings(cx);
                cx.notify();
            }),
        )
    }
}

fn font_scale_fraction(percent: u16) -> f32 {
    (percent - MIN_FONT_SCALE_PERCENT) as f32
        / (MAX_FONT_SCALE_PERCENT - MIN_FONT_SCALE_PERCENT) as f32
}

fn font_scale_percent_at(fraction: f32) -> u16 {
    let range = (MAX_FONT_SCALE_PERCENT - MIN_FONT_SCALE_PERCENT) as f32;
    normalize_font_scale_percent(
        (MIN_FONT_SCALE_PERCENT as f32 + fraction.clamp(0.0, 1.0) * range).round() as u16,
    )
}
