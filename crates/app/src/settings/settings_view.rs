use crate::application::{DraggedSlider, LyricsTranscriberApp};
use crate::controls::{
    body_text, button_with_handler, button_with_id, caption_text, section_title, segmented_control,
    slider, ButtonTone, SliderEvent, SliderTrack,
};
use crate::notifications::NotificationKind;
use crate::theme::Theme;
use gpui::{div, prelude::*, px, AnyElement, Context};
use lyrics_storage::app_settings::{
    normalize_font_scale_percent, ThemePreference, DEFAULT_FONT_SCALE_PERCENT,
    MAX_FONT_SCALE_PERCENT, MIN_FONT_SCALE_PERCENT,
};
use lyrics_storage::localization::UiLanguage;

impl LyricsTranscriberApp {
    pub(crate) fn settings_view(&mut self, theme: Theme, cx: &mut Context<Self>) -> AnyElement {
        div()
            .id("settings-scroll")
            .size_full()
            .overflow_y_scroll()
            .flex()
            .flex_col()
            .gap_5()
            .p_6()
            .child(self.appearance_settings(theme, cx))
            .child(self.batch_settings(theme, cx))
            .child(self.storage_settings(theme, cx))
            .child(self.update_settings(theme, cx))
            .child(self.maintenance_settings(theme, cx))
            .into_any_element()
    }

    fn appearance_settings(&mut self, theme: Theme, cx: &mut Context<Self>) -> AnyElement {
        let languages = UiLanguage::ordered()
            .iter()
            .map(|language| (*language, language.label().into(), None))
            .collect();
        let themes = [
            (ThemePreference::System, "theme-system"),
            (ThemePreference::Light, "theme-light"),
            (ThemePreference::Dark, "theme-dark"),
        ]
        .into_iter()
        .map(|(preference, key)| (preference, self.text(key).into(), None))
        .collect();
        settings_panel(theme, self.text("appearance"))
            .child(setting_row(
                theme,
                self.text("language"),
                segmented_control(
                    theme,
                    "interface-language",
                    languages,
                    self.settings.ui.language,
                    true,
                    cx.listener(|this, language: &UiLanguage, _, cx| {
                        this.settings.ui.language = *language;
                        this.apply_input_placeholders(cx);
                        this.persist_settings(cx);
                        cx.notify();
                    }),
                ),
            ))
            .child(setting_row(
                theme,
                self.text("theme"),
                segmented_control(
                    theme,
                    "interface-theme",
                    themes,
                    self.settings.ui.theme,
                    true,
                    cx.listener(|this, preference: &ThemePreference, _, cx| {
                        this.settings.ui.theme = *preference;
                        this.apply_input_theme(cx);
                        this.persist_settings(cx);
                        cx.notify();
                    }),
                ),
            ))
            .child(setting_row(
                theme,
                self.text("font-scale"),
                self.font_scale_control(theme, cx),
            ))
            .into_any_element()
    }

