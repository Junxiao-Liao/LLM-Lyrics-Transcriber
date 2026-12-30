use crate::application::{AppScreen, LyricsTranscriberApp};
use crate::controls::{icon_button, pressable, tabular_digits, tooltip, IconButton};
use crate::icons::{icon, turning_ring, Icon};
use crate::playback::format_duration;
use crate::songs::{song_artist, song_presentation_state, song_title, SongPresentationState};
use crate::theme::{with_alpha, Theme};
use gpui::{div, prelude::*, px, AnyElement, Context, Pixels, SharedString};
use lyrics_core::song_queue::{SongQueueItem, SongQueueStatus};
use uuid::Uuid;

impl LyricsTranscriberApp {
    pub(crate) fn song_sidebar(
        &self,
        theme: Theme,
        compact: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let rows = self
            .songs
            .iter()
            .map(|song| {
                if compact {
                    self.compact_song_row(theme, song, cx)
                } else {
                    self.song_row(theme, song, cx)
                }
            })
            .collect::<Vec<_>>();
        div()
            .w(sidebar_width(theme, compact))
            .flex_none()
            .h_full()
            .flex()
            .flex_col()
            .bg(theme.panel)
            .border_r_1()
            .border_color(theme.border_subtle)
            .child(self.sidebar_add_buttons(theme, compact, cx))
            .child(
                div()
                    .id("song-list")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .px_2()
                    .flex()
                    .flex_col()
                    .gap(px(2.0))
                    .children(rows),
            )
            .child(self.sidebar_footer(theme, compact, cx))
            .into_any_element()
    }

    fn sidebar_add_buttons(
        &self,
        theme: Theme,
        compact: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        div()
            .flex_none()
            .p_2()
            .min_h(theme.control_size(56.0))
            .flex()
            .items_center()
            .gap_1()
            .when(compact, |element| element.flex_col())
            .child(icon_button(
                theme,
                IconButton::new("add-songs", Icon::AddNote, self.text("add-songs"))
                    .shortcut("secondary-i"),
                cx.listener(|this, _, _, cx| this.open_file_picker(cx)),
            ))
            .child(icon_button(
                theme,
                IconButton::new("add-folder", Icon::AddFolder, self.text("add-folder")),
                cx.listener(|this, _, _, cx| this.open_folder_picker(cx)),
            ))
            .when(self.running_song_scans > 0, |element| {
                element.child(
                    div()
                        .size(theme.control_size(32.0))
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(turning_ring(theme.control_size(16.0), theme.accent_text)),
                )
            })
            .when(self.songs.len() > 1, |element| {
                element
                    .when(!compact, |element| element.child(div().flex_1()))
                    .child(icon_button(
                        theme,
                        IconButton::new(
                            "remove-all-songs",
                            Icon::Bin,
                            self.text("remove-all-songs"),
                        ),
                        cx.listener(|this, _, _, cx| this.remove_all_songs(cx)),
                    ))
            })
            .into_any_element()
    }

