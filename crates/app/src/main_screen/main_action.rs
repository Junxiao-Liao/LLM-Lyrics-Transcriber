use super::SidePanel;
use crate::application::LyricsTranscriberApp;
use crate::controls::{
    button_with_icon, icon_button, pressable, tooltip_with_shortcut, ButtonTone, IconButton,
};
use crate::generation::BatchKind;
use crate::icons::{icon, turning_ring, Icon};
use crate::theme::{with_alpha, Theme};
use gpui::{div, prelude::*, px, AnyElement, Context};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum MainAction {
    AddSongs,
    SetUpModel,
    Generate {
        song_count: usize,
    },
    OpenExport {
        song_count: usize,
    },
    ExportCopies {
        song_count: usize,
    },
    ChangeOriginals {
        song_count: usize,
    },
    SaveLrcBesideSongs {
        song_count: usize,
    },
    Stop {
        finished_count: usize,
        song_count: usize,
    },
}

struct SongCounts {
    songs: usize,
    waiting: usize,
    next_generation: usize,
    exportable: usize,
    chosen_for_export: usize,
}

impl LyricsTranscriberApp {
    fn song_counts(&self) -> SongCounts {
        SongCounts {
            songs: self.songs.len(),
            waiting: self
                .songs
                .iter()
                .filter(|song| self.song_awaits_generation(song))
                .count(),
            next_generation: self.songs_for_next_generation().len(),
            exportable: self.exportable_songs().len(),
            chosen_for_export: self.songs_chosen_for_export().len(),
        }
    }

    fn running_work_action(&self) -> Option<MainAction> {
        if let Some((_, song_ids)) = &self.running_batch {
            let finished_count = song_ids
                .iter()
                .filter_map(|song_id| self.song(*song_id))
                .filter(|song| {
                    !song.status.is_active()
                        && song.status != lyrics_core::song_queue::SongQueueStatus::Queued
                })
                .count();
            return Some(MainAction::Stop {
                finished_count: self.finished_in_running_batch(finished_count),
                song_count: song_ids.len(),
            });
        }
        self.refining_song_id.map(|_| MainAction::Stop {
            finished_count: 0,
            song_count: 1,
        })
    }

    fn finished_in_running_batch(&self, finished_count: usize) -> usize {
        match &self.running_batch {
            Some((BatchKind::Export, song_ids)) => song_ids
                .iter()
                .filter_map(|song_id| self.song(*song_id))
                .filter(|song| song.status == lyrics_core::song_queue::SongQueueStatus::Exported)
                .count(),
            _ => finished_count,
        }
    }

    fn main_action(&self, model_ready: bool) -> MainAction {
        let counts = self.song_counts();
        if let Some(action) = self.running_work_action() {
            return action;
        }
        if counts.songs == 0 {
            return MainAction::AddSongs;
        }
        if self.open_side_panel == Some(SidePanel::Export) && counts.exportable > 0 {
            let song_count = counts.chosen_for_export;
            let preferences = &self.settings.export_preferences;
            return if preferences.needs_output_directory() {
                MainAction::ExportCopies { song_count }
            } else if preferences.write_lrc_files && !preferences.embed_into_audio {
                MainAction::SaveLrcBesideSongs { song_count }
            } else {
                MainAction::ChangeOriginals { song_count }
            };
        }
        if counts.waiting > 0 || counts.exportable == 0 {
            if model_ready {
                MainAction::Generate {
                    song_count: counts.next_generation,
                }
            } else {
                MainAction::SetUpModel
            }
        } else {
            MainAction::OpenExport {
                song_count: counts.chosen_for_export,
            }
        }
    }

    fn secondary_action(&self, main_action: MainAction, model_ready: bool) -> Option<MainAction> {
        let counts = self.song_counts();
        match main_action {
            MainAction::Generate { .. } | MainAction::SetUpModel if counts.exportable > 0 => {
                Some(MainAction::OpenExport {
                    song_count: counts.chosen_for_export,
                })
            }
            MainAction::OpenExport { .. } if counts.next_generation > 0 && model_ready => {
                Some(MainAction::Generate {
                    song_count: counts.next_generation,
                })
            }
            _ => None,
        }
    }

    pub(super) fn main_action_buttons(
        &self,
        theme: Theme,
        narrow: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let model_ready = self.model_connection_is_ready();
        let main_action = self.main_action(model_ready);
        let secondary_action = self.secondary_action(main_action, model_ready);
        div()
            .flex_none()
            .flex()
            .items_center()
            .gap_2()
            .children(
                secondary_action.map(|action| {
                    self.action_button(theme, action, ButtonTone::Secondary, narrow, cx)
                }),
            )
            .child(self.action_button(theme, main_action, ButtonTone::Primary, false, cx))
            .into_any_element()
    }

