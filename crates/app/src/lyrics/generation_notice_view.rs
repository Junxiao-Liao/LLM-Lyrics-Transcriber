use super::line_view::LYRICS_MAXIMUM_WIDTH;
use crate::application::{AppScreen, LyricsTranscriberApp};
use crate::controls::{button_with_icon, tooltip, ButtonTone};
use crate::generation::{partial_lyrics, FailureRemedy};
use crate::icons::{icon, Icon};
use crate::theme::{with_alpha, Theme};
use gpui::{div, prelude::*, px, AnyElement, Context, Rgba, SharedString};
use lyrics_core::song_queue::{SongQueueItem, SongQueueStatus};

const NORMAL_FINISH_REASONS: [&str; 3] = ["stop", "end_turn", "completed"];

struct Notice {
    icon: Icon,
    color: Rgba,
    message: String,
    detail: Option<String>,
    buttons: Vec<AnyElement>,
}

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
        Some(notice_bar(theme, notice))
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
                        cx.listener(|this, _, window, cx| {
                            this.show_screen(AppScreen::ModelsApi, cx);
                            this.text_inputs
                                .api_key
                                .update(cx, |input, cx| input.focus_and_select_all(window, cx));
                        }),
                    )
                    .into_any_element(),
                    self.generate_again_button(theme, song, "try-again", cx),
                ],
            )
        } else {
            (
                "generation-failed",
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
            detail: Some(reason.to_string()),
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

fn notice_bar(theme: Theme, notice: Notice) -> AnyElement {
    div()
        .flex_none()
        .w_full()
        .max_w(theme.panel_size(LYRICS_MAXIMUM_WIDTH))
        .mx_auto()
        .px_4()
        .py(px(10.0))
        .flex()
        .flex_wrap()
        .items_center()
        .gap_3()
        .rounded(px(12.0))
        .bg(with_alpha(notice.color, 0.1))
        .child(icon(notice.icon, theme.control_size(20.0), notice.color))
        .child(
            div()
                .flex_1()
                .min_w(theme.panel_size(180.0))
                .child(
                    div()
                        .text_size(theme.body_text_size())
                        .line_height(theme.body_text_size() * 1.4)
                        .child(notice.message),
                )
                .children(notice.detail.map(|detail| {
                    div()
                        .id("notice-detail")
                        .line_clamp(2)
                        .text_size(theme.small_text_size())
                        .line_height(theme.small_text_size() * 1.45)
                        .text_color(theme.text_secondary)
                        .tooltip(tooltip(theme, SharedString::from(detail.clone())))
                        .child(detail)
                })),
        )
        .children(notice.buttons)
        .into_any_element()
}
