use crate::application::{BackgroundEvent, LyricsTranscriberApp};
use crate::controls::{body_text, button_with_handler, caption_text, switch, ButtonTone};
use crate::notifications::NotificationKind;
use crate::settings::settings_view::{setting_row, settings_panel};
use crate::theme::Theme;
use gpui::{div, prelude::*, px, AnyElement, Context};
use lyrics_runtime::updater::{
    check_for_updates, install_verified_update, AvailableUpdate, UpdateInstallOutcome,
    VerifiedUpdateDownload,
};
use lyrics_storage::app_paths::{open_url, StorageMode};

impl LyricsTranscriberApp {
    pub(super) fn update_settings(&mut self, theme: Theme, cx: &mut Context<Self>) -> AnyElement {
        settings_panel(theme, self.text("updates"))
            .child(caption_text(
                theme,
                format!(
                    "{}: {}",
                    self.text("current-version"),
                    env!("CARGO_PKG_VERSION")
                ),
            ))
            .child(setting_row(
                theme,
                self.text("check-on-startup"),
                switch(
                    theme,
                    "update-check-on-startup",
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
                self.text("include-prereleases"),
                switch(
                    theme,
                    "update-include-prereleases",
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
            .when_some(self.available_update.clone(), |element, update| {
                element.child(
                    div()
                        .p_3()
                        .rounded(px(8.0))
                        .bg(crate::theme::with_alpha(theme.accent_text, 0.1))
                        .flex()
                        .flex_col()
                        .gap_2()
                        .child(body_text(
                            theme,
                            format!(
                                "{} {}{}",
                                self.text("update-available"),
                                update.version,
                                if update.prerelease {
                                    format!(" · {}", self.text("prerelease"))
                                } else {
                                    String::new()
                                }
                            ),
                        ))
                        .when_some(update.notes.clone(), |element, notes| {
                            element
                                .child(caption_text(theme, self.text("release-notes")))
                                .child(caption_text(
                                    theme,
                                    notes.chars().take(500).collect::<String>(),
                                ))
                        })
                        .when(update.asset.is_none(), |element| {
                            element.child(caption_text(theme, self.text("manual-update-required")))
                        })
                        .child(
                            div()
                                .flex()
                                .flex_wrap()
                                .gap_2()
                                .child(button_with_handler(
                                    theme,
                                    if self.update_download_running {
                                        self.text("download-progress")
                                    } else {
                                        self.text("download-install")
                                    },
                                    ButtonTone::Primary,
                                    update.asset.is_some() && !self.update_download_running,
                                    cx.listener(|this, _, _, cx| {
                                        this.download_available_update(cx)
                                    }),
                                ))
                                .child(button_with_handler(
                                    theme,
                                    self.text("skip-version"),
                                    ButtonTone::Ghost,
                                    true,
                                    cx.listener(|this, _, _, cx| this.skip_available_version(cx)),
                                ))
                                .child(button_with_handler(
                                    theme,
                                    self.text("later"),
                                    ButtonTone::Ghost,
                                    true,
                                    cx.listener(|this, _, _, cx| {
                                        this.available_update = None;
                                        cx.notify();
                                    }),
                                ))
                                .child(button_with_handler(
                                    theme,
                                    self.text("open-release-page"),
                                    ButtonTone::Ghost,
                                    true,
                                    cx.listener(move |this, _, _, cx| {
                                        if let Err(error) = open_url(&update.release_url) {
                                            this.notify_user(
                                                NotificationKind::Error,
                                                error.to_string(),
                                                cx,
                                            );
                                        }
                                    }),
                                )),
                        ),
                )
            })
            .when_some(
                self.update_download_progress,
                |element, (downloaded, total)| {
                    element.child(
                        div()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .gap_2()
                            .child(caption_text(
                                theme,
                                format!(
                                    "{} {:.1}%",
                                    if total > 0 && downloaded >= total {
                                        self.text("verifying-update")
                                    } else {
                                        self.text("download-progress")
                                    },
                                    if total > 0 {
                                        downloaded as f32 * 100.0 / total as f32
                                    } else {
                                        0.0
                                    }
                                ),
                            ))
                            .child(button_with_handler(
                                theme,
                                self.text("cancel"),
                                ButtonTone::Ghost,
                                true,
                                cx.listener(|this, _, _, cx| {
                                    if let Some(cancellation) = &this.update_download_cancelled {
                                        cancellation
                                            .store(true, std::sync::atomic::Ordering::Relaxed);
                                    }
                                    cx.notify();
                                }),
                            )),
                    )
                },
            )
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap_2()
                    .child(button_with_handler(
                        theme,
                        if self.update_check_running {
                            self.text("checking-updates")
                        } else {
                            self.text("check-updates")
                        },
                        ButtonTone::Secondary,
                        !self.update_check_running,
                        cx.listener(|this, _, _, cx| this.start_update_check(cx, true)),
                    ))
                    .child(button_with_handler(
                        theme,
                        self.text("open-download-folder"),
                        ButtonTone::Ghost,
                        true,
                        cx.listener(|this, _, _, cx| this.open_update_download_folder(cx)),
                    )),
            )
            .into_any_element()
    }

    pub(crate) fn start_update_check(&mut self, cx: &mut Context<Self>, manual: bool) {
        if self.update_check_running {
            return;
        }
        self.update_check_running = true;
        let include_prereleases = self.settings.updates.include_prereleases;
        let skipped_version = self.settings.updates.skipped_version.clone();
        let sender = self.background_event_sender.clone();
        std::thread::spawn(move || {
            if !manual {
                std::thread::sleep(std::time::Duration::from_secs(2));
            }
            let result = check_for_updates(
                env!("CARGO_PKG_VERSION"),
                include_prereleases,
                skipped_version.as_deref(),
                lyrics_runtime::updater::detect_current_distribution(matches!(
                    lyrics_storage::app_paths::AppPaths::resolve().map(|paths| paths.storage_mode),
                    Ok(lyrics_storage::app_paths::StorageMode::Portable)
                )),
            )
            .map_err(|error| format!("{error:#}"));
            let _ = sender.send_blocking(BackgroundEvent::UpdateCheckFinished { result, manual });
        });
        cx.notify();
    }

    pub(crate) fn download_available_update(&mut self, cx: &mut Context<Self>) {
        let Some(update) = self.available_update.clone() else {
            return;
        };
        if self.update_download_running {
            return;
        }
        let Some(asset) = update.asset.clone() else {
            self.notify_user(
                NotificationKind::Info,
                self.text("manual-update-required"),
                cx,
            );
            return;
        };
        self.update_download_running = true;
        self.update_download_progress = Some((0, asset.size_bytes));
        let cancellation = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        self.update_download_cancelled = Some(cancellation.clone());
        let updates_dir = self.paths.updates_dir.clone();
        let sender = self.background_event_sender.clone();
        std::thread::spawn(move || {
            let progress_sender = sender.clone();
            let mut last_reported_bytes = u64::MAX;
            let result = lyrics_runtime::updater::download_and_verify_update_cancellable(
                &update,
                &updates_dir,
                move |downloaded, total| {
                    let should_report = last_reported_bytes == u64::MAX
                        || downloaded == total
                        || downloaded.saturating_sub(last_reported_bytes) >= 512 * 1024;
                    if should_report {
                        last_reported_bytes = downloaded;
                        let _ = progress_sender.send_blocking(
                            BackgroundEvent::UpdateDownloadProgress {
                                downloaded_bytes: downloaded,
                                total_bytes: total,
                            },
                        );
                    }
                },
                &cancellation,
            )
            .map_err(|error| format!("{error:#}"));
            let _ = sender.send_blocking(BackgroundEvent::UpdateDownloadFinished { result });
        });
        cx.notify();
    }

    pub(crate) fn skip_available_version(&mut self, cx: &mut Context<Self>) {
        if let Some(update) = &self.available_update {
            self.settings.updates.skipped_version = Some(update.version.to_string());
        }
        self.available_update = None;
        self.persist_settings(cx);
        self.notify_user(NotificationKind::Info, self.text("skip-version-done"), cx);
        cx.notify();
    }

    pub(crate) fn finish_update_check(
        &mut self,
        result: Result<Option<AvailableUpdate>, String>,
        manual: bool,
        cx: &mut Context<Self>,
    ) {
        self.update_check_running = false;
        match result {
            Ok(update) => {
                if update.is_none() && manual {
                    self.notify_user(NotificationKind::Info, self.text("no-update-available"), cx);
                }
                self.available_update = update;
            }
            Err(error) => {
                self.log_runtime_error(format!("update check failed: {error}"), cx);
                if manual {
                    self.notify_user(
                        NotificationKind::Warning,
                        format!("{}: {error}", self.text("check-update-failed")),
                        cx,
                    );
                }
            }
        }
    }

    pub(crate) fn finish_update_download(
        &mut self,
        result: Result<VerifiedUpdateDownload, String>,
        cx: &mut Context<Self>,
    ) {
        self.update_download_running = false;
        self.update_download_progress = None;
        self.update_download_cancelled = None;
        let installation = result.and_then(|download| {
            install_verified_update(
                &download,
                matches!(self.paths.storage_mode, StorageMode::Portable),
            )
            .map_err(|error| format!("{}: {error:#}", self.text("install-failed-fallback")))
        });
        match installation {
            Ok(UpdateInstallOutcome::InstallerStarted(path)) => {
                let should_exit_for_installer = cfg!(target_os = "windows")
                    && path.extension().and_then(|extension| extension.to_str()) == Some("exe");
                self.notify_user(
                    NotificationKind::Success,
                    format!("{}: {}", self.text("update-ready"), path.display()),
                    cx,
                );
                if should_exit_for_installer {
                    cx.quit();
                }
            }
            Ok(UpdateInstallOutcome::PortableReplacementScheduled { .. }) => {
                self.notify_user(
                    NotificationKind::Success,
                    self.text("portable-update-scheduled"),
                    cx,
                );
                cx.quit();
            }
            Ok(UpdateInstallOutcome::ManualDownloadReady(path)) => {
                self.notify_user(
                    NotificationKind::Warning,
                    format!("{} {}", self.text("update-downloaded"), path.display()),
                    cx,
                );
            }
            Err(error) => {
                self.log_runtime_error(format!("update failed: {error}"), cx);
                self.notify_user(NotificationKind::Error, error, cx);
            }
        }
    }

    pub(crate) fn open_update_download_folder(&mut self, cx: &mut Context<Self>) {
        let path = self.paths.cache_dir.join("updates");
        match std::fs::create_dir_all(&path) {
            Ok(()) => self.open_storage_path(path, cx),
            Err(error) => {
                self.log_runtime_error(
                    format!("failed to create update download folder: {error}"),
                    cx,
                );
                self.notify_user(NotificationKind::Error, error.to_string(), cx);
            }
        }
    }
}
