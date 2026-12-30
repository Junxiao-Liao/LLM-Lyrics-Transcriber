use crate::application::LyricsTranscriberApp;
use crate::notifications::NotificationKind;
use gpui::{Context, Window};
use lyrics_core::synced_lyrics::{
    format_lrc_timestamp, parse_lrc_timestamp, recompute_inferred_line_endings, SyncedLyricLine,
    SyncedLyrics,
};
use uuid::Uuid;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum LyricLineField {
    Text,
    Timestamp,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct LyricLineEdit {
    pub line_index: usize,
    pub field: LyricLineField,
    pub newly_inserted: bool,
}

impl LyricsTranscriberApp {
    pub(super) fn line_index_after_closing_edit(
        &mut self,
        line_index: usize,
        cx: &mut Context<Self>,
    ) -> Option<usize> {
        let inserted_line = self
            .lyric_line_edit
            .filter(|edit| edit.newly_inserted)
            .map(|edit| edit.line_index);
        let line_count = |app: &Self| app.selected_lyrics().map_or(0, |lyrics| lyrics.lines.len());
        let previous_line_count = line_count(self);
        self.commit_lyric_line_edit(cx);
        match inserted_line.filter(|_| line_count(self) < previous_line_count) {
            Some(discarded_line) if discarded_line == line_index => None,
            Some(discarded_line) if discarded_line < line_index => Some(line_index - 1),
            _ => Some(line_index),
        }
    }

    pub(crate) fn select_lyric_line(&mut self, line_index: usize, cx: &mut Context<Self>) {
        let Some(line_index) = self.line_index_after_closing_edit(line_index, cx) else {
            return;
        };
        self.selected_line_index = Some(line_index);
        self.last_timestamp_scroll = None;
        if let Some(start) = self.selected_lyrics().and_then(|lyrics| {
            lyrics
                .lines
                .get(line_index)
                .map(|line| line.start_milliseconds)
        }) {
            self.seek_playback_to_milliseconds(start, cx);
        }
        cx.notify();
    }

    pub(crate) fn move_line_selection(&mut self, step: isize, cx: &mut Context<Self>) {
        let line_count = self
            .selected_lyrics()
            .map_or(0, |lyrics| lyrics.lines.len());
        if line_count == 0 {
            return;
        }
        let line_index = self
            .selected_line_index
            .map_or(0, |current| current.saturating_add_signed(step))
            .min(line_count - 1);
        self.select_lyric_line(line_index, cx);
        self.scroll_to_lyric_line(line_index);
    }

    pub(crate) fn begin_lyric_line_edit(
        &mut self,
        line_index: usize,
        field: LyricLineField,
        newly_inserted: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.selected_lyrics_are_editable() {
            return;
        }
        let Some((line_index, line)) = self
            .line_index_after_closing_edit(line_index, cx)
            .zip(self.selected_lyrics())
            .and_then(|(line_index, lyrics)| {
                Some((line_index, lyrics.lines.get(line_index)?.clone()))
            })
        else {
            return;
        };
        self.selected_line_index = Some(line_index);
        self.open_menu = None;
        self.lyric_line_edit = Some(LyricLineEdit {
            line_index,
            field,
            newly_inserted,
        });
        let (input, content) = match field {
            LyricLineField::Text => (&self.text_inputs.lyric_line, line.text),
            LyricLineField::Timestamp => (
                &self.text_inputs.lyric_timestamp,
                timestamp_label(line.start_milliseconds),
            ),
        };
        input.update(cx, |input, cx| {
            input.set_content(&content);
            input.focus_and_select_all(window, cx);
        });
        cx.notify();
    }

    pub(crate) fn edit_selected_line_text(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(line_index) = self.selected_line_index {
            self.begin_lyric_line_edit(line_index, LyricLineField::Text, false, window, cx);
        }
    }

    pub(crate) fn begin_timestamp_edit(
        &mut self,
        line_index: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.begin_lyric_line_edit(line_index, LyricLineField::Timestamp, false, window, cx);
    }

    pub(crate) fn commit_lyric_line_edit(&mut self, cx: &mut Context<Self>) {
        let Some(edit) = self.lyric_line_edit.take() else {
            return;
        };
        match edit.field {
            LyricLineField::Text => {
                let text = self.text_inputs.lyric_line.read(cx).content();
                if edit.newly_inserted && text.trim().is_empty() {
                    self.discard_inserted_line();
                } else {
                    self.change_line(edit.line_index, cx, |line| line.text = text);
                }
            }
            LyricLineField::Timestamp => {
                let typed = self.text_inputs.lyric_timestamp.read(cx).content();
                match parse_lrc_timestamp(typed.trim()) {
                    Ok(milliseconds) => self.change_line(edit.line_index, cx, |line| {
                        line.start_milliseconds = milliseconds
                    }),
                    Err(_) => {
                        self.notify_user(
                            NotificationKind::Warning,
                            self.text("invalid-timestamp"),
                            cx,
                        );
                    }
                }
            }
        }
        cx.notify();
    }

    pub(crate) fn cancel_lyric_line_edit(&mut self, cx: &mut Context<Self>) {
        if self
            .lyric_line_edit
            .take()
            .is_some_and(|edit| edit.newly_inserted)
        {
            self.discard_inserted_line();
        }
        cx.notify();
    }

    fn discard_inserted_line(&mut self) {
        if let Some(song) = self.selected_song_mut() {
            if let Some(previous) = song.undo_history.pop() {
                song.generated_lyrics = Some(previous);
            }
        }
        self.selected_line_index = self
            .selected_line_index
            .map(|line_index| line_index.saturating_sub(1));
    }

    fn change_line(
        &mut self,
        line_index: usize,
        cx: &mut Context<Self>,
        change: impl FnOnce(&mut SyncedLyricLine),
    ) {
        self.change_selected_lyrics(|lyrics| with_changed_line(lyrics, line_index, change), cx);
    }

    pub(crate) fn insert_line_below(
        &mut self,
        line_index: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(line_index) = self.line_index_after_closing_edit(line_index, cx) else {
            return;
        };
        self.change_selected_lyrics(|lyrics| with_line_inserted_below(lyrics, line_index), cx);
        self.begin_lyric_line_edit(line_index + 1, LyricLineField::Text, true, window, cx);
    }

    pub(crate) fn delete_line(&mut self, line_index: usize, cx: &mut Context<Self>) {
        let Some(line_index) = self.line_index_after_closing_edit(line_index, cx) else {
            return;
        };
        self.change_selected_lyrics(
            |lyrics| {
                let mut changed = lyrics.clone();
                if line_index < changed.lines.len() {
                    changed.lines.remove(line_index);
                    recompute_inferred_line_endings(&mut changed.lines);
                }
                changed
            },
            cx,
        );
        let line_count = self
            .selected_lyrics()
            .map_or(0, |lyrics| lyrics.lines.len());
        self.selected_line_index = line_count
            .checked_sub(1)
            .map(|last_line| line_index.min(last_line));
    }

    pub(crate) fn delete_selected_line(&mut self, cx: &mut Context<Self>) {
        if let Some(line_index) = self.selected_line_index {
            self.delete_line(line_index, cx);
        }
    }
}

pub(crate) fn timestamp_label(milliseconds: u64) -> String {
    format_lrc_timestamp(milliseconds)
        .trim_matches(['[', ']'])
        .to_string()
}

pub(super) fn with_changed_line(
    lyrics: &SyncedLyrics,
    line_index: usize,
    change: impl FnOnce(&mut SyncedLyricLine),
) -> SyncedLyrics {
    let mut changed = lyrics.clone();
    if let Some(line) = changed.lines.get_mut(line_index) {
        let previous_start = line.start_milliseconds;
        change(line);
        if line.start_milliseconds != previous_start {
            recompute_inferred_line_endings(&mut changed.lines);
        }
    }
    changed
}

fn with_line_inserted_below(lyrics: &SyncedLyrics, line_index: usize) -> SyncedLyrics {
    let mut changed = lyrics.clone();
    let Some(current) = lyrics.lines.get(line_index) else {
        return changed;
    };
    let next_start = lyrics
        .lines
        .get(line_index + 1)
        .map(|line| line.start_milliseconds)
        .filter(|next_start| *next_start > current.start_milliseconds);
    let start_milliseconds = next_start.map_or(current.start_milliseconds + 1000, |next_start| {
        current.start_milliseconds + (next_start - current.start_milliseconds) / 2
    });
    changed.lines.insert(
        line_index + 1,
        SyncedLyricLine {
            id: Uuid::new_v4(),
            start_milliseconds,
            end_milliseconds: next_start,
            text: String::new(),
        },
    );
    recompute_inferred_line_endings(&mut changed.lines);
    changed
}
