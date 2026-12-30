use crate::application::{BackgroundEvent, LyricsTranscriberApp};
use crate::notifications::NotificationKind;
use gpui::Context;
use lyrics_audio::audio_inspection::inspect_audio;
use lyrics_core::song_metadata::{is_supported_audio_path, SongMetadata};
use lyrics_core::song_queue::SongQueueItem;
use std::collections::HashSet;
use std::path::{Path, PathBuf};

pub(crate) struct AudioPathScan {
    items: Vec<SongQueueItem>,
    unsupported_count: usize,
    duplicate_count: usize,
}

impl LyricsTranscriberApp {
    pub(crate) fn add_song_paths(&mut self, paths: Vec<PathBuf>, cx: &mut Context<Self>) {
        let existing = self.canonical_song_paths();
        let sender = self.background_event_sender.clone();
        self.running_song_scans += 1;
        std::thread::spawn(move || {
            let _ = sender.send_blocking(BackgroundEvent::SongScanFinished(scan_audio_paths(
                paths, existing,
            )));
        });
        cx.notify();
    }

    fn canonical_song_paths(&self) -> HashSet<PathBuf> {
        self.songs
            .iter()
            .map(|song| canonical_path(&song.source_path))
            .collect()
    }

    pub(crate) fn finish_song_scan(&mut self, scan: AudioPathScan, cx: &mut Context<Self>) {
        self.running_song_scans = self.running_song_scans.saturating_sub(1);
        let mut seen_paths = self.canonical_song_paths();
        let (new_songs, repeated_songs): (Vec<_>, Vec<_>) = scan
            .items
            .into_iter()
            .partition(|song| seen_paths.insert(canonical_path(&song.source_path)));
        self.export_selected_song_ids.extend(
            new_songs
                .iter()
                .filter(|song| song.editable_lyrics().is_some())
                .map(|song| song.id),
        );
        let first_new_song = new_songs.first().map(|song| song.id);
        self.songs.extend(new_songs);
        if let Some(song_id) = first_new_song.filter(|_| self.selected_song_id.is_none()) {
            self.select_song(song_id, cx);
        }
        self.report_skipped_files(
            scan.unsupported_count,
            scan.duplicate_count + repeated_songs.len(),
            cx,
        );
    }

    fn report_skipped_files(
        &mut self,
        unsupported_count: usize,
        duplicate_count: usize,
        cx: &mut Context<Self>,
    ) {
        let message = [
            (unsupported_count, "unsupported-files-skipped"),
            (duplicate_count, "duplicate-files-skipped"),
        ]
        .into_iter()
        .filter(|(count, _)| *count > 0)
        .map(|(count, key)| self.text_with(key, &[("count", &count.to_string())]))
        .collect::<Vec<_>>()
        .join(" · ");
        if !message.is_empty() {
            self.notify_user(NotificationKind::Warning, message, cx);
        }
    }

    pub(crate) fn open_file_picker(&mut self, cx: &mut Context<Self>) {
        let dialog = rfd::AsyncFileDialog::new()
            .add_filter(
                self.text("audio-file-filter"),
                &[
                    "mp3", "flac", "m4a", "mp4", "ogg", "opus", "wav", "aiff", "aif",
                ],
            )
            .pick_files();
        cx.spawn(async move |this, cx| {
            if let Some(files) = dialog.await {
                let paths = files.iter().map(|file| file.path().to_path_buf()).collect();
                let _ = this.update(cx, |app, cx| app.add_song_paths(paths, cx));
            }
        })
        .detach();
    }

    pub(crate) fn open_folder_picker(&mut self, cx: &mut Context<Self>) {
        let dialog = rfd::AsyncFileDialog::new().pick_folder();
        cx.spawn(async move |this, cx| {
            if let Some(folder) = dialog.await {
                let paths = vec![folder.path().to_path_buf()];
                let _ = this.update(cx, |app, cx| app.add_song_paths(paths, cx));
            }
        })
        .detach();
    }
}

fn canonical_path(path: &Path) -> PathBuf {
    path.canonicalize().unwrap_or_else(|_| path.to_path_buf())
}

fn scan_audio_paths(paths: Vec<PathBuf>, existing: HashSet<PathBuf>) -> AudioPathScan {
    let mut visited_directories = HashSet::new();
    let mut files = files_below(paths, &mut visited_directories);
    files.sort();
    files.dedup();
    let (supported, unsupported): (Vec<_>, Vec<_>) = files
        .into_iter()
        .partition(|path| is_supported_audio_path(path));
    let supported_count = supported.len();
    let mut seen = existing;
    let items = supported
        .into_iter()
        .filter(|path| seen.insert(canonical_path(path)))
        .map(song_from_path)
        .collect::<Vec<_>>();
    AudioPathScan {
        unsupported_count: unsupported.len(),
        duplicate_count: supported_count - items.len(),
        items,
    }
}

fn song_from_path(path: PathBuf) -> SongQueueItem {
    match inspect_audio(&path) {
        Ok(inspection) => SongQueueItem {
            existing_embedded_lyrics: inspection.existing_embedded_lyrics,
            ..SongQueueItem::new(path, inspection.metadata)
        },
        Err(_) => {
            let metadata = SongMetadata::unknown_for_path(&path);
            SongQueueItem::new(path, metadata)
        }
    }
}

fn files_below(paths: Vec<PathBuf>, visited_directories: &mut HashSet<PathBuf>) -> Vec<PathBuf> {
    paths
        .into_iter()
        .flat_map(|path| {
            if path.is_dir() {
                if !visited_directories.insert(canonical_path(&path)) {
                    return Vec::new();
                }
                let children = std::fs::read_dir(&path)
                    .map(|entries| {
                        entries
                            .filter_map(|entry| entry.ok().map(|entry| entry.path()))
                            .collect()
                    })
                    .unwrap_or_default();
                files_below(children, visited_directories)
            } else if path.is_file() {
                vec![path]
            } else {
                Vec::new()
            }
        })
        .collect()
}
