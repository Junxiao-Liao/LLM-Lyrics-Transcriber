mod refinement_panel;

use crate::application::{BackgroundEvent, LyricsTranscriberApp};
use gpui::Context;
use lyrics_audio::audio_preparation::prepare_audio_for_upload;
use lyrics_core::api_provider::ApiProviderProfile;
use lyrics_core::refinement::{LyricRefinementTurn, RefinementRole};
use lyrics_core::song_queue::{SongQueueItem, SongQueueStatus};
use lyrics_core::synced_lyrics::{count_lyric_changes, SyncedLyrics};
use lyrics_runtime::api_keys::ResolvedApiKey;
use lyrics_runtime::audio_api::{refine_audio_lyrics, LyricRefinementRequest, StreamEvent};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};
use uuid::Uuid;

const STREAM_CHUNK_TARGET_BYTES: usize = 256;
const STREAM_CHUNK_INTERVAL: Duration = Duration::from_millis(40);

struct RefinementJob {
    song: SongQueueItem,
    current_lyrics: SyncedLyrics,
    request: String,
    profile: ApiProviderProfile,
    api_key: Option<ResolvedApiKey>,
    temporary_audio_directory: PathBuf,
    generation: u64,
    cancellation: Arc<AtomicBool>,
    events: async_channel::Sender<BackgroundEvent>,
}

impl LyricsTranscriberApp {
    pub(crate) fn active_model_can_refine(&self) -> bool {
        self.active_profile()
            .is_some_and(|profile| profile.preset.supports_follow_up_refinement())
    }

    pub(crate) fn start_refinement(&mut self, cx: &mut Context<Self>) {
        self.commit_lyric_line_edit(cx);
        let request = self
            .text_inputs
            .refinement_request
            .read(cx)
            .content()
            .trim()
            .to_string();
        if request.is_empty()
            || self.work_is_running()
            || !self.active_model_can_refine()
            || !self.model_connection_is_ready()
        {
            return;
        }
        let Some((profile, song, current_lyrics)) = self.active_profile().and_then(|profile| {
            let song = self.selected_song()?.clone();
            let lyrics = song.editable_lyrics()?;
            Some((profile, song, lyrics))
        }) else {
            return;
        };
        let song_id = song.id;
        self.refinement_generation += 1;
        let cancellation = Arc::new(AtomicBool::new(false));
        let job = RefinementJob {
            song,
            current_lyrics,
            request: request.clone(),
            api_key: self.resolved_api_key(&profile),
            profile,
            temporary_audio_directory: self.paths.temp_audio_dir.clone(),
            generation: self.refinement_generation,
            cancellation: cancellation.clone(),
            events: self.background_event_sender.clone(),
        };
        self.refinement_cancelled = Some(cancellation);
        self.refining_song_id = Some(song_id);
        self.refinement_error = None;
        self.tap_to_sync_active = false;
        if let Some(song) = self.song_mut(song_id) {
            song.status = SongQueueStatus::RefiningLyrics;
            song.refinement_streamed_output.clear();
            song.refinement_history.push(LyricRefinementTurn {
                role: RefinementRole::User,
                message: request,
            });
        }
        self.text_inputs
            .refinement_request
            .update(cx, |input, _| input.set_content(""));
        std::thread::spawn(move || run_refinement(job));
        cx.notify();
    }

    pub(crate) fn cancel_refinement(&mut self, cx: &mut Context<Self>) {
        let Some(song_id) = self.refining_song_id.take() else {
            return;
        };
        self.refinement_generation += 1;
        if let Some(cancellation) = self.refinement_cancelled.take() {
            cancellation.store(true, Ordering::Relaxed);
        }
        self.return_refinement_request(song_id, cx);
        cx.notify();
    }

    fn return_refinement_request(&mut self, song_id: Uuid, cx: &mut Context<Self>) {
        let request = self.song_mut(song_id).and_then(|song| {
            song.status = SongQueueStatus::ReadyForReview;
            song.refinement_history
                .pop_if(|turn| turn.role == RefinementRole::User)
                .map(|turn| turn.message)
        });
        if let Some(request) = request {
            self.text_inputs
                .refinement_request
                .update(cx, |input, _| input.set_content(&request));
        }
    }

    fn refinement_is_current(&self, generation: u64, cancellation: &AtomicBool) -> bool {
        generation == self.refinement_generation && !cancellation.load(Ordering::Relaxed)
    }

