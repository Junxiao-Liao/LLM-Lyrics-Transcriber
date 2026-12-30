use crate::application::LyricsTranscriberApp;
use crate::controls::{body_text, caption_text, checkbox, chip_with_id, pressable, section_title};
use crate::icons::{icon, Icon};
use crate::songs::song_title;
use crate::theme::{with_alpha, Theme};
use gpui::{div, prelude::*, px, AnyElement, Context, Rgba, SharedString};
use lyrics_core::song_queue::{AudioEmbeddingTarget, SongQueueStatus};

const FILE_NAME_PARTS: [(&str, &str); 4] = [
    ("{filename}", "file-name"),
    ("{title}", "title"),
    ("{artist}", "artist"),
    ("{album}", "album"),
];

impl LyricsTranscriberApp {
    pub(crate) fn export_panel(&self, theme: Theme, cx: &mut Context<Self>) -> AnyElement {
        let copies = self.settings.export_preferences.needs_output_directory();
        div()
            .flex()
            .flex_col()
            .gap_5()
            .child(self.export_destination_choice(theme, cx))
            .child(self.export_output_choice(theme, copies, cx))
            .when(copies, |element| {
                element.child(self.output_file_name_choice(theme, cx))
            })
            .child(self.export_song_choice(theme, cx))
            .into_any_element()
    }

    fn export_destination_choice(&self, theme: Theme, cx: &mut Context<Self>) -> AnyElement {
        div()
            .flex()
            .gap_2()
            .child(self.export_destination_card(
                theme,
                AudioEmbeddingTarget::WriteCopyToDirectory,
                cx,
            ))
            .child(self.export_destination_card(theme, AudioEmbeddingTarget::EmbedInPlace, cx))
            .into_any_element()
    }

    fn export_destination_card(
        &self,
        theme: Theme,
        target: AudioEmbeddingTarget,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let copies = target == AudioEmbeddingTarget::WriteCopyToDirectory;
        let selected = self.settings.export_preferences.needs_output_directory() == copies;
        let (id, label_key, highlight) = if copies {
            ("export-copies", "copy-to-folder", theme.accent_text)
        } else {
            ("export-in-place", "edit-originals", theme.status_warning)
        };
        let illustration_color = if selected {
            highlight
        } else {
            theme.text_secondary
        };
        pressable(
            div()
                .id(id)
                .flex_1()
                .min_w_0()
                .px_2()
                .py_4()
                .flex()
                .flex_col()
                .items_center()
                .gap_3()
                .rounded(px(12.0))
                .border_1()
                .border_color(if selected {
                    highlight
                } else {
                    theme.border_default
                })
                .when(selected, |element| element.bg(with_alpha(highlight, 0.12)))
                .when(!selected, |element| {
                    element.hover(move |style| style.bg(theme.elevated))
                })
                .child(if copies {
                    copy_illustration(theme, illustration_color)
                } else {
                    in_place_illustration(theme, illustration_color)
                })
                .child(body_text(theme, self.text(label_key)).text_center()),
            theme,
            true,
            cx.listener(move |this, _, _, cx| {
                this.change_export_preferences(
                    |preferences| preferences.audio_embedding_target = target,
                    cx,
                )
            }),
        )
        .into_any_element()
    }

    fn export_output_choice(
        &self,
        theme: Theme,
        copies: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let preferences = &self.settings.export_preferences;
        let nothing_chosen = !preferences.embed_into_audio && !preferences.write_lrc_files;
        div()
            .flex()
            .flex_col()
            .when(nothing_chosen, |element| {
                element
                    .rounded(px(10.0))
                    .border_1()
                    .border_color(theme.status_warning)
            })
            .child(checkbox(
                theme,
                "embed-into-audio",
                preferences.embed_into_audio,
                output_label(theme, Icon::MusicNote, self.text("inside-the-song")),
                cx.listener(|this, _, _, cx| {
                    this.change_export_preferences(
                        |preferences| preferences.embed_into_audio = !preferences.embed_into_audio,
                        cx,
                    )
                }),
            ))
            .child(checkbox(
                theme,
                "write-lrc-files",
                preferences.write_lrc_files,
                output_label(theme, Icon::FileText, self.text("lrc-file")),
                cx.listener(|this, _, _, cx| {
                    this.change_export_preferences(
                        |preferences| preferences.write_lrc_files = !preferences.write_lrc_files,
                        cx,
                    )
                }),
            ))
            .when(!copies && preferences.embed_into_audio, |element| {
                element.child(checkbox(
                    theme,
                    "keep-backup",
                    preferences.create_backup_before_in_place_edit,
                    output_label(theme, Icon::Copy, self.text("keep-backup")),
                    cx.listener(|this, _, _, cx| {
                        this.change_export_preferences(
                            |preferences| {
                                preferences.create_backup_before_in_place_edit =
                                    !preferences.create_backup_before_in_place_edit
                            },
                            cx,
                        )
                    }),
                ))
            })
            .into_any_element()
    }

