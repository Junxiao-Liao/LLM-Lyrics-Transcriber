mod player_view;

use crate::application::LyricsTranscriberApp;
use gpui::Context;
use lyrics_audio::audio_playback::PlaybackEvent;
use lyrics_core::synced_lyrics::SyncedLyrics;
use std::sync::atomic::Ordering;
use uuid::Uuid;

const MAXIMUM_VOLUME: f32 = 1.5;

impl LyricsTranscriberApp {
    pub(crate) fn handle_playback_event(&mut self, event: PlaybackEvent, cx: &mut Context<Self>) {
        match event {
            PlaybackEvent::Loaded { .. } => {
                self.playback_error = None;
                self.playback_position_milliseconds = 0;
            }
            PlaybackEvent::Position { milliseconds } => {
                self.playback_position_milliseconds = milliseconds;
                self.scroll_playing_line_into_view();
            }
            PlaybackEvent::Ended => self.playback_position_milliseconds = 0,
            PlaybackEvent::Error(error) => {
                self.log_runtime_error(format!("audio playback failed: {error}"), cx);
                self.playback_error = Some(error);
            }
        }
        cx.notify();
    }

    pub(crate) fn load_song_for_playback(&mut self, song_id: Uuid) {
        if self.playback_song_id == Some(song_id) {
            return;
        }
        if let Some(source_path) = self.song(song_id).map(|song| song.source_path.clone()) {
            self.playback.load(source_path);
            self.playback_song_id = Some(song_id);
            self.playback_position_milliseconds = 0;
            self.playback_error = None;
        }
    }

    pub(crate) fn stop_playback_of_missing_song(&mut self) {
        if self
            .playback_song_id
            .is_some_and(|song_id| self.song(song_id).is_none())
        {
            self.playback.stop();
            self.playback_song_id = None;
            self.playback_position_milliseconds = 0;
        }
    }

    pub(crate) fn is_playing(&self) -> bool {
        self.playback.is_playing.load(Ordering::Relaxed)
    }

    pub(crate) fn toggle_playback(&mut self, cx: &mut Context<Self>) {
        if self.selected_song_id.is_none() {
            return;
        }
        if self.is_playing() {
            self.playback.pause();
        } else {
            self.playback.play();
        }
        cx.notify();
    }

    pub(crate) fn return_playback_to_start(&mut self, cx: &mut Context<Self>) {
        self.seek_playback_to_milliseconds(0, cx);
    }

    pub(crate) fn playback_duration_milliseconds(&self) -> u64 {
        self.selected_song()
            .and_then(|song| song.metadata.duration_milliseconds)
            .unwrap_or_else(|| self.playback.duration_milliseconds.load(Ordering::Relaxed))
    }

    pub(crate) fn seek_playback_to_fraction(&mut self, fraction: f32, cx: &mut Context<Self>) {
        let duration = self.playback_duration_milliseconds();
        self.seek_playback_to_milliseconds((duration as f64 * fraction as f64).round() as u64, cx);
    }

    pub(crate) fn seek_playback_to_milliseconds(
        &mut self,
        position_milliseconds: u64,
        cx: &mut Context<Self>,
    ) {
        self.playback_position_milliseconds = position_milliseconds;
        self.playback.seek(position_milliseconds);
        cx.notify();
    }

    pub(crate) fn seek_playback_by_milliseconds(
        &mut self,
        offset_milliseconds: i64,
        cx: &mut Context<Self>,
    ) {
        let position = self
            .playback_position_milliseconds
            .saturating_add_signed(offset_milliseconds)
            .min(self.playback_duration_milliseconds());
        self.seek_playback_to_milliseconds(position, cx);
    }

    pub(crate) fn adjust_playback_volume(&mut self, offset: f32, cx: &mut Context<Self>) {
        self.set_playback_volume(self.playback_volume + offset, cx);
        self.persist_settings(cx);
    }

    pub(crate) fn set_playback_volume(&mut self, volume: f32, cx: &mut Context<Self>) {
        self.playback_volume = volume.clamp(0.0, MAXIMUM_VOLUME);
        if self.playback_volume > 0.0 {
            self.playback_volume_before_mute = self.playback_volume;
        }
        self.playback.set_volume(self.playback_volume);
        self.settings.playback_volume = self.playback_volume;
        cx.notify();
    }

    pub(crate) fn toggle_playback_mute(&mut self, cx: &mut Context<Self>) {
        let volume = if self.playback_volume > 0.0 {
            0.0
        } else {
            self.playback_volume_before_mute.max(0.05)
        };
        self.set_playback_volume(volume, cx);
        self.persist_settings(cx);
    }

    fn scroll_playing_line_into_view(&mut self) {
        if !self.follow_playing_line
            || !self.is_playing()
            || self.lyric_line_edit.is_some()
            || self.timestamp_drag.is_some()
        {
            return;
        }
        let playing_line = self
            .selected_song()
            .filter(|song| self.playback_song_id == Some(song.id))
            .and_then(|song| song.editable_lyrics())
            .and_then(|lyrics| line_at_position(&lyrics, self.playback_position_milliseconds));
        if playing_line != self.last_followed_line {
            self.last_followed_line = playing_line;
            if let Some(line_index) = playing_line {
                self.scroll_to_lyric_line(line_index);
            }
        }
    }
}

pub(crate) fn line_at_position(lyrics: &SyncedLyrics, position_milliseconds: u64) -> Option<usize> {
    lyrics
        .lines
        .iter()
        .enumerate()
        .rev()
        .find(|(_, line)| line.start_milliseconds <= position_milliseconds)
        .filter(|(_, line)| {
            line.end_milliseconds
                .is_none_or(|end| position_milliseconds < end)
        })
        .map(|(index, _)| index)
}

pub(crate) fn format_duration(milliseconds: u64) -> String {
    let total_seconds = milliseconds / 1000;
    format!("{}:{:02}", total_seconds / 60, total_seconds % 60)
}