    pub(crate) fn append_refinement_output(
        &mut self,
        song_id: Uuid,
        generation: u64,
        cancellation: &AtomicBool,
        chunk: &str,
    ) {
        if self.refinement_is_current(generation, cancellation) {
            if let Some(song) = self.song_mut(song_id) {
                song.refinement_streamed_output.push_str(chunk);
                self.refinement_scroll_handle.scroll_to_bottom();
            }
        }
    }

    pub(crate) fn finish_refinement(
        &mut self,
        song_id: Uuid,
        generation: u64,
        cancellation: &AtomicBool,
        result: Result<SyncedLyrics, String>,
        cx: &mut Context<Self>,
    ) {
        if !self.refinement_is_current(generation, cancellation) {
            return;
        }
        self.refining_song_id = None;
        self.refinement_cancelled = None;
        match result {
            Ok(lyrics) => self.apply_refinement(song_id, lyrics),
            Err(error) => {
                self.return_refinement_request(song_id, cx);
                self.log_runtime_error(format!("lyric refinement failed: {error}"), cx);
                self.refinement_error = Some((song_id, error));
            }
        }
    }

    fn apply_refinement(&mut self, song_id: Uuid, lyrics: SyncedLyrics) {
        let changes = self
            .song(song_id)
            .and_then(|song| song.editable_lyrics())
            .map(|existing| count_lyric_changes(&existing, &lyrics))
            .unwrap_or_default();
        if changes.affected_line_count() + changes.shifted_timestamps == 0 {
            let message = self.text("refinement-unchanged").to_string();
            if let Some(song) = self.song_mut(song_id) {
                song.status = SongQueueStatus::ReadyForReview;
                song.refinement_streamed_output.clear();
                song.refinement_history.push(LyricRefinementTurn {
                    role: RefinementRole::Assistant,
                    message,
                });
            }
            return;
        }
        let summary = [
            ("lines-changed", changes.affected_line_count()),
            ("times-moved", changes.shifted_timestamps),
        ]
        .into_iter()
        .filter(|(_, count)| *count > 0)
        .map(|(key, count)| self.counted_text(key, count))
        .collect::<Vec<_>>()
        .join(" · ");
        if let Some(song) = self.song_mut(song_id) {
            song.apply_refined_lyrics(lyrics, summary);
            song.refinement_streamed_output.clear();
        }
        self.export_selected_song_ids.insert(song_id);
    }
}

fn run_refinement(job: RefinementJob) {
    let result = prepare_audio_for_upload(
        &job.song.source_path,
        job.profile.protocol,
        &job.temporary_audio_directory,
    )
    .map_err(|error| format!("{error:#}"))
    .and_then(|prepared_audio| {
        let mut buffered_chunk = String::new();
        let mut last_sent = Instant::now();
        let mut receive_stream_event = |event: StreamEvent<'_>| {
            let StreamEvent::PartialLyricsDelta(chunk) = event else {
                return;
            };
            buffered_chunk.push_str(chunk);
            if buffered_chunk.len() >= STREAM_CHUNK_TARGET_BYTES
                || buffered_chunk.contains('\n')
                || last_sent.elapsed() >= STREAM_CHUNK_INTERVAL
            {
                last_sent = Instant::now();
                send_refinement_chunk(&job, std::mem::take(&mut buffered_chunk));
            }
        };
        let result = refine_audio_lyrics(
            &job.profile,
            job.api_key.as_ref(),
            LyricRefinementRequest {
                prepared_audio: &prepared_audio,
                current_lyrics: &job.current_lyrics,
                critique: &job.request,
                refinement_history: &job.song.refinement_history,
                generation_hints: Some(&job.song.generation_hints),
                metadata: Some(&job.song.metadata),
            },
            Some(job.cancellation.as_ref()),
            Some(&mut receive_stream_event),
        )
        .map_err(|error| format!("{error:#}"));
        send_refinement_chunk(&job, buffered_chunk);
        result
    });
    let _ = job
        .events
        .send_blocking(BackgroundEvent::RefinementFinished {
            song_id: job.song.id,
            generation: job.generation,
            cancellation: job.cancellation.clone(),
            result,
        });
}

fn send_refinement_chunk(job: &RefinementJob, chunk: String) {
    if !chunk.is_empty() {
        let _ = job
            .events
            .send_blocking(BackgroundEvent::RefinementStreamChunk {
                song_id: job.song.id,
                generation: job.generation,
                cancellation: job.cancellation.clone(),
                chunk,
            });
    }
}
