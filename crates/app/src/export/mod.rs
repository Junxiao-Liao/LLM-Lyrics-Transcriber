mod export_panel;

use crate::application::LyricsTranscriberApp;
use crate::generation::BatchKind;
use crate::main_screen::SidePanel;
use crate::notifications::NotificationKind;
use gpui::Context;
use lyrics_core::output_file_naming::{
    output_file_name_pattern_is_valid, render_output_file_name, render_output_file_stem,
};
use lyrics_core::song_queue::{ExportPreferences, SongQueueItem, SongQueueStatus};
use uuid::Uuid;

impl LyricsTranscriberApp {
    pub(crate) fn song_can_be_exported(&self, song: &SongQueueItem) -> bool {
        let waits_outside_batch =
            song.status == SongQueueStatus::Queued && !self.song_is_in_running_batch(song.id);
        (waits_outside_batch || !song.status.is_active()) && song.editable_lyrics().is_some()
    }

    pub(crate) fn exportable_songs(&self) -> Vec<&SongQueueItem> {
        self.songs
            .iter()
            .filter(|song| self.song_can_be_exported(song))
            .collect()
    }

    pub(crate) fn songs_chosen_for_export(&self) -> Vec<&SongQueueItem> {
        self.exportable_songs()
            .into_iter()
            .filter(|song| self.export_selected_song_ids.contains(&song.id))
            .collect()
    }

    pub(crate) fn export_can_start(&self) -> bool {
        !self.work_is_running()
            && !self.export_folder_picker_open
            && !self.output_file_name_pattern_invalid
            && !self.songs_chosen_for_export().is_empty()
            && self
                .settings
                .export_preferences
                .validate_before_choosing_directory()
                .is_ok()
    }

    pub(crate) fn open_export_panel(&mut self, cx: &mut Context<Self>) {
        self.commit_lyric_line_edit(cx);
        if !self.exportable_songs().is_empty() {
            self.open_side_panel = Some(SidePanel::Export);
        }
        cx.notify();
    }

    pub(crate) fn open_export_or_start(&mut self, cx: &mut Context<Self>) {
        if self.open_side_panel == Some(SidePanel::Export) {
            self.start_export(cx);
        } else {
            self.open_export_panel(cx);
        }
    }

    pub(crate) fn toggle_song_export(&mut self, song_id: Uuid, cx: &mut Context<Self>) {
        if !self.export_selected_song_ids.remove(&song_id) {
            self.export_selected_song_ids.insert(song_id);
        }
        cx.notify();
    }

    pub(crate) fn toggle_all_song_exports(&mut self, cx: &mut Context<Self>) {
        let exportable = self
            .exportable_songs()
            .into_iter()
            .map(|song| song.id)
            .collect::<Vec<_>>();
        if self.songs_chosen_for_export().len() == exportable.len() {
            self.export_selected_song_ids.clear();
        } else {
            self.export_selected_song_ids.extend(exportable);
        }
        cx.notify();
    }

    pub(crate) fn change_export_preferences(
        &mut self,
        change: impl FnOnce(&mut ExportPreferences),
        cx: &mut Context<Self>,
    ) {
        change(&mut self.settings.export_preferences);
        self.persist_settings(cx);
        cx.notify();
    }

    pub(crate) fn save_typed_output_file_name_pattern(&mut self, cx: &mut Context<Self>) {
        let pattern = self
            .text_inputs
            .output_file_name_pattern
            .read(cx)
            .content()
            .trim()
            .to_string();
        self.output_file_name_pattern_invalid = !output_file_name_pattern_is_valid(&pattern);
        if !self.output_file_name_pattern_invalid {
            self.change_export_preferences(
                |preferences| preferences.output_file_name_pattern = pattern,
                cx,
            );
        }
        cx.notify();
    }

    pub(crate) fn sync_output_file_name_pattern_text(&mut self, cx: &mut Context<Self>) {
        let pattern = self
            .settings
            .export_preferences
            .output_file_name_pattern
            .clone();
        self.text_inputs
            .output_file_name_pattern
            .update(cx, |input, _| input.set_content(&pattern));
    }

    pub(crate) fn exported_file_name_preview(&self) -> Option<String> {
        let song = self
            .songs_chosen_for_export()
            .first()
            .copied()
            .or_else(|| self.exportable_songs().first().copied())?;
        let preferences = &self.settings.export_preferences;
        let pattern = &preferences.output_file_name_pattern;
        Some(if preferences.embed_into_audio {
            render_output_file_name(pattern, &song.metadata, &song.source_path)
        } else {
            format!(
                "{}.lrc",
                render_output_file_stem(pattern, &song.metadata, &song.source_path)
            )
        })
    }

    pub(crate) fn start_export(&mut self, cx: &mut Context<Self>) {
        self.commit_lyric_line_edit(cx);
        if !self.export_can_start() {
            return;
        }
        let song_ids = self
            .songs_chosen_for_export()
            .into_iter()
            .map(|song| song.id)
            .collect::<Vec<_>>();
        let preferences = self.settings.export_preferences.clone();
        if preferences.needs_output_directory() {
            self.choose_output_directory_then_export(song_ids, preferences, cx);
        } else {
            self.run_export(&song_ids, preferences, cx);
        }
    }

    fn choose_output_directory_then_export(
        &mut self,
        song_ids: Vec<Uuid>,
        preferences: ExportPreferences,
        cx: &mut Context<Self>,
    ) {
        let dialog = preferences
            .output_directory
            .as_deref()
            .filter(|directory| directory.is_dir())
            .into_iter()
            .fold(rfd::AsyncFileDialog::new(), |dialog, directory| {
                dialog.set_directory(directory)
            })
            .pick_folder();
        self.export_folder_picker_open = true;
        cx.spawn(async move |this, cx| {
            let folder = dialog.await;
            let _ = this.update(cx, |app, cx| {
                app.export_folder_picker_open = false;
                cx.notify();
                if let Some(folder) = folder {
                    let output_directory = Some(folder.path().to_path_buf());
                    app.change_export_preferences(
                        |preferences| preferences.output_directory = output_directory.clone(),
                        cx,
                    );
                    app.run_export(
                        &song_ids,
                        ExportPreferences {
                            output_directory,
                            ..preferences
                        },
                        cx,
                    );
                }
            });
        })
        .detach();
    }

    fn run_export(
        &mut self,
        chosen_song_ids: &[Uuid],
        preferences: ExportPreferences,
        cx: &mut Context<Self>,
    ) {
        self.commit_lyric_line_edit(cx);
        let songs = self
            .exportable_songs()
            .into_iter()
            .filter(|song| chosen_song_ids.contains(&song.id))
            .cloned()
            .collect::<Vec<_>>();
        if songs.is_empty() && !self.work_is_running() {
            return;
        }
        let song_ids = songs.iter().map(|song| song.id).collect::<Vec<_>>();
        let started = !self.work_is_running()
            && self
                .batch_runner
                .start_export(songs, preferences, self.batch_event_sender.clone());
        if started {
            for song_id in &song_ids {
                if self.failed_export_song_ids.remove(song_id) {
                    if let Some(song) = self.song_mut(*song_id) {
                        song.status = SongQueueStatus::ReadyForReview;
                    }
                }
            }
            self.running_batch = Some((BatchKind::Export, song_ids));
        } else {
            self.notify_user(
                NotificationKind::Warning,
                self.text("batch-already-running"),
                cx,
            );
        }
        cx.notify();
    }
}