    fn song_row(&self, theme: Theme, song: &SongQueueItem, cx: &mut Context<Self>) -> AnyElement {
        let song_id = song.id;
        let group = song_row_group(song_id);
        let working_detail = self.song_progress_detail(song);
        let second_line = working_detail
            .clone()
            .map(|detail| (detail, theme.accent_text))
            .or_else(|| song_artist(song).map(|artist| (artist, theme.text_secondary)));
        let element = div()
            .id(SharedString::from(format!("song-row-{song_id}")))
            .group(group.clone())
            .relative()
            .flex_none()
            .min_h(theme.control_size(48.0))
            .px(px(10.0))
            .py(px(6.0))
            .flex()
            .items_center()
            .gap_3()
            .rounded(px(10.0))
            .when(self.selected_song_id == Some(song_id), |element| {
                element.bg(theme.selected)
            })
            .when(self.selected_song_id != Some(song_id), |element| {
                element.hover(move |style| style.bg(theme.elevated))
            })
            .child(self.song_status_mark(theme, song))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(
                        div()
                            .truncate()
                            .text_size(theme.body_text_size())
                            .line_height(theme.body_text_size() * 1.4)
                            .child(song_title(song)),
                    )
                    .children(second_line.map(|(text, color)| {
                        div()
                            .truncate()
                            .text_size(theme.small_text_size())
                            .line_height(theme.small_text_size() * 1.45)
                            .text_color(color)
                            .child(text)
                    })),
            )
            .child(
                div()
                    .min_w(theme.control_size(32.0))
                    .h(theme.control_size(32.0))
                    .relative()
                    .flex()
                    .items_center()
                    .justify_end()
                    .children(song.metadata.duration_milliseconds.map(|duration| {
                        div()
                            .group_hover(group.clone(), |style| style.invisible())
                            .text_size(theme.small_text_size())
                            .font_features(tabular_digits())
                            .text_color(theme.text_secondary)
                            .child(format_duration(duration))
                    }))
                    .child(
                        div()
                            .absolute()
                            .right_0()
                            .invisible()
                            .group_hover(group, |style| style.visible())
                            .child(self.song_row_button(theme, song, cx)),
                    ),
            );
        pressable(
            element,
            theme,
            true,
            cx.listener(move |this, _, window, cx| {
                this.select_song(song_id, cx);
                this.focus_main_screen(window, cx);
            }),
        )
        .into_any_element()
    }

    fn song_row_button(
        &self,
        theme: Theme,
        song: &SongQueueItem,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let song_id = song.id;
        if self.song_can_be_stopped(song) {
            icon_button(
                theme,
                IconButton::new(
                    format!("stop-song-{song_id}"),
                    Icon::Stop,
                    self.text("stop"),
                ),
                cx.listener(move |this, _, _, cx| this.stop_work_on_songs(&[song_id], cx)),
            )
        } else {
            icon_button(
                theme,
                IconButton::new(
                    format!("remove-song-{song_id}"),
                    Icon::X,
                    self.text("remove"),
                ),
                cx.listener(move |this, _, _, cx| this.remove_song(song_id, cx)),
            )
        }
        .into_any_element()
    }

    fn compact_song_row(
        &self,
        theme: Theme,
        song: &SongQueueItem,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let song_id = song.id;
        let group = song_row_group(song_id);
        let selected = self.selected_song_id == Some(song_id);
        let element = div()
            .id(SharedString::from(format!("compact-song-row-{song_id}")))
            .group(group.clone())
            .relative()
            .flex_none()
            .w_full()
            .h(theme.control_size(40.0))
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(10.0))
            .when(selected, |element| element.bg(theme.selected))
            .when(!selected, |element| {
                element.hover(move |style| style.bg(theme.elevated))
            })
            .tooltip(tooltip(
                theme,
                [Some(song_title(song)), song_artist(song)]
                    .into_iter()
                    .flatten()
                    .collect::<Vec<_>>()
                    .join(" · "),
            ))
            .child(self.song_status_mark(theme, song));
        let remove_button = div()
            .id(SharedString::from(format!("compact-remove-{song_id}")))
            .absolute()
            .top(px(1.0))
            .right(px(1.0))
            .size(theme.control_size(16.0))
            .flex()
            .items_center()
            .justify_center()
            .rounded_full()
            .bg(theme.selected)
            .invisible()
            .group_hover(group, |style| style.visible())
            .tooltip(tooltip(theme, self.text("remove")))
            .child(icon(
                Icon::X,
                theme.control_size(12.0),
                theme.text_secondary,
            ));
        pressable(
            element,
            theme,
            true,
            cx.listener(move |this, _, window, cx| {
                this.select_song(song_id, cx);
                this.focus_main_screen(window, cx);
            }),
        )
        .child(pressable(
            remove_button,
            theme,
            true,
            cx.listener(move |this, _, _, cx| this.remove_song(song_id, cx)),
        ))
        .into_any_element()
    }

    fn song_status_mark(&self, theme: Theme, song: &SongQueueItem) -> AnyElement {
        let size = theme.control_size(20.0);
        let state = song_presentation_state(song);
        let mark = match state {
            SongPresentationState::Waiting => {
                icon(Icon::Circle, size, with_alpha(theme.text_secondary, 0.65))
            }
            SongPresentationState::Working => turning_ring(size, theme.accent_text),
            SongPresentationState::LyricsReady => {
                icon(Icon::CheckCircle, size, theme.status_success)
            }
            SongPresentationState::Exported => {
                icon(Icon::ExportedCircle, size, theme.status_success)
            }
            SongPresentationState::Failed => {
                icon(Icon::ExclamationCircle, size, theme.status_error)
            }
        };
        let label_key = match state {
            SongPresentationState::Waiting => "song-waiting",
            SongPresentationState::Working => "song-working",
            SongPresentationState::LyricsReady => "song-lyrics-ready",
            SongPresentationState::Exported => "song-exported",
            SongPresentationState::Failed => "song-failed",
        };
        div()
            .id(SharedString::from(format!("song-mark-{}", song.id)))
            .flex_none()
            .tooltip(tooltip(theme, self.text(label_key)))
            .child(mark)
            .into_any_element()
    }

    pub(crate) fn song_progress_detail(&self, song: &SongQueueItem) -> Option<String> {
        let phase_key = match song.status {
            SongQueueStatus::PreparingAudio => "preparing-audio",
            SongQueueStatus::WaitingForModel => "waiting-for-model",
            SongQueueStatus::Thinking => "thinking",
            SongQueueStatus::StreamingLyrics => "writing-lyrics",
            SongQueueStatus::RefiningLyrics => "refining-lyrics",
            SongQueueStatus::Exporting => "exporting",
            _ => return None,
        };
        let part = song
            .generation_diagnostics
            .as_ref()
            .filter(|_| song.status.is_actively_generating())
            .and_then(|diagnostics| {
                let total = diagnostics.total_chunks.filter(|total| *total > 1)?;
                let current = (diagnostics.completed_chunks.unwrap_or(0) + 1).min(total);
                Some(format!("{current}/{total}"))
            });
        let elapsed = self
            .generation_started_at
            .get(&song.id)
            .map(|started| format_duration(started.elapsed().as_millis() as u64));
        Some(
            [Some(self.text(phase_key).to_string()), part, elapsed]
                .into_iter()
                .flatten()
                .collect::<Vec<_>>()
                .join(" · "),
        )
    }

    fn sidebar_footer(&self, theme: Theme, compact: bool, cx: &mut Context<Self>) -> AnyElement {
        let model_ready = self.model_connection_is_ready();
        let model_label = self
            .active_profile()
            .map(|profile| profile.selected_model_id)
            .filter(|model_id| model_ready && !model_id.is_empty())
            .map(|model_id| model_id.rsplit('/').next().unwrap_or(&model_id).to_string())
            .unwrap_or_else(|| self.text("set-up-model").to_string());
        let settings_tooltip = match &self.available_update {
            Some(update) => self.text_with(
                "settings-with-update",
                &[("version", &update.version.to_string())],
            ),
            None => self.text("settings").to_string(),
        };
        let settings_button = div()
            .relative()
            .child(icon_button(
                theme,
                IconButton::new("open-settings", Icon::Gear, settings_tooltip)
                    .shortcut("secondary-comma"),
                cx.listener(|this, _, _, cx| this.show_screen(AppScreen::Settings, cx)),
            ))
            .when(self.available_update.is_some(), |element| {
                element.child(
                    div()
                        .absolute()
                        .top(px(4.0))
                        .right(px(4.0))
                        .size(px(8.0))
                        .rounded_full()
                        .bg(theme.accent_text),
                )
            });
        let model_button = div()
            .id("open-model-settings")
            .min_w_0()
            .h(theme.control_size(32.0))
            .px_2()
            .flex()
            .items_center()
            .gap_2()
            .rounded(px(8.0))
            .hover(move |style| style.bg(theme.elevated))
            .text_size(theme.small_text_size())
            .text_color(if model_ready {
                theme.text_secondary
            } else {
                theme.status_warning
            })
            .tooltip(tooltip(theme, self.text("change-model")))
            .when(!model_ready, |element| {
                element.child(icon(
                    Icon::Key,
                    theme.control_size(16.0),
                    theme.status_warning,
                ))
            })
            .child(div().min_w_0().truncate().child(model_label));
        div()
            .flex_none()
            .p_2()
            .flex()
            .items_center()
            .gap_1()
            .when(compact, |element| element.justify_center())
            .child(settings_button)
            .when(!compact, |element| {
                element.child(pressable(
                    model_button,
                    theme,
                    true,
                    cx.listener(move |this, _, _, cx| {
                        if model_ready {
                            this.show_screen(AppScreen::Settings, cx)
                        } else {
                            this.open_model_setup(cx)
                        }
                    }),
                ))
            })
            .into_any_element()
    }
}

pub(crate) fn sidebar_width(theme: Theme, compact: bool) -> Pixels {
    if compact {
        theme.control_size(56.0)
    } else {
        theme.panel_size(272.0)
    }
}

fn song_row_group(song_id: Uuid) -> SharedString {
    format!("song-row-group-{song_id}").into()
}