    fn font_scale_control(&self, theme: Theme, cx: &mut Context<Self>) -> AnyElement {
        let percent = self.settings.ui.font_scale_percent;
        let displayed_percent = self.font_scale_preview_percent.unwrap_or(percent);
        div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap_3()
            .child(div().w(theme.panel_size(240.0)).child(slider(
                theme,
                SliderTrack {
                    fraction: font_scale_fraction(displayed_percent),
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
                            this.set_font_scale_percent(percent, cx);
                        }
                        cx.notify();
                    }
                }),
            )))
            .child(
                body_text(theme, format!("{displayed_percent}%")).min_w(theme.control_size(44.0)),
            )
            .when(percent != DEFAULT_FONT_SCALE_PERCENT, |element| {
                element.child(button_with_handler(
                    theme,
                    self.text("reset"),
                    ButtonTone::Ghost,
                    true,
                    cx.listener(|this, _, _, cx| {
                        this.set_font_scale_percent(DEFAULT_FONT_SCALE_PERCENT, cx)
                    }),
                ))
            })
            .into_any_element()
    }

    fn set_font_scale_percent(&mut self, percent: u16, cx: &mut Context<Self>) {
        self.settings.ui.font_scale_percent = normalize_font_scale_percent(percent);
        self.apply_input_theme(cx);
        self.persist_settings(cx);
        cx.notify();
    }

    fn batch_settings(&mut self, theme: Theme, cx: &mut Context<Self>) -> AnyElement {
        settings_panel(theme, self.text("batch"))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap_2()
                    .child(body_text(theme, self.text("max-concurrent-jobs")))
                    .child(div().flex_1())
                    .child(button_with_handler(
                        theme,
                        "-",
                        ButtonTone::Secondary,
                        self.settings.max_concurrent_jobs > 1,
                        cx.listener(|this, _, _, cx| {
                            this.settings.max_concurrent_jobs =
                                this.settings.max_concurrent_jobs.saturating_sub(1).max(1);
                            this.persist_settings(cx);
                            cx.notify();
                        }),
                    ))
                    .child(body_text(
                        theme,
                        self.settings.max_concurrent_jobs.to_string(),
                    ))
                    .child(button_with_handler(
                        theme,
                        "+",
                        ButtonTone::Secondary,
                        self.settings.max_concurrent_jobs < 4,
                        cx.listener(|this, _, _, cx| {
                            this.settings.max_concurrent_jobs =
                                (this.settings.max_concurrent_jobs + 1).min(4);
                            this.persist_settings(cx);
                            cx.notify();
                        }),
                    )),
            )
            .into_any_element()
    }

    fn storage_settings(&mut self, theme: Theme, cx: &mut Context<Self>) -> AnyElement {
        let rows = [
            (
                "storage-open-config",
                self.text("config-directory"),
                self.paths.config_dir.clone(),
            ),
            (
                "storage-open-cache",
                self.text("cache-directory"),
                self.paths.cache_dir.clone(),
            ),
            (
                "storage-open-logs",
                self.text("logs-directory"),
                self.paths.logs_dir.clone(),
            ),
        ]
        .into_iter()
        .map(|(row_id, label, path)| {
            let open_path = path.clone();
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap_2()
                .child(
                    div()
                        .w(px(150.0 * theme.font_scale.clamp(0.9, 1.4)))
                        .flex_shrink(0.0)
                        .child(caption_text(theme, label)),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .overflow_hidden()
                        .truncate()
                        .child(caption_text(theme, path.display().to_string())),
                )
                .child(button_with_id(
                    theme,
                    row_id.into(),
                    self.text("open-path").into(),
                    ButtonTone::Ghost,
                    true,
                    cx.listener(move |this, _, _, cx| {
                        this.open_storage_path(open_path.clone(), cx)
                    }),
                ))
                .child(button_with_id(
                    theme,
                    format!("{row_id}-copy").into(),
                    self.text("copy-path").into(),
                    ButtonTone::Ghost,
                    true,
                    cx.listener(move |this, _, _, cx| {
                        cx.write_to_clipboard(gpui::ClipboardItem::new_string(
                            path.display().to_string(),
                        ));
                        this.notify_user(NotificationKind::Success, this.text("path-copied"), cx);
                    }),
                ))
                .into_any_element()
        })
        .collect::<Vec<_>>();
        settings_panel(theme, self.text("storage"))
            .child(caption_text(
                theme,
                format!(
                    "{}: {}",
                    self.text("storage-mode"),
                    match self.paths.storage_mode {
                        lyrics_storage::app_paths::StorageMode::Installed => {
                            self.text("storage-standard")
                        }
                        lyrics_storage::app_paths::StorageMode::Portable => {
                            self.text("storage-portable")
                        }
                    }
                ),
            ))
            .children(rows)
            .into_any_element()
    }

    fn maintenance_settings(&mut self, theme: Theme, cx: &mut Context<Self>) -> AnyElement {
        settings_panel(theme, self.text("maintenance"))
            .child(caption_text(theme, self.text("remove-local-data-warning")))
            .child(button_with_handler(
                theme,
                self.text("clear-cache"),
                ButtonTone::Danger,
                true,
                cx.listener(|this, _, _, _| this.clear_cache()),
            ))
            .into_any_element()
    }
}

pub(super) fn settings_panel(theme: Theme, title: impl Into<gpui::SharedString>) -> gpui::Div {
    div()
        .flex()
        .flex_col()
        .gap(theme.control_size(12.0))
        .p(theme.control_size(16.0))
        .rounded(theme.control_size(10.0))
        .border_1()
        .border_color(theme.border_subtle)
        .bg(theme.panel)
        .child(section_title(theme, title))
}

pub(super) fn setting_row(
    theme: Theme,
    label: impl Into<gpui::SharedString>,
    control: AnyElement,
) -> gpui::Div {
    div()
        .flex()
        .items_center()
        .flex_wrap()
        .gap(theme.control_size(12.0))
        .child(
            div()
                .w(px(180.0 * theme.font_scale.clamp(0.9, 1.4)))
                .flex_shrink(0.0)
                .child(caption_text(theme, label)),
        )
        .child(div().flex_1().min_w_0().child(control))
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
