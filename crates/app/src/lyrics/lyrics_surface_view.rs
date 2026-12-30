use super::line_view::LyricLineState;
use super::live_lyrics_view::placeholder_rows;
use crate::application::LyricsTranscriberApp;
use crate::generation::partial_lyrics;
use crate::playback::line_at_position;
use crate::theme::Theme;
use gpui::{div, point, prelude::*, px, AnyElement, Context};
use lyrics_core::song_queue::{SongQueueItem, SongQueueStatus};
use lyrics_core::synced_lyrics::{validate_synced_lyrics, SyncedLyrics};
use std::collections::HashMap;

impl LyricsTranscriberApp {
    pub(crate) fn lyrics_surface(&self, theme: Theme, cx: &mut Context<Self>) -> AnyElement {
        let Some(song) = self.selected_song() else {
            return div().flex_1().into_any_element();
        };
        let bars = [
            self.generation_notice(theme, song, cx),
            self.thinking_strip(theme, song, cx),
        ]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>();
        div()
            .flex_1()
            .min_w_0()
            .min_h_0()
            .flex()
            .flex_col()
            .when(!bars.is_empty(), |element| {
                element.child(
                    div()
                        .flex_none()
                        .px_4()
                        .pt_3()
                        .pb_1()
                        .flex()
                        .flex_col()
                        .gap_2()
                        .children(bars),
                )
            })
            .child(
                div()
                    .id("lyrics-surface")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .track_scroll(&self.lyrics_scroll_handle)
                    .px_4()
                    .py_3()
                    .flex()
                    .flex_col()
                    .gap(px(2.0))
                    .children(self.lyrics_surface_rows(theme, song, cx)),
            )
            .into_any_element()
    }

    fn lyrics_surface_rows(
        &self,
        theme: Theme,
        song: &SongQueueItem,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        if song.status.is_actively_generating() {
            return self.live_lyric_rows(theme, song);
        }
        if let Some(lyrics) = song.editable_lyrics() {
            return self.editable_lyric_rows(theme, song, &lyrics, cx);
        }
        let interrupted = matches!(
            song.status,
            SongQueueStatus::Failed(_) | SongQueueStatus::Cancelled
        );
        if interrupted && partial_lyrics(song).is_some() {
            return self.live_lyric_rows(theme, song);
        }
        self.unformatted_answer(theme, song)
            .filter(|_| interrupted)
            .map(|answer| vec![answer])
            .unwrap_or_else(|| placeholder_rows(theme, false))
    }

    fn editable_lyric_rows(
        &self,
        theme: Theme,
        song: &SongQueueItem,
        lyrics: &SyncedLyrics,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let problems = self.problems_by_line(song, lyrics);
        let playing_line = (self.is_playing() || self.playback_position_milliseconds > 0)
            .then(|| line_at_position(lyrics, self.playback_position_milliseconds))
            .flatten();
        let editable = self.selected_lyrics_are_editable();
        lyrics
            .lines
            .iter()
            .enumerate()
            .map(|(line_index, line)| {
                self.lyric_line_row(
                    theme,
                    line,
                    LyricLineState {
                        line_index,
                        playing: playing_line == Some(line_index),
                        editable,
                        problem: problems.get(&line_index).cloned(),
                    },
                    cx,
                )
            })
            .collect()
    }

    fn problems_by_line(
        &self,
        song: &SongQueueItem,
        lyrics: &SyncedLyrics,
    ) -> HashMap<usize, String> {
        validate_synced_lyrics(lyrics, song.metadata.duration_milliseconds)
            .into_iter()
            .filter(|issue| !["blank-line", "end-before-start"].contains(&issue.code.as_str()))
            .filter_map(|issue| {
                issue.line_index.map(|line_index| {
                    (line_index, self.text(&format!("validation-{}", issue.code)))
                })
            })
            .fold(HashMap::new(), |mut problems, (line_index, problem)| {
                problems
                    .entry(line_index)
                    .and_modify(|text: &mut String| {
                        text.push('\n');
                        text.push_str(problem);
                    })
                    .or_insert_with(|| problem.to_string());
                problems
            })
    }

    pub(crate) fn scroll_to_lyric_line(&self, line_index: usize) {
        let handle = &self.lyrics_scroll_handle;
        let Some(line_bounds) = handle.bounds_for_item(line_index) else {
            return;
        };
        let surface = handle.bounds();
        let visible_center = line_bounds.center().y + handle.offset().y;
        let comfortable_top = surface.top() + surface.size.height * 0.2;
        let comfortable_bottom = surface.top() + surface.size.height * 0.75;
        if visible_center < comfortable_top || visible_center > comfortable_bottom {
            let centered = surface.top() + surface.size.height * 0.4 - line_bounds.center().y;
            handle.set_offset(point(
                px(0.0),
                centered.clamp(-handle.max_offset().y, px(0.0)),
            ));
        }
    }
}
