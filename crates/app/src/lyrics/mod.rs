mod generation_notice_view;
mod line_editing;
mod line_view;
mod live_lyrics_view;
mod lyric_file_actions;
mod lyrics_surface_view;
mod timestamp_adjustment;
mod timestamp_offset_menu;

pub(crate) use line_editing::LyricLineEdit;
pub(crate) use timestamp_adjustment::{OffsetScope, TimestampDrag};

use crate::application::LyricsTranscriberApp;
use gpui::Context;
use lyrics_core::song_queue::SongQueueStatus;
use lyrics_core::synced_lyrics::SyncedLyrics;

impl LyricsTranscriberApp {
    pub(crate) fn selected_lyrics(&self) -> Option<SyncedLyrics> {
        self.selected_song().and_then(|song| song.editable_lyrics())
    }

    pub(crate) fn selected_lyrics_are_editable(&self) -> bool {
        self.selected_song().is_some_and(|song| {
            self.song_can_be_exported(song) && !self.song_is_in_running_export(song.id)
        })
    }

    pub(crate) fn change_selected_lyrics(
        &mut self,
        change: impl FnOnce(&SyncedLyrics) -> SyncedLyrics,
        cx: &mut Context<Self>,
    ) {
        if !self.selected_lyrics_are_editable() {
            return;
        }
        let changed_song_id = self.selected_song_mut().and_then(|song| {
            let current = song.editable_lyrics()?;
            let changed = change(&current);
            (changed != current).then(|| {
                song.replace_lyrics_with_undo(changed);
                song.status = SongQueueStatus::ReadyForReview;
                song.id
            })
        });
        if let Some(song_id) = changed_song_id {
            self.failed_export_song_ids.remove(&song_id);
            self.export_selected_song_ids.insert(song_id);
        }
        cx.notify();
    }

    pub(crate) fn undo_lyric_change(&mut self, cx: &mut Context<Self>) {
        self.commit_lyric_line_edit(cx);
        self.step_lyric_history(|song| (&mut song.undo_history, &mut song.redo_history), cx);
    }

    pub(crate) fn redo_lyric_change(&mut self, cx: &mut Context<Self>) {
        self.commit_lyric_line_edit(cx);
        self.step_lyric_history(|song| (&mut song.redo_history, &mut song.undo_history), cx);
    }

    fn step_lyric_history(
        &mut self,
        histories: impl Fn(
            &mut lyrics_core::song_queue::SongQueueItem,
        ) -> (&mut Vec<SyncedLyrics>, &mut Vec<SyncedLyrics>),
        cx: &mut Context<Self>,
    ) {
        if !self.selected_lyrics_are_editable() {
            return;
        }
        let changed_song_id = self.selected_song_mut().and_then(|song| {
            if let Some(current) = song.editable_lyrics() {
                let (source, destination) = histories(song);
                if let Some(replacement) = source.pop() {
                    destination.push(current);
                    song.generated_lyrics = Some(replacement);
                    song.status = SongQueueStatus::ReadyForReview;
                    return Some(song.id);
                }
            }
            None
        });
        self.export_selected_song_ids.extend(changed_song_id);
        let line_count = self
            .selected_lyrics()
            .map_or(0, |lyrics| lyrics.lines.len());
        self.selected_line_index = self
            .selected_line_index
            .filter(|line_index| *line_index < line_count);
        self.last_timestamp_scroll = None;
        cx.notify();
    }
}
