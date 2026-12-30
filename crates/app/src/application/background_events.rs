use super::LyricsTranscriberApp;
use crate::songs::AudioPathScan;
use gpui::Context;
use lyrics_core::api_provider::AudioModelDescriptor;
use lyrics_core::synced_lyrics::SyncedLyrics;
use lyrics_runtime::model_testing::ConnectionTestResult;
use lyrics_runtime::updater::{AvailableUpdate, VerifiedUpdateDownload};
use std::path::PathBuf;
use std::sync::atomic::AtomicBool;
use std::sync::Arc;
use uuid::Uuid;

pub(crate) enum BackgroundEvent {
    SongScanFinished(AudioPathScan),
    StoragePathOpenFinished {
        path: PathBuf,
        result: Result<(), String>,
    },
    ModelDiscoveryFinished {
        request_number: u64,
        result: Result<Vec<AudioModelDescriptor>, String>,
    },
    ConnectionTestFinished {
        request_number: u64,
        result: Result<ConnectionTestResult, String>,
    },
    RefinementStreamChunk {
        song_id: Uuid,
        generation: u64,
        cancellation: Arc<AtomicBool>,
        chunk: String,
    },
    RefinementFinished {
        song_id: Uuid,
        generation: u64,
        cancellation: Arc<AtomicBool>,
        result: Result<SyncedLyrics, String>,
    },
    BatchTimerTick,
    UpdateCheckFinished {
        result: Result<Option<AvailableUpdate>, String>,
        manual: bool,
    },
    UpdateDownloadProgress {
        downloaded_bytes: u64,
        total_bytes: u64,
    },
    UpdateDownloadFinished {
        result: Result<VerifiedUpdateDownload, String>,
    },
    CacheCleared {
        result: Result<(), String>,
    },
}

impl LyricsTranscriberApp {
    pub(super) fn handle_background_event(
        &mut self,
        event: BackgroundEvent,
        cx: &mut Context<Self>,
    ) {
        match event {
            BackgroundEvent::SongScanFinished(scan) => self.finish_song_scan(scan, cx),
            BackgroundEvent::StoragePathOpenFinished { path, result } => {
                self.finish_opening_storage_path(path, result, cx)
            }
            BackgroundEvent::ModelDiscoveryFinished {
                request_number,
                result,
            } => self.finish_model_discovery(request_number, result, cx),
            BackgroundEvent::ConnectionTestFinished {
                request_number,
                result,
            } => self.finish_connection_test(request_number, result, cx),
            BackgroundEvent::RefinementStreamChunk {
                song_id,
                generation,
                cancellation,
                chunk,
            } => self.append_refinement_output(song_id, generation, &cancellation, &chunk),
            BackgroundEvent::RefinementFinished {
                song_id,
                generation,
                cancellation,
                result,
            } => self.finish_refinement(song_id, generation, &cancellation, result, cx),
            BackgroundEvent::UpdateCheckFinished { result, manual } => {
                self.finish_update_check(result, manual, cx)
            }
            BackgroundEvent::UpdateDownloadProgress {
                downloaded_bytes,
                total_bytes,
            } => self.update_download_progress = Some((downloaded_bytes, total_bytes)),
            BackgroundEvent::UpdateDownloadFinished { result } => {
                self.finish_update_download(result, cx)
            }
            BackgroundEvent::CacheCleared { result } => self.finish_clearing_cache(result, cx),
            BackgroundEvent::BatchTimerTick => {}
        }
        cx.notify();
    }
}
