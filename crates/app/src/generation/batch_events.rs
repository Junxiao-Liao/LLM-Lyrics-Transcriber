use super::transcript::append_transcript_chunk;
use super::BatchKind;
use crate::application::LyricsTranscriberApp;
use crate::notifications::{NotificationAction, NotificationKind};
use gpui::Context;
use lyrics_core::song_queue::{GenerationTranscriptBlock, SongQueueStatus};
use lyrics_core::synced_lyrics::SyncedLyrics;
use lyrics_runtime::batch::BatchEvent;
use std::path::PathBuf;
use std::time::Instant;
use uuid::Uuid;

const STICK_TO_BOTTOM_DISTANCE: f32 = 80.0;

impl LyricsTranscriberApp {
    pub(crate) fn handle_batch_event(&mut self, event: BatchEvent, cx: &mut Context<Self>) {
        match event {
            BatchEvent::JobStatus {
                song_id,
                status,
                message,
            } => self.update_song_status(song_id, status, &message, cx),
            BatchEvent::GenerationTranscriptChunk {
                song_id,
                clip_index,
                kind,
                reasoning_summary,
                chunk,
            } => {
                if self.song(song_id).is_some() {
                    append_transcript_chunk(
                        self.generation_transcripts.entry(song_id).or_default(),
                        GenerationTranscriptBlock {
                            clip_index,
                            kind,
                            reasoning_summary,
                            text: chunk,
                        },
                    );
                    self.thinking_scroll_handle.scroll_to_bottom();
                }
            }
            BatchEvent::PartialLyricsDelta { song_id, chunk } => {
                self.keep_live_lyrics_at_bottom(song_id);
                if let Some(song) = self.song_mut(song_id) {
                    song.partial_streamed_lyrics.push_str(&chunk);
                }
            }
            BatchEvent::PartialLyricsSnapshot { song_id, text } => {
                self.keep_live_lyrics_at_bottom(song_id);
                if let Some(song) = self.song_mut(song_id) {
                    song.partial_streamed_lyrics = text;
                }
            }
            BatchEvent::GenerationDiagnosticsUpdated {
                song_id,
                diagnostics,
            } => {
                if let Some(song) = self.song_mut(song_id) {
                    song.generation_diagnostics = Some(diagnostics);
                }
            }
            BatchEvent::TranscriptionFinished { song_id, lyrics } => {
                self.accept_generated_lyrics(song_id, lyrics)
            }
            BatchEvent::ExportFinished { song_id, result } => {
                if let Some(song) = self.song_mut(song_id) {
                    song.last_embedded_path = result.embedded_audio_path;
                    song.last_lrc_path = result.lrc_path;
                }
                self.export_selected_song_ids.remove(&song_id);
            }
            BatchEvent::BatchFinished { .. } => self.finish_batch(cx),
        }
        cx.notify();
    }

    fn update_song_status(
        &mut self,
        song_id: Uuid,
        status: SongQueueStatus,
        message: &str,
        cx: &mut Context<Self>,
    ) {
        if status.is_actively_generating() {
            self.generation_started_at
                .entry(song_id)
                .or_insert_with(Instant::now);
        } else {
            self.generation_started_at.remove(&song_id);
        }
        let failed = matches!(status, SongQueueStatus::Failed(_));
        let Some(song) = self.song_mut(song_id) else {
            return;
        };
        song.status = status;
        let file_name = song.file_name.clone();
        if failed {
            if matches!(self.running_batch, Some((BatchKind::Export, _))) {
                self.failed_export_song_ids.insert(song_id);
            }
            self.log_runtime_error(format!("batch job failed: {file_name}: {message}"), cx);
        }
        if self.selected_song_id == Some(song_id) {
            self.sync_reference_lyrics_text(cx);
        }
    }

    fn accept_generated_lyrics(&mut self, song_id: Uuid, lyrics: SyncedLyrics) {
        if let Some(song) = self.song_mut(song_id) {
            song.replace_lyrics_with_undo(lyrics);
            self.export_selected_song_ids.insert(song_id);
        }
        if self.selected_song_id == Some(song_id) {
            self.lyrics_scroll_handle
                .set_offset(gpui::point(gpui::px(0.0), gpui::px(0.0)));
        }
    }

    fn keep_live_lyrics_at_bottom(&self, song_id: Uuid) {
        if self.selected_song_id == Some(song_id) && self.live_lyrics_are_at_bottom() {
            self.lyrics_scroll_handle.scroll_to_bottom();
        }
    }

    pub(crate) fn live_lyrics_are_at_bottom(&self) -> bool {
        let handle = &self.lyrics_scroll_handle;
        f32::from(handle.max_offset().y + handle.offset().y) < STICK_TO_BOTTOM_DISTANCE
    }

    fn finish_batch(&mut self, cx: &mut Context<Self>) {
        self.generation_started_at.clear();
        self.batch_is_stopping = false;
        let Some((BatchKind::Export, song_ids)) = self.running_batch.take() else {
            return;
        };
        let exported_paths = song_ids
            .iter()
            .filter_map(|song_id| self.song(*song_id))
            .filter(|song| song.status == SongQueueStatus::Exported)
            .filter_map(|song| {
                song.last_embedded_path
                    .as_ref()
                    .or(song.last_lrc_path.as_ref())
                    .and_then(|path| path.parent().map(PathBuf::from))
            })
            .collect::<Vec<_>>();
        let failed_count = song_ids
            .iter()
            .filter(|song_id| self.failed_export_song_ids.contains(song_id))
            .count();
        if let Some(folder) = exported_paths.first().cloned() {
            self.open_side_panel = None;
            self.notify_user_with_action(
                NotificationKind::Success,
                self.text_with(
                    "songs-exported",
                    &[("count", &exported_paths.len().to_string())],
                ),
                Some(NotificationAction::OpenFolder(folder)),
                cx,
            );
        }
        if failed_count > 0 {
            self.notify_user(
                NotificationKind::Error,
                self.text_with(
                    "songs-not-exported",
                    &[("count", &failed_count.to_string())],
                ),
                cx,
            );
        }
    }
}