    fn output_file_name_choice(&self, theme: Theme, cx: &mut Context<Self>) -> AnyElement {
        let preview = if self.output_file_name_pattern_invalid {
            Some((
                self.text("file-name-pattern-invalid").to_string(),
                theme.status_error,
            ))
        } else {
            self.exported_file_name_preview()
                .map(|file_name| (file_name, theme.text_secondary))
        };
        div()
            .flex()
            .flex_col()
            .gap_2()
            .child(section_title(theme, self.text("file-name")))
            .child(self.text_inputs.output_file_name_pattern.clone())
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap_1()
                    .children(FILE_NAME_PARTS.map(|(placeholder, label_key)| {
                        chip_with_id(
                            theme,
                            format!("insert-{placeholder}").into(),
                            self.text(label_key).into(),
                            false,
                            cx.listener(move |this, _, window, cx| {
                                this.text_inputs
                                    .output_file_name_pattern
                                    .update(cx, |input, cx| {
                                        input.insert_at_cursor(placeholder, window, cx)
                                    });
                            }),
                        )
                        .h(theme.control_size(26.0))
                        .px_2()
                        .text_size(theme.small_text_size())
                    })),
            )
            .children(preview.map(|(text, color)| {
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(icon(Icon::ArrowRight, theme.control_size(14.0), color))
                    .child(
                        caption_text(theme, text)
                            .flex_1()
                            .min_w_0()
                            .text_color(color),
                    )
            }))
            .into_any_element()
    }

    fn export_song_choice(&self, theme: Theme, cx: &mut Context<Self>) -> AnyElement {
        let exportable = self.exportable_songs();
        let chosen_count = self.songs_chosen_for_export().len();
        let header = (exportable.len() > 1).then(|| {
            checkbox(
                theme,
                "choose-all-songs",
                chosen_count == exportable.len(),
                section_title(
                    theme,
                    self.text_with(
                        "songs-chosen",
                        &[
                            ("chosen", &chosen_count.to_string()),
                            ("total", &exportable.len().to_string()),
                        ],
                    ),
                )
                .into_any_element(),
                cx.listener(|this, _, _, cx| this.toggle_all_song_exports(cx)),
            )
        });
        let rows = exportable
            .into_iter()
            .map(|song| {
                let song_id = song.id;
                let exported = song.status == SongQueueStatus::Exported;
                checkbox(
                    theme,
                    SharedString::from(format!("export-song-{song_id}")),
                    self.export_selected_song_ids.contains(&song_id),
                    div()
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .items_center()
                        .gap_2()
                        .child(
                            body_text(theme, song_title(song))
                                .flex_1()
                                .min_w_0()
                                .truncate(),
                        )
                        .when(exported, |element| {
                            element.child(icon(
                                Icon::ExportedCircle,
                                theme.control_size(16.0),
                                theme.status_success,
                            ))
                        })
                        .into_any_element(),
                    cx.listener(move |this, _, _, cx| this.toggle_song_export(song_id, cx)),
                )
            })
            .collect::<Vec<_>>();
        div()
            .flex()
            .flex_col()
            .pt_3()
            .border_t_1()
            .border_color(theme.border_subtle)
            .children(header)
            .children(rows)
            .into_any_element()
    }
}

fn output_label(theme: Theme, icon_name: Icon, label: &'static str) -> AnyElement {
    div()
        .flex_1()
        .min_w_0()
        .flex()
        .items_center()
        .gap_2()
        .child(icon(
            icon_name,
            theme.control_size(16.0),
            theme.text_secondary,
        ))
        .child(body_text(theme, label))
        .into_any_element()
}

fn copy_illustration(theme: Theme, color: Rgba) -> AnyElement {
    div()
        .flex()
        .items_center()
        .gap_1()
        .child(icon(
            Icon::MusicNote,
            theme.control_size(22.0),
            with_alpha(color, 0.75),
        ))
        .child(icon(Icon::ArrowRight, theme.control_size(14.0), color))
        .child(icon(Icon::FolderCopy, theme.control_size(28.0), color))
        .into_any_element()
}

fn in_place_illustration(theme: Theme, color: Rgba) -> AnyElement {
    div()
        .flex()
        .items_center()
        .gap_1()
        .child(icon(Icon::MusicNote, theme.control_size(28.0), color))
        .child(icon(
            Icon::Pencil,
            theme.control_size(18.0),
            with_alpha(color, 0.85),
        ))
        .into_any_element()
}
