use crate::application::LyricsTranscriberApp;
use crate::notifications::NotificationKind;
use gpui::Context;
use lyrics_core::song_queue::SongGenerationHints;
use std::path::PathBuf;
use uuid::Uuid;

impl LyricsTranscriberApp {
    pub(crate) fn generation_options_editable(&self) -> bool {
        self.selected_song()
            .is_some_and(|song| !song.status.is_actively_generating())
    }

    pub(crate) fn change_generation_options(
        &mut self,
        change: impl FnOnce(&mut SongGenerationHints),
        cx: &mut Context<Self>,
    ) {
        if self.generation_options_editable() {
            if let Some(song) = self.selected_song_mut() {
                change(&mut song.generation_hints);
            }
        }
        cx.notify();
    }

    pub(crate) fn use_generation_options_for_all_songs(&mut self, cx: &mut Context<Self>) {
        let Some(options) = self
            .selected_song()
            .map(|song| song.generation_hints.clone())
        else {
            return;
        };
        for song in self
            .songs
            .iter_mut()
            .filter(|song| !song.status.is_actively_generating())
        {
            song.generation_hints = SongGenerationHints {
                reference_lyrics: song.generation_hints.reference_lyrics.clone(),
                ..options.clone()
            };
        }
        self.notify_user(
            NotificationKind::Success,
            self.text("options-used-for-all"),
            cx,
        );
    }

    pub(crate) fn save_typed_reference_lyrics(&mut self, cx: &mut Context<Self>) {
        let typed = self.text_inputs.reference_lyrics.read(cx).content();
        self.change_generation_options(
            |options| {
                options.reference_lyrics = (!typed.trim().is_empty()).then_some(typed);
            },
            cx,
        );
    }

    pub(crate) fn sync_reference_lyrics_text(&mut self, cx: &mut Context<Self>) {
        let content = self
            .selected_song()
            .and_then(|song| song.generation_hints.reference_lyrics.clone())
            .unwrap_or_default();
        let read_only = !self.generation_options_editable();
        self.text_inputs.reference_lyrics.update(cx, |input, _| {
            if input.content_text() != content {
                input.set_content(&content);
            }
            input.set_read_only(read_only);
        });
    }

    pub(crate) fn clear_reference_lyrics(&mut self, cx: &mut Context<Self>) {
        self.change_generation_options(|options| options.reference_lyrics = None, cx);
        self.sync_reference_lyrics_text(cx);
    }

    pub(crate) fn open_reference_lyrics_picker(&mut self, cx: &mut Context<Self>) {
        let Some(song_id) = self.selected_song_id else {
            return;
        };
        let dialog = rfd::AsyncFileDialog::new()
            .add_filter(self.text("reference-lyrics"), &["txt", "lrc"])
            .pick_file();
        cx.spawn(async move |this, cx| {
            if let Some(file) = dialog.await {
                let path = file.path().to_path_buf();
                let _ = this.update(cx, |app, cx| app.load_reference_lyrics(song_id, path, cx));
            }
        })
        .detach();
    }

    pub(crate) fn load_dropped_reference_lyrics(
        &mut self,
        paths: &[PathBuf],
        cx: &mut Context<Self>,
    ) -> bool {
        let text_file = paths.iter().find(|path| {
            path.extension()
                .and_then(|extension| extension.to_str())
                .is_some_and(|extension| {
                    ["txt", "lrc"]
                        .iter()
                        .any(|supported| extension.eq_ignore_ascii_case(supported))
                })
        });
        match (self.selected_song_id, text_file) {
            (Some(song_id), Some(path)) => {
                self.load_reference_lyrics(song_id, path.clone(), cx);
                true
            }
            _ => false,
        }
    }

    fn load_reference_lyrics(&mut self, song_id: Uuid, path: PathBuf, cx: &mut Context<Self>) {
        match std::fs::read_to_string(&path) {
            Ok(text) => {
                let text = text.replace("\r\n", "\n").replace('\r', "\n");
                if let Some(song) = self
                    .song_mut(song_id)
                    .filter(|song| !song.status.is_actively_generating())
                {
                    song.generation_hints.reference_lyrics =
                        (!text.trim().is_empty()).then_some(text);
                }
                self.sync_reference_lyrics_text(cx);
            }
            Err(error) => {
                self.log_runtime_error(format!("failed to load reference lyrics: {error}"), cx);
                self.notify_user(
                    NotificationKind::Error,
                    self.text_with("reference-lyrics-failed", &[("reason", &error.to_string())]),
                    cx,
                );
            }
        }
        cx.notify();
    }
}
