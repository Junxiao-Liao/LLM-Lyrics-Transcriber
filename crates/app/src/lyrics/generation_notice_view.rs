use super::line_view::LYRICS_MAXIMUM_WIDTH;
use crate::application::LyricsTranscriberApp;
use crate::controls::{button_with_icon, notice_bar, ButtonTone, Notice};
use crate::generation::{partial_lyrics, readable_failure_reason, FailureRemedy};
use crate::icons::Icon;
use crate::theme::Theme;
use gpui::{prelude::*, AnyElement, Context};
use lyrics_core::song_queue::{SongQueueItem, SongQueueStatus};

const NORMAL_FINISH_REASONS: [&str; 3] = ["stop", "end_turn", "completed"];

impl LyricsTranscriberApp {
    pub(super) fn generation_notice(
        &self,
        theme: Theme,
        song: &SongQueueItem,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let notice = match &song.status {
            SongQueueStatus::Failed(reason) => self.failure_notice(theme, song, reason, cx),
            SongQueueStatus::Cancelled => Notice {
                icon: Icon::Stop,
                color: theme.text_secondary,
                message: self.text("generation-stopped").to_string(),
                detail: None,
                buttons: [
                    self.use_partial_lyrics_button(theme, song, cx),
                    Some(self.generate_again_button(theme, song, "try-again", cx)),
                ]
                .into_iter()
                .flatten()
                .collect(),
            },
            SongQueueStatus::ReadyForReview => {
                let finish_reason = abnormal_finish_reason(song)?;
                Notice {
                    icon: Icon::Warning,
                    color: theme.status_warning,
                    message: self.text("lyrics-may-be-incomplete").to_string(),
                    detail: Some(finish_reason),
                    buttons: vec![self.generate_again_button(theme, song, "generate-again", cx)],
                }
            }
            _ => return None,
        };
        Some(
            notice_bar(theme, notice)
                .max_w(theme.panel_size(LYRICS_MAXIMUM_WIDTH))
                .mx_auto()
                .into_any_element(),
        )
    }

    fn failure_notice(
        &self,
        theme: Theme,
        song: &SongQueueItem,
        reason: &str,
        cx: &mut Context<Self>,
    ) -> Notice {
        let export_failed = self.failed_export_song_ids.contains(&song.id);
        let remedy = FailureRemedy::for_message(reason);
        let (message_key, buttons) = if export_failed {
            (
                "export-failed",
                vec![button_with_icon(
                    theme,
                    "export-again",
                    Icon::ExportTray,
                    self.text("export-again"),
                    ButtonTone::Secondary,
                    !self.work_is_running(),
                    cx.listener(|this, _, _, cx| this.open_export_panel(cx)),
                )
                .into_any_element()],
            )
        } else if remedy == FailureRemedy::CheckApiKey {
            (
                "api-key-rejected",
                vec![
                    button_with_icon(
                        theme,
                        "check-api-key",
                        Icon::Key,
                        self.text("check-api-key"),
                        ButtonTone::Secondary,
                        true,
                        cx.listener(|this, _, window, cx| this.edit_api_key(window, cx)),
                    )
                    .into_any_element(),
                    self.generate_again_button(theme, song, "try-again", cx),
                ],
            )
        } else {
            (
                if remedy == FailureRemedy::CheckConnection {
                    "provider-unreachable"
                } else {
                    "generation-failed"
                },
                [
                    self.use_partial_lyrics_button(theme, song, cx),
                    Some(self.generate_again_button(theme, song, "try-again", cx)),
                ]
                .into_iter()
                .flatten()
                .collect(),
            )
        };
        Notice {
            icon: Icon::ExclamationCircle,
            color: theme.status_error,
            message: self.text(message_key).to_string(),
            detail: Some(readable_failure_reason(reason)),
            buttons,
        }
    }

    fn use_partial_lyrics_button(
        &self,
        theme: Theme,
        song: &SongQueueItem,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let song_id = song.id;
        partial_lyrics(song).map(|lyrics| {
            button_with_icon(
                theme,
                "use-partial-lyrics",
                Icon::Check,
                self.text_with("keep-lines", &[("count", &lyrics.lines.len().to_string())]),
                ButtonTone::Secondary,
                true,
                cx.listener(move |this, _, _, cx| this.use_partial_lyrics(song_id, cx)),
            )
            .into_any_element()
        })
    }

    fn generate_again_button(
        &self,
        theme: Theme,
        song: &SongQueueItem,
        label_key: &str,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let song_id = song.id;
        button_with_icon(
            theme,
            "generate-song-again",
            Icon::Redo,
            self.text(label_key),
            ButtonTone::Secondary,
            !self.work_is_running(),
            cx.listener(move |this, _, _, cx| this.start_generation(&[song_id], cx)),
        )
        .into_any_element()
    }
}

fn abnormal_finish_reason(song: &SongQueueItem) -> Option<String> {
    song.generation_diagnostics
        .as_ref()
        .and_then(|diagnostics| diagnostics.finish_reason.clone())
        .filter(|reason| {
            !NORMAL_FINISH_REASONS
                .iter()
                .any(|normal| reason.eq_ignore_ascii_case(normal))
        })
}
