use crate::application::{BackgroundEvent, LyricsTranscriberApp};
use crate::notifications::{NotificationAction, NotificationKind};
use gpui::Context;
use lyrics_runtime::updater::{
    check_for_updates, install_verified_update, installation_closes_application, AvailableUpdate,
    UpdateInstallOutcome, VerifiedUpdateDownload,
};
use lyrics_storage::app_paths::StorageMode;

impl LyricsTranscriberApp {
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
        match result {
            Ok(download)
                if installation_closes_application(&download, self.runs_portable())
                    && self.closing_loses_work() =>
            {
                self.downloaded_update = Some(download);
                self.notify_user(NotificationKind::Success, self.text("update-ready"), cx);
            }
            Ok(download) => self.install_downloaded_update(&download, cx),
            Err(error) => self.report_update_problem(error, cx),
        }
    }

    fn runs_portable(&self) -> bool {
        matches!(self.paths.storage_mode, StorageMode::Portable)
    }

    pub(crate) fn update_waiting_for_restart(&self) -> Option<&VerifiedUpdateDownload> {
        self.downloaded_update.as_ref().filter(|download| {
            self.available_update
                .as_ref()
                .is_some_and(|update| update.version == download.version)
        })
    }

    pub(crate) fn install_waiting_update(&mut self, cx: &mut Context<Self>) {
        if let Some(download) = self.downloaded_update.take() {
            self.install_downloaded_update(&download, cx);
        }
    }

    fn report_update_problem(&mut self, error: String, cx: &mut Context<Self>) {
        self.log_runtime_error(format!("update failed: {error}"), cx);
        self.notify_user(NotificationKind::Error, error, cx);
    }

    fn install_downloaded_update(
        &mut self,
        download: &VerifiedUpdateDownload,
        cx: &mut Context<Self>,
    ) {
        let closes_application = installation_closes_application(download, self.runs_portable());
        let installation = install_verified_update(download, self.runs_portable())
            .map_err(|error| format!("{}: {error:#}", self.text("install-failed-fallback")));
        match installation {
            Ok(UpdateInstallOutcome::InstallerStarted(path)) => {
                self.notify_user(
                    NotificationKind::Success,
                    format!("{}: {}", self.text("update-ready"), path.display()),
                    cx,
                );
                if closes_application {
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
                let folder = path.parent().unwrap_or(&path).to_path_buf();
                self.notify_user_with_action(
                    NotificationKind::Success,
                    self.text("update-downloaded"),
                    Some(NotificationAction::OpenFolder(folder)),
                    cx,
                );
            }
            Err(error) => self.report_update_problem(error, cx),
        }
    }
}
