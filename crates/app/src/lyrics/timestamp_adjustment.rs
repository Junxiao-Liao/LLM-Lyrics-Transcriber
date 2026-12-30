use super::line_editing::with_changed_line;
use crate::application::LyricsTranscriberApp;
use gpui::Context;
use lyrics_core::synced_lyrics::{
    recompute_inferred_line_endings, shift_all_timestamps, shift_timestamps_from_index,
    SyncedLyrics,
};
use std::time::{Duration, Instant};

const DRAG_MILLISECONDS_PER_PIXEL: f32 = 10.0;
const DRAG_THRESHOLD_PIXELS: f32 = 3.0;
const SCROLL_STEP_MILLISECONDS: i64 = 50;
const SCROLL_UNDO_GROUPING: Duration = Duration::from_millis(1200);
const LARGEST_OFFSET_MILLISECONDS: f64 = 86_400_000.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum OffsetScope {
    ThisLine,
    FromHere,
    AllLines,
}

#[derive(Clone, Debug)]
pub(crate) struct TimestampDrag {
    pub line_index: usize,
    pub original_lyrics: SyncedLyrics,
    pub start_x: f32,
    pub offset_milliseconds: i64,
}

impl LyricsTranscriberApp {
    pub(crate) fn begin_timestamp_drag(
        &mut self,
        line_index: usize,
        pointer_x: f32,
        cx: &mut Context<Self>,
    ) {
        self.timestamp_drag = self
            .line_index_after_closing_edit(line_index, cx)
            .zip(self.selected_lyrics())
            .filter(|_| self.selected_lyrics_are_editable())
            .map(|(line_index, original_lyrics)| TimestampDrag {
                line_index,
                original_lyrics,
                start_x: pointer_x,
                offset_milliseconds: 0,
            });
        cx.notify();
    }

    pub(crate) fn update_timestamp_drag(&mut self, pointer_x: f32, cx: &mut Context<Self>) {
        if let Some(drag) = self.timestamp_drag.as_mut() {
            let distance = pointer_x - drag.start_x;
            if drag.offset_milliseconds != 0 || distance.abs() >= DRAG_THRESHOLD_PIXELS {
                drag.offset_milliseconds = (distance * DRAG_MILLISECONDS_PER_PIXEL).round() as i64;
                self.selected_line_index = Some(drag.line_index);
                cx.notify();
            }
        }
    }

    pub(crate) fn finish_timestamp_drag(&mut self, cx: &mut Context<Self>) -> bool {
        let Some(drag) = self.timestamp_drag.take() else {
            return false;
        };
        cx.notify();
        if drag.offset_milliseconds == 0 {
            return false;
        }
        self.shift_timestamps(
            OffsetScope::ThisLine,
            drag.line_index,
            drag.offset_milliseconds,
            cx,
        );
        true
    }

    pub(crate) fn dragged_line_start(&self, line_index: usize) -> Option<u64> {
        self.timestamp_drag
            .as_ref()
            .filter(|drag| drag.line_index == line_index)
            .and_then(|drag| {
                drag.original_lyrics.lines.get(line_index).map(|line| {
                    line.start_milliseconds
                        .saturating_add_signed(drag.offset_milliseconds)
                })
            })
    }

    pub(crate) fn scroll_timestamp(
        &mut self,
        line_index: usize,
        upwards: bool,
        cx: &mut Context<Self>,
    ) {
        let Some(line_index) = self.line_index_after_closing_edit(line_index, cx) else {
            return;
        };
        let continues_previous_scroll =
            self.last_timestamp_scroll
                .is_some_and(|(scrolled_line, scrolled_at)| {
                    scrolled_line == line_index && scrolled_at.elapsed() < SCROLL_UNDO_GROUPING
                });
        let undo_depth = self
            .selected_song()
            .map_or(0, |song| song.undo_history.len());
        self.shift_timestamps(
            OffsetScope::ThisLine,
            line_index,
            if upwards {
                SCROLL_STEP_MILLISECONDS
            } else {
                -SCROLL_STEP_MILLISECONDS
            },
            cx,
        );
        if continues_previous_scroll {
            if let Some(song) = self.selected_song_mut() {
                song.undo_history.truncate(undo_depth);
            }
        }
        self.last_timestamp_scroll = Some((line_index, Instant::now()));
    }