    fn action_button(
        &self,
        theme: Theme,
        action: MainAction,
        tone: ButtonTone,
        icon_only: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        if let MainAction::Stop {
            finished_count,
            song_count,
        } = action
        {
            return self.stop_button(theme, finished_count, song_count, cx);
        }
        let (icon_name, label, shortcut) = match action {
            MainAction::AddSongs => (
                Icon::AddNote,
                self.text("add-songs").to_string(),
                "secondary-i",
            ),
            MainAction::SetUpModel => (
                Icon::Key,
                self.text("set-up-model").to_string(),
                "secondary-g",
            ),
            MainAction::Generate { song_count } => (
                Icon::Sparkles,
                self.counted_label("generate", song_count),
                "secondary-g",
            ),
            MainAction::OpenExport { song_count } => (
                Icon::ExportTray,
                if song_count == 0 {
                    self.text("export-options").to_string()
                } else {
                    self.counted_label("export", song_count)
                },
                "secondary-e",
            ),
            MainAction::ExportCopies { song_count } => (
                Icon::FolderCopy,
                self.counted_label("export-to-folder", song_count),
                "secondary-e",
            ),
            MainAction::ChangeOriginals { song_count } => (
                Icon::Pencil,
                self.counted_label("change-originals", song_count),
                "secondary-e",
            ),
            MainAction::SaveLrcBesideSongs { song_count } => (
                Icon::FileText,
                self.counted_text("save-lrc-beside-songs", song_count),
                "secondary-e",
            ),
            MainAction::Stop { .. } => (
                Icon::Stop,
                self.text("stop").to_string(),
                "secondary-shift-c",
            ),
        };
        let enabled = match action {
            MainAction::Generate { song_count } => song_count > 0,
            MainAction::ExportCopies { .. }
            | MainAction::ChangeOriginals { .. }
            | MainAction::SaveLrcBesideSongs { .. } => self.export_can_start(),
            _ => true,
        };
        let run_action = cx.listener(move |this: &mut Self, _: &gpui::ClickEvent, window, cx| {
            match action {
                MainAction::AddSongs => this.open_file_picker(cx),
                MainAction::SetUpModel => this.open_model_setup(cx),
                MainAction::Generate { .. } => this.start_batch_generation(cx),
                MainAction::OpenExport { .. } => this.open_export_panel(cx),
                MainAction::ExportCopies { .. }
                | MainAction::ChangeOriginals { .. }
                | MainAction::SaveLrcBesideSongs { .. } => this.start_export(cx),
                MainAction::Stop { .. } => this.stop_running_work(cx),
            }
            this.focus_main_screen(window, cx);
        });
        let id = format!("action-{icon_name:?}");
        if icon_only {
            return icon_button(
                theme,
                IconButton::new(id, icon_name, label)
                    .shortcut(shortcut)
                    .enabled(enabled),
                run_action,
            )
            .into_any_element();
        }
        button_with_icon(
            theme,
            id,
            icon_name,
            label.clone(),
            tone,
            enabled,
            run_action,
        )
        .h(theme.control_size(38.0))
        .tooltip(tooltip_with_shortcut(theme, label, shortcut))
        .into_any_element()
    }

    fn counted_label(&self, label_key: &str, song_count: usize) -> String {
        self.text_with(label_key, &[("count", &song_count.to_string())])
    }

    fn stop_button(
        &self,
        theme: Theme,
        finished_count: usize,
        song_count: usize,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let progress = (song_count > 1 && !self.batch_is_stopping)
            .then(|| format!("{finished_count} / {song_count}"));
        pressable(
            div()
                .id("stop-running-work")
                .h(theme.control_size(38.0))
                .pl(px(14.0))
                .pr(px(14.0))
                .flex()
                .items_center()
                .gap_2()
                .rounded(px(9.0))
                .bg(theme.accent_fill)
                .hover(move |style| style.bg(theme.accent_fill_hover))
                .text_color(theme.accent_ink)
                .text_size(theme.body_text_size())
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .whitespace_nowrap()
                .child(turning_ring(theme.control_size(16.0), theme.accent_ink))
                .children(progress)
                .when(self.batch_is_stopping, |element| {
                    element.opacity(0.7).child(self.text("stopping"))
                })
                .when(!self.batch_is_stopping, |element| {
                    element
                        .child(
                            div()
                                .w(px(1.0))
                                .h(theme.control_size(18.0))
                                .bg(with_alpha(theme.accent_ink, 0.3)),
                        )
                        .child(icon(Icon::Stop, theme.control_size(16.0), theme.accent_ink))
                        .child(self.text("stop"))
                })
                .tooltip(tooltip_with_shortcut(
                    theme,
                    self.text("stop"),
                    "secondary-shift-c",
                )),
            theme,
            !self.batch_is_stopping,
            cx.listener(|this, _, window, cx| {
                this.stop_running_work(cx);
                this.focus_main_screen(window, cx);
            }),
        )
        .into_any_element()
    }
}
