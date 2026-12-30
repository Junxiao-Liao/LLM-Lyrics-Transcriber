use crate::application::LyricsTranscriberApp;
use crate::notifications::{NotificationAction, NotificationKind};
use crate::songs::song_import::canonical_path;
use crate::songs::song_title;
use gpui::Context;
use lyrics_core::song_queue::{GenerationTranscriptBlock, SongQueueItem, SongQueueStatus};
use uuid::Uuid;

struct RemovedSong {
    position: usize,
    song: SongQueueItem,
    transcript: Option<Vec<GenerationTranscriptBlock>>,
    selected_for_export: bool,
    export_failed: bool,
}

pub(crate) struct RemovedSongs {
    songs: Vec<RemovedSong>,
    selected_song_id: Option<Uuid>,
}

impl LyricsTranscriberApp {
    pub(crate) fn remove_song(&mut self, song_id: Uuid, cx: &mut Context<Self>) {
        self.remove_songs(&[song_id], cx);
    }

    pub(crate) fn remove_all_songs(&mut self, cx: &mut Context<Self>) {
        let song_ids = self.songs.iter().map(|song| song.id).collect::<Vec<_>>();
        self.remove_songs(&song_ids, cx);
    }

    fn remove_songs(&mut self, song_ids: &[Uuid], cx: &mut Context<Self>) {
        self.commit_lyric_line_edit(cx);
        self.stop_work_on_songs(song_ids, cx);
        let previously_selected = self.selected_song_id;
        let selected_position = previously_selected
            .and_then(|selected| self.songs.iter().position(|song| song.id == selected))
            .unwrap_or(0);
        let (removed, kept): (Vec<_>, Vec<_>) = std::mem::take(&mut self.songs)
            .into_iter()
            .enumerate()
            .partition(|(_, song)| song_ids.contains(&song.id));
        self.songs = kept.into_iter().map(|(_, song)| song).collect();
        let message = match removed.as_slice() {
            [] => return,
            [(_, song)] => self.text_with("song-removed", &[("title", &song_title(song))]),
            songs => self.text_with("songs-removed", &[("count", &songs.len().to_string())]),
        };
        let removed = RemovedSongs {
            songs: removed
                .into_iter()
                .map(|(position, song)| self.detach_removed_song(position, song))
                .collect(),
            selected_song_id: previously_selected,
        };
        self.stop_playback_of_missing_song();
        if self.selected_song().is_none() {
            self.selected_song_id = None;
            self.selected_line_index = None;
            let replacement = self
                .songs
                .get(selected_position.min(self.songs.len().saturating_sub(1)))
                .map(|song| song.id);
            match replacement {
                Some(song_id) => self.select_song(song_id, cx),
                None => {
                    self.open_side_panel = None;
                    self.open_menu = None;
                }
            }
        }
        let notification_id = self.notify_user_with_action(
            NotificationKind::Info,
            message,
            Some(NotificationAction::RestoreRemovedSongs),
            cx,
        );
        self.removed_songs.insert(notification_id, removed);
    }

    fn detach_removed_song(&mut self, position: usize, song: SongQueueItem) -> RemovedSong {
        self.generation_started_at.remove(&song.id);
        RemovedSong {
            position,
            transcript: self.generation_transcripts.remove(&song.id),
            selected_for_export: self.export_selected_song_ids.remove(&song.id),
            export_failed: self.failed_export_song_ids.remove(&song.id),
            song: SongQueueItem {
                status: status_after_interruption(&song),
                ..song
            },
        }
    }

    pub(crate) fn restore_removed_songs(&mut self, notification_id: u64, cx: &mut Context<Self>) {
        let Some(removed) = self.removed_songs.remove(&notification_id) else {
            return;
        };
        let mut already_listed_count = 0;
        for removed_song in removed.songs {
            let song_id = removed_song.song.id;
            let source_path = canonical_path(&removed_song.song.source_path);
            let same_file = self
                .songs
                .iter()
                .find(|song| canonical_path(&song.source_path) == source_path)
                .map(|song| (song.id, self.song_can_be_replaced(song)));
            match same_file {
                Some((_, false)) => {
                    already_listed_count += 1;
                    continue;
                }
                Some((listed_song_id, true)) => {
                    self.songs.retain(|song| song.id != listed_song_id);
                    self.export_selected_song_ids.remove(&listed_song_id);
                    if self.selected_song_id == Some(listed_song_id) {
                        self.selected_song_id = None;
                    }
                }
                None => {}
            }
            if let Some(transcript) = removed_song.transcript {
                self.generation_transcripts.insert(song_id, transcript);
            }
            if removed_song.selected_for_export {
                self.export_selected_song_ids.insert(song_id);
            }
            if removed_song.export_failed {
                self.failed_export_song_ids.insert(song_id);
            }
            self.songs.insert(
                removed_song.position.min(self.songs.len()),
                removed_song.song,
            );
        }
        let song_to_select = removed
            .selected_song_id
            .filter(|song_id| self.song(*song_id).is_some())
            .or_else(|| self.songs.first().map(|song| song.id))
            .filter(|_| removed.selected_song_id.is_some() || self.selected_song_id.is_none());
        if let Some(song_id) = song_to_select {
            self.select_song(song_id, cx);
        }
        self.report_skipped_files(0, already_listed_count, cx);
        cx.notify();
    }

    fn song_can_be_replaced(&self, song: &SongQueueItem) -> bool {
        song.generated_lyrics.is_none() && !self.song_is_in_running_batch(song.id)
    }
}

fn status_after_interruption(song: &SongQueueItem) -> SongQueueStatus {
    match song.status {
        SongQueueStatus::Queued => SongQueueStatus::Queued,
        SongQueueStatus::RefiningLyrics | SongQueueStatus::Exporting => {
            SongQueueStatus::ReadyForReview
        }
        ref status if status.is_active() => SongQueueStatus::Cancelled,
        ref status => status.clone(),
    }
}