    pub(crate) fn shift_timestamps(
        &mut self,
        scope: OffsetScope,
        line_index: usize,
        offset_milliseconds: i64,
        cx: &mut Context<Self>,
    ) {
        self.change_selected_lyrics(
            |lyrics| match scope {
                OffsetScope::ThisLine => with_changed_line(lyrics, line_index, |line| {
                    line.start_milliseconds = line
                        .start_milliseconds
                        .saturating_add_signed(offset_milliseconds)
                }),
                OffsetScope::FromHere => {
                    shift_timestamps_from_index(lyrics, line_index, offset_milliseconds)
                }
                OffsetScope::AllLines => shift_all_timestamps(lyrics, offset_milliseconds),
            },
            cx,
        );
    }

    pub(crate) fn apply_typed_offset(&mut self, cx: &mut Context<Self>) {
        let typed = self.text_inputs.timestamp_offset.read(cx).content();
        match (
            parse_offset_milliseconds(&typed),
            self.timestamp_offset_line(),
        ) {
            (Some(offset), Some(line_index)) => {
                self.offset_input_invalid = false;
                self.shift_timestamps(self.offset_scope, line_index, offset, cx);
            }
            _ => self.offset_input_invalid = true,
        }
        cx.notify();
    }

    pub(crate) fn set_line_to_playback_time(&mut self, line_index: usize, cx: &mut Context<Self>) {
        let position = self.playback_position_milliseconds;
        self.change_selected_lyrics(
            |lyrics| {
                with_changed_line(lyrics, line_index, |line| {
                    line.start_milliseconds = position
                })
            },
            cx,
        );
    }

    pub(crate) fn toggle_tap_to_sync(&mut self, cx: &mut Context<Self>) {
        self.commit_lyric_line_edit(cx);
        self.tap_to_sync_active = !self.tap_to_sync_active && self.selected_lyrics_are_editable();
        if self.tap_to_sync_active {
            let line_index = *self.selected_line_index.get_or_insert(0);
            self.scroll_to_lyric_line(line_index);
        }
        cx.notify();
    }

    pub(crate) fn stamp_tap_to_sync_line(&mut self, cx: &mut Context<Self>) {
        if !self.tap_to_sync_active {
            self.toggle_tap_to_sync(cx);
            return;
        }
        let Some(line_index) = self.selected_line_index else {
            return;
        };
        let position = self.playback_position_milliseconds;
        self.change_selected_lyrics(
            |lyrics| {
                let mut changed = with_changed_line(lyrics, line_index, |line| {
                    line.start_milliseconds = position
                });
                recompute_inferred_line_endings(&mut changed.lines);
                changed
            },
            cx,
        );
        let next_line = line_index + 1;
        let has_next_line = self
            .selected_lyrics()
            .is_some_and(|lyrics| next_line < lyrics.lines.len());
        if has_next_line {
            self.selected_line_index = Some(next_line);
            self.scroll_to_lyric_line(next_line);
        } else {
            self.tap_to_sync_active = false;
        }
        cx.notify();
    }
}

fn parse_offset_milliseconds(typed: &str) -> Option<i64> {
    let compact = typed
        .chars()
        .filter(|character| !character.is_whitespace())
        .collect::<String>()
        .to_lowercase()
        .replace('−', "-")
        .replace(',', ".");
    let (number, milliseconds_per_unit) = ["ms", "毫秒"]
        .iter()
        .find_map(|unit| compact.strip_suffix(unit))
        .map(|number| (number, 1.0))
        .or_else(|| {
            ["s", "秒"]
                .iter()
                .find_map(|unit| compact.strip_suffix(unit))
                .map(|number| (number, 1000.0))
        })
        .unwrap_or((compact.as_str(), 1000.0));
    number
        .parse::<f64>()
        .ok()
        .map(|value| value * milliseconds_per_unit)
        .filter(|offset| offset.is_finite() && offset.abs() <= LARGEST_OFFSET_MILLISECONDS)
        .map(|offset| offset.round() as i64)
}
