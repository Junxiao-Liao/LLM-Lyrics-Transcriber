mod batch_events;
mod generation_options;
mod options_panel;
mod problem;
mod transcript;

pub(crate) use problem::{export_problem_key, readable_failure_reason, FailureRemedy};
pub(crate) use transcript::{answer_text, reasoning_text};

use crate::application::{BackgroundEvent, LyricsTranscriberApp};
use crate::notifications::NotificationKind;
use gpui::Context;
use lyrics_core::song_queue::{SongQueueItem, SongQueueStatus};
use lyrics_core::synced_lyrics::{extract_lrc_payload, parse_lrc, SyncedLyrics};
use std::time::Duration;
use uuid::Uuid;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum BatchKind {
    Generation,
    Export,
}

impl LyricsTranscriberApp {
    pub(crate) fn song_awaits_generation(&self, song: &SongQueueItem) -> bool {
        match song.status {
            SongQueueStatus::Queued => song.editable_lyrics().is_none(),
            _ => false,
        }
    }

    pub(crate) fn song_can_be_generated_in_batch(&self, song: &SongQueueItem) -> bool {
        match song.status {
            SongQueueStatus::Queued | SongQueueStatus::Cancelled => true,
            SongQueueStatus::Failed(_) => !self.failed_export_song_ids.contains(&song.id),
            _ => false,
        }
    }

    pub(crate) fn songs_for_next_generation(&self) -> Vec<Uuid> {
        let some_songs_have_no_lyrics = self
            .songs
            .iter()
            .filter(|song| self.song_can_be_generated_in_batch(song))
            .any(|song| song.editable_lyrics().is_none());
        self.songs
            .iter()
            .filter(|song| self.song_can_be_generated_in_batch(song))
            .filter(|song| {
                !some_songs_have_no_lyrics
                    || !matches!(song.status, SongQueueStatus::Queued)
                    || song.editable_lyrics().is_none()
            })
            .map(|song| song.id)
            .collect()
    }

    pub(crate) fn start_batch_generation(&mut self, cx: &mut Context<Self>) {
        let song_ids = self.songs_for_next_generation();
        self.start_generation(&song_ids, cx);
    }

    pub(crate) fn start_generation(&mut self, song_ids: &[Uuid], cx: &mut Context<Self>) {
        self.commit_lyric_line_edit(cx);
        if song_ids.is_empty() || self.work_is_running() {
            return;
        }
        let Some(profile) = self
            .active_profile()
            .filter(|_| self.model_connection_is_ready())
        else {
            self.open_model_setup(cx);
            return;
        };
        let songs = self
            .songs
            .iter_mut()
            .filter(|song| song_ids.contains(&song.id))
            .map(|song| {
                song.status = SongQueueStatus::Queued;
                song.partial_streamed_lyrics.clear();
                song.refinement_streamed_output.clear();
                song.generation_diagnostics = None;
                song.clone()
            })
            .collect::<Vec<_>>();
        for song_id in song_ids {
            self.generation_transcripts.remove(song_id);
            self.generation_started_at.remove(song_id);
            self.failed_export_song_ids.remove(song_id);
        }
        self.tap_to_sync_active = false;
        self.selected_line_index = None;
        self.thinking_expanded = false;
        if self
            .selected_song_id
            .is_none_or(|selected| !song_ids.contains(&selected))
        {
            self.select_song(song_ids[0], cx);
        }
        self.sync_reference_lyrics_text(cx);
        let api_key = self.resolved_api_key(&profile);
        let started = self.batch_runner.start_generation(
            songs,
            profile,
            api_key,
            self.settings.max_concurrent_jobs,
            self.paths.temp_audio_dir.clone(),
            self.batch_event_sender.clone(),
        );
        if started {
            self.running_batch = Some((BatchKind::Generation, song_ids.to_vec()));
            self.send_ticks_while_batch_runs();
        }
        cx.notify();
    }

    fn send_ticks_while_batch_runs(&self) {
        let batch_runner = self.batch_runner.clone();
        let sender = self.background_event_sender.clone();
        std::thread::spawn(move || {
            while batch_runner.is_active() {
                std::thread::sleep(Duration::from_secs(1));
                if sender
                    .send_blocking(BackgroundEvent::BatchTimerTick)
                    .is_err()
                {
                    break;
                }
            }
        });
    }

    pub(crate) fn work_is_running(&self) -> bool {
        self.batch_runner.is_active()
            || self.running_batch.is_some()
            || self.refining_song_id.is_some()
    }

    pub(crate) fn song_is_in_running_batch(&self, song_id: Uuid) -> bool {
        self.running_batch
            .as_ref()
            .is_some_and(|(_, song_ids)| song_ids.contains(&song_id))
    }

    pub(crate) fn song_is_in_running_export(&self, song_id: Uuid) -> bool {
        matches!(self.running_batch, Some((BatchKind::Export, _)))
            && self.song_is_in_running_batch(song_id)
    }

    pub(crate) fn song_can_be_stopped(&self, song: &SongQueueItem) -> bool {
        song.status.is_active()
            && (self.song_is_in_running_batch(song.id) || self.refining_song_id == Some(song.id))
    }

    pub(crate) fn stop_running_work(&mut self, cx: &mut Context<Self>) {
        self.batch_runner.cancel_batch();
        self.batch_is_stopping = self.running_batch.is_some();
        self.cancel_refinement(cx);
        cx.notify();
    }

    pub(crate) fn stop_work_on_songs(&mut self, song_ids: &[Uuid], cx: &mut Context<Self>) {
        for song_id in song_ids {
            self.batch_runner.cancel_song(*song_id);
        }
        if self
            .refining_song_id
            .is_some_and(|song_id| song_ids.contains(&song_id))
        {
            self.cancel_refinement(cx);
        }
        cx.notify();
    }

    pub(crate) fn use_partial_lyrics(&mut self, song_id: Uuid, cx: &mut Context<Self>) {
        let Some(lyrics) = self.song(song_id).and_then(partial_lyrics) else {
            self.notify_user(
                NotificationKind::Warning,
                self.text("no-partial-lyrics"),
                cx,
            );
            return;
        };
        if let Some(song) = self.song_mut(song_id) {
            song.replace_lyrics_with_undo(lyrics);
            song.status = SongQueueStatus::ReadyForReview;
        }
        self.export_selected_song_ids.insert(song_id);
        cx.notify();
    }
}

pub(crate) fn partial_lyrics(song: &SongQueueItem) -> Option<SyncedLyrics> {
    extract_lrc_payload(&song.partial_streamed_lyrics)
        .and_then(|payload| parse_lrc(&payload).ok())
        .filter(|lyrics| !lyrics.lines.is_empty())
}
