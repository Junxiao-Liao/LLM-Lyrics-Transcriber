use crate::application::{LyricsTranscriberApp, OpenMenu};
use crate::controls::{icon_button, menu_row, popover, IconButton};
use crate::icons::Icon;
use crate::notifications::{NotificationAction, NotificationKind};
use crate::songs::song_file_stem;
use crate::theme::Theme;
use gpui::{div, prelude::*, Anchor, AnyElement, ClipboardItem, Context};
use lyrics_core::synced_lyrics::{format_lrc, format_plain_text};
use lyrics_storage::atomic_file::write_bytes_atomically;
use std::path::PathBuf;

#[derive(Clone, Copy)]
enum LyricFileFormat {
    SyncedLyrics,
    PlainText,
}

impl LyricFileFormat {
    fn extension(self) -> &'static str {
        match self {
            Self::SyncedLyrics => "lrc",
            Self::PlainText => "txt",
        }
    }
}

impl LyricsTranscriberApp {
    pub(crate) fn save_lyrics_button(&self, theme: Theme, cx: &mut Context<Self>) -> AnyElement {
        let menu_open = self.open_menu == Some(OpenMenu::SaveLyrics);
        div()
            .flex()
            .flex_col()
            .items_end()
            .child(icon_button(
                theme,
                IconButton::new("save-lyrics-menu", Icon::Copy, self.text("copy-or-save"))
                    .enabled(self.selected_lyrics_are_editable())
                    .selected(menu_open)
                    .tooltip_hidden(menu_open),
                cx.listener(|this, _, _, cx| {
                    this.open_menu = Some(OpenMenu::SaveLyrics);
                    cx.notify();
                }),
            ))
            .when(menu_open, |element| {
                element.child(div().size_0().child(self.save_lyrics_menu(theme, cx)))
            })
            .into_any_element()
    }

    fn save_lyrics_menu(&self, theme: Theme, cx: &mut Context<Self>) -> AnyElement {
        let content = div()
            .min_w(theme.panel_size(220.0))
            .flex()
            .flex_col()
            .child(menu_row(
                theme,
                "copy-synced-lyrics",
                Some(Icon::Copy),
                self.text("copy-lrc"),
                false,
                cx.listener(|this, _, _, cx| {
                    this.copy_selected_lyrics(LyricFileFormat::SyncedLyrics, cx)
                }),
            ))
            .child(menu_row(
                theme,
                "copy-plain-lyrics",
                Some(Icon::FileText),
                self.text("copy-text"),
                false,
                cx.listener(|this, _, _, cx| {
                    this.copy_selected_lyrics(LyricFileFormat::PlainText, cx)
                }),
            ))
            .child(menu_row(
                theme,
                "save-synced-lyrics",
                Some(Icon::ExportTray),
                self.text("save-lrc-as"),
                false,
                cx.listener(|this, _, _, cx| {
                    this.save_selected_lyrics(LyricFileFormat::SyncedLyrics, cx)
                }),
            ))
            .child(menu_row(
                theme,
                "save-plain-lyrics",
                Some(Icon::ExportTray),
                self.text("save-text-as"),
                false,
                cx.listener(|this, _, _, cx| {
                    this.save_selected_lyrics(LyricFileFormat::PlainText, cx)
                }),
            ))
            .child(menu_row(
                theme,
                "show-song-in-folder",
                Some(Icon::Folder),
                self.text("show-in-folder"),
                false,
                cx.listener(|this, _, _, cx| this.show_selected_song_in_folder(cx)),
            ))
            .into_any_element();
        popover(
            theme,
            &self.floating_layer_focus_handle,
            Anchor::TopRight,
            content,
            cx.listener(|this, _, _, cx| {
                this.open_menu = None;
                cx.notify();
            }),
        )
    }

    fn formatted_selected_lyrics(&self, format: LyricFileFormat) -> Option<String> {
        self.selected_song().and_then(|song| {
            song.editable_lyrics().map(|lyrics| match format {
                LyricFileFormat::SyncedLyrics => format_lrc(&lyrics, Some(&song.metadata)),
                LyricFileFormat::PlainText => format_plain_text(&lyrics),
            })
        })
    }

    fn copy_selected_lyrics(&mut self, format: LyricFileFormat, cx: &mut Context<Self>) {
        self.open_menu = None;
        if let Some(text) = self.formatted_selected_lyrics(format) {
            cx.write_to_clipboard(ClipboardItem::new_string(text));
            self.notify_user(NotificationKind::Success, self.text("lyrics-copied"), cx);
        }
    }

    fn save_selected_lyrics(&mut self, format: LyricFileFormat, cx: &mut Context<Self>) {
        self.open_menu = None;
        let Some(text) = self.formatted_selected_lyrics(format) else {
            return;
        };
        let file_stem = self.selected_song().map(song_file_stem).unwrap_or_default();
        let extension = format.extension();
        let dialog = rfd::AsyncFileDialog::new()
            .add_filter(format!(".{extension}"), &[extension])
            .set_file_name(format!("{file_stem}.{extension}"))
            .save_file();
        cx.spawn(async move |this, cx| {
            if let Some(file) = dialog.await {
                let path = file.path().to_path_buf();
                let result = write_bytes_atomically(&path, text.as_bytes())
                    .map_err(|error| format!("{error:#}"));
                let _ = this.update(cx, |app, cx| app.report_saved_lyrics(path, result, cx));
            }
        })
        .detach();
    }

    fn report_saved_lyrics(
        &mut self,
        path: PathBuf,
        result: Result<(), String>,
        cx: &mut Context<Self>,
    ) {
        match result {
            Ok(()) => {
                let folder = path.parent().map(PathBuf::from);
                self.notify_user_with_action(
                    NotificationKind::Success,
                    self.text("lyrics-saved"),
                    folder.map(NotificationAction::OpenFolder),
                    cx,
                );
            }
            Err(error) => {
                self.log_runtime_error(format!("failed to save lyrics: {error}"), cx);
                self.notify_user(
                    NotificationKind::Error,
                    self.text_with("lyrics-save-failed", &[("reason", &error)]),
                    cx,
                );
            }
        }
    }

    fn show_selected_song_in_folder(&mut self, cx: &mut Context<Self>) {
        self.open_menu = None;
        let folder = self.selected_song().and_then(|song| {
            song.last_embedded_path
                .as_ref()
                .unwrap_or(&song.source_path)
                .parent()
                .map(PathBuf::from)
        });
        if let Some(folder) = folder {
            self.open_storage_path(folder, cx);
        }
        cx.notify();
    }
}
