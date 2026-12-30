use crate::application::LyricsTranscriberApp;
use crate::controls::{
    body_text, button_with_icon, button_with_id, caption_text, icon_button, section_title,
    setting_row, settings_card, switch, ButtonTone, IconButton,
};
use crate::departure::Departure;
use crate::icons::{icon, turning_ring, Icon};
use crate::theme::Theme;
use gpui::{div, prelude::*, px, relative, AnyElement, Context};
use lyrics_runtime::updater::AvailableUpdate;

const RELEASE_NOTES_LENGTH: usize = 500;

impl LyricsTranscriberApp {
    pub(super) fn update_settings(&self, theme: Theme, cx: &mut Context<Self>) -> AnyElement {
        settings_card(theme)
            .child(setting_row(
                theme,
                Icon::Refresh,
                self.text("version"),
                self.update_check_button(theme, cx),
            ))
            .child(setting_row(
                theme,
                Icon::Clock,
                self.text("check-on-startup"),
                switch(
                    theme,
                    "check-on-startup",
                    self.settings.updates.check_updates_on_startup,
                    true,
                    cx.listener(|this, _, _, cx| {
                        this.settings.updates.check_updates_on_startup =
                            !this.settings.updates.check_updates_on_startup;
                        this.persist_settings(cx);
                        cx.notify();
                    }),
                )
                .into_any_element(),
            ))
            .child(setting_row(
                theme,
                Icon::Sparkles,
                self.text("include-prereleases"),
                switch(
                    theme,
                    "include-prereleases",
                    self.settings.updates.include_prereleases,
                    true,
                    cx.listener(|this, _, _, cx| {
                        this.settings.updates.include_prereleases =
                            !this.settings.updates.include_prereleases;
                        this.persist_settings(cx);
                        cx.notify();
                    }),
                )
                .into_any_element(),
            ))
            .into_any_element()
    }

    fn update_check_button(&self, theme: Theme, cx: &mut Context<Self>) -> AnyElement {
        div()
            .w_full()
            .flex()
            .items_center()
            .gap_3()
            .child(
                body_text(theme, env!("CARGO_PKG_VERSION"))
                    .flex_1()
                    .min_w_0(),
            )
            .when(self.update_check_running, |element| {
                element.child(turning_ring(theme.control_size(20.0), theme.accent_text))
            })
            .child(button_with_id(
                theme,
                "check-updates".into(),
                self.text("check-updates").into(),
                ButtonTone::Secondary,
                !self.update_check_running,
                cx.listener(|this, _, _, cx| this.start_update_check(cx, true)),
            ))
            .into_any_element()
    }

    pub(super) fn available_update_card(
        &self,
        theme: Theme,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let update = self.available_update.as_ref()?;
        let title = self.text_with(
            "update-available",
            &[("version", &update.version.to_string())],
        );
        let notes = update
            .notes
            .as_ref()
            .map(|notes| notes.chars().take(RELEASE_NOTES_LENGTH).collect::<String>());
        Some(
            settings_card(theme)
                .border_color(theme.accent_text)
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_3()
                        .child(icon(
                            Icon::Sparkles,
                            theme.control_size(20.0),
                            theme.accent_text,
                        ))
                        .child(section_title(theme, title).flex_1().min_w_0())
                        .child(icon_button(
                            theme,
                            IconButton::new("update-later", Icon::X, self.text("later")),
                            cx.listener(|this, _, _, cx| {
                                this.available_update = None;
                                cx.notify();
                            }),
                        )),
                )
                .children(notes.map(|notes| caption_text(theme, notes)))
                .when(update.asset.is_none(), |element| {
                    element.child(caption_text(theme, self.text("manual-update-required")))
                })
                .child(match self.update_download_progress {
                    Some((downloaded, total)) => self.update_progress(theme, downloaded, total, cx),
                    None => self.update_buttons(theme, update, cx),
                })
                .into_any_element(),
        )
    }

    fn update_buttons(
        &self,
        theme: Theme,
        update: &AvailableUpdate,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let release_url = update.release_url.clone();
        let installable = update.asset.is_some();
        let waiting_for_restart = self.update_waiting_for_restart().is_some();
        let install_label_key = if waiting_for_restart {
            "restart-to-update"
        } else {
            "download-install"
        };
        div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap_2()
            .when(installable, |element| {
                element.child(button_with_id(
                    theme,
                    "install-update".into(),
                    self.text(install_label_key).into(),
                    ButtonTone::Primary,
                    !self.update_download_running,
                    cx.listener(move |this, _, _, cx| {
                        if waiting_for_restart {
                            this.request_departure(Departure::InstallUpdate, cx)
                        } else {
                            this.download_available_update(cx)
                        }
                    }),
                ))
            })
            .child(button_with_icon(
                theme,
                "open-release-page",
                Icon::ExternalLink,
                self.text("open-release-page"),
                if installable {
                    ButtonTone::Ghost
                } else {
                    ButtonTone::Primary
                },
                true,
                cx.listener(move |this, _, _, cx| this.open_web_page(&release_url, cx)),
            ))
            .child(button_with_id(
                theme,
                "skip-version".into(),
                self.text("skip-version").into(),
                ButtonTone::Ghost,
                true,
                cx.listener(|this, _, _, cx| this.skip_available_version(cx)),
            ))
            .into_any_element()
    }

    fn update_progress(
        &self,
        theme: Theme,
        downloaded: u64,
        total: u64,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let fraction = if total > 0 {
            (downloaded as f32 / total as f32).clamp(0.0, 1.0)
        } else {
            0.0
        };
        div()
            .flex()
            .items_center()
            .gap_3()
            .child(turning_ring(theme.control_size(18.0), theme.accent_text))
            .child(
                div()
                    .flex_1()
                    .h(px(6.0))
                    .rounded_full()
                    .bg(theme.selected)
                    .child(
                        div()
                            .w(relative(fraction))
                            .h_full()
                            .rounded_full()
                            .bg(theme.accent_text),
                    ),
            )
            .child(caption_text(theme, format!("{:.0}%", fraction * 100.0)))
            .child(button_with_id(
                theme,
                "cancel-update".into(),
                self.text("cancel").into(),
                ButtonTone::Ghost,
                true,
                cx.listener(|this, _, _, cx| {
                    if let Some(cancellation) = &this.update_download_cancelled {
                        cancellation.store(true, std::sync::atomic::Ordering::Relaxed);
                    }
                    cx.notify();
                }),
            ))
            .into_any_element()
    }
}
