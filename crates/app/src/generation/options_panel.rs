use crate::application::{LyricsTranscriberApp, OpenMenu};
use crate::controls::{
    body_text, button_with_icon, caption_text, icon_button, menu_row, popover, pressable,
    segmented_control, switch, ButtonTone, IconButton,
};
use crate::icons::{icon, Icon};
use crate::songs::{song_artist, song_title};
use crate::theme::Theme;
use gpui::{div, prelude::*, px, Anchor, AnyElement, Context, ExternalPaths};
use lyrics_core::api_provider::AudioApiProtocol;
use lyrics_core::song_queue::{LanguageScriptHint, SongQueueItem, TimestampAlignmentMode};

impl LyricsTranscriberApp {
    pub(crate) fn generation_options_panel(
        &self,
        theme: Theme,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let Some(song) = self.selected_song() else {
            return div().into_any_element();
        };
        let timing_selectable = self.active_profile().is_none_or(|profile| {
            !matches!(
                profile.protocol,
                AudioApiProtocol::OpenAiCompatibleTranscription
            )
        });
        let song_id = song.id;
        let has_lyrics = song.editable_lyrics().is_some();
        div()
            .flex()
            .flex_col()
            .gap_5()
            .child(self.language_choice(theme, song, cx))
            .child(self.track_metadata_choice(theme, song, cx))
            .when(timing_selectable, |element| {
                element.child(self.timing_choice(theme, song, cx))
            })
            .when(self.songs.len() > 1, |element| {
                element.child(button_with_icon(
                    theme,
                    "use-options-for-all",
                    Icon::Copy,
                    self.text("use-for-all-songs"),
                    ButtonTone::Ghost,
                    true,
                    cx.listener(|this, _, _, cx| this.use_generation_options_for_all_songs(cx)),
                ))
            })
            .child(self.reference_lyrics_area(theme, song, cx))
            .when(has_lyrics, |element| {
                element.child(button_with_icon(
                    theme,
                    "generate-again",
                    Icon::Redo,
                    self.text("generate-again"),
                    ButtonTone::Secondary,
                    !self.work_is_running(),
                    cx.listener(move |this, _, _, cx| this.start_generation(&[song_id], cx)),
                ))
            })
            .into_any_element()
    }

    fn language_choice(
        &self,
        theme: Theme,
        song: &SongQueueItem,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let menu_open = self.open_menu == Some(OpenMenu::OutputLanguage);
        let selected = song.generation_hints.language_hint;
        let trigger = pressable(
            div()
                .id("output-language")
                .w_full()
                .h(theme.control_size(36.0))
                .px_3()
                .flex()
                .items_center()
                .gap_3()
                .rounded(px(9.0))
                .border_1()
                .border_color(if menu_open {
                    theme.accent_text
                } else {
                    theme.border_default
                })
                .hover(move |style| style.bg(theme.elevated))
                .text_size(theme.body_text_size())
                .child(icon(
                    Icon::Globe,
                    theme.control_size(18.0),
                    theme.text_secondary,
                ))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .truncate()
                        .child(self.text(selected.localization_key())),
                )
                .child(icon(
                    Icon::ChevronDown,
                    theme.control_size(16.0),
                    theme.text_secondary,
                )),
            theme,
            self.generation_options_editable(),
            cx.listener(|this, _, _, cx| {
                this.open_menu = Some(OpenMenu::OutputLanguage);
                cx.notify();
            }),
        );
        div()
            .flex()
            .flex_col()
            .gap_2()
            .child(body_text(theme, self.text("song-language")))
            .child(div().child(trigger).when(menu_open, |element| {
                element.child(self.language_menu(theme, selected, cx))
            }))
            .into_any_element()
    }

    fn language_menu(
        &self,
        theme: Theme,
        selected: LanguageScriptHint,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let rows = LanguageScriptHint::ALL.iter().copied().map(|language| {
            menu_row(
                theme,
                format!("language-{}", language.localization_key()),
                None,
                self.text(language.localization_key()),
                language == selected,
                cx.listener(move |this, _, _, cx| {
                    this.open_menu = None;
                    this.change_generation_options(|options| options.language_hint = language, cx);
                }),
            )
        });
        let content = div()
            .id("language-menu")
            .w(theme.panel_size(276.0))
            .max_h(theme.panel_size(380.0))
            .overflow_y_scroll()
            .children(rows)
            .into_any_element();
        div()
            .size_0()
            .child(popover(
                theme,
                &self.floating_layer_focus_handle,
                Anchor::TopLeft,
                content,
                cx.listener(|this, _, _, cx| {
                    this.open_menu = None;
                    cx.notify();
                }),
            ))
            .into_any_element()
    }

    fn track_metadata_choice(
        &self,
        theme: Theme,
        song: &SongQueueItem,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let tags_available = song.metadata.title.is_some() || song.metadata.artist.is_some();
        let sent = song.generation_hints.include_track_metadata && tags_available;
        let tags = if tags_available {
            [song_artist(song), Some(song_title(song))]
                .into_iter()
                .flatten()
                .collect::<Vec<_>>()
                .join(" – ")
        } else {
            self.text("no-track-metadata").to_string()
        };
        div()
            .flex()
            .items_center()
            .gap_3()
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(body_text(theme, self.text("use-title-and-artist")))
                    .child(
                        caption_text(theme, tags)
                            .line_clamp(2)
                            .when(!sent, |element| element.opacity(0.6)),
                    ),
            )
            .child(switch(
                theme,
                "use-title-and-artist",
                sent,
                tags_available && self.generation_options_editable(),
                cx.listener(|this, _, _, cx| {
                    this.change_generation_options(
                        |options| options.include_track_metadata = !options.include_track_metadata,
                        cx,
                    )
                }),
            ))
            .into_any_element()
    }

    fn timing_choice(
        &self,
        theme: Theme,
        song: &SongQueueItem,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let choices = [
            (TimestampAlignmentMode::Auto, "timing-automatic"),
            (TimestampAlignmentMode::SinglePass, "timing-one-piece"),
            (TimestampAlignmentMode::ChunkedWindows, "timing-split"),
        ]
        .into_iter()
        .map(|(mode, key)| {
            (
                mode,
                self.text(key).into(),
                Some(self.text(&format!("{key}-tooltip")).into()),
            )
        })
        .collect();
        div()
            .flex()
            .flex_col()
            .gap_2()
            .child(body_text(theme, self.text("timing")))
            .child(segmented_control(
                theme,
                "timing",
                choices,
                song.generation_hints.timestamp_alignment_mode,
                self.generation_options_editable(),
                cx.listener(|this, mode: &TimestampAlignmentMode, _, cx| {
                    let mode = *mode;
                    this.change_generation_options(
                        |options| options.timestamp_alignment_mode = mode,
                        cx,
                    )
                }),
            ))
            .into_any_element()
    }

    fn reference_lyrics_area(
        &self,
        theme: Theme,
        song: &SongQueueItem,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let editable = self.generation_options_editable();
        let has_reference = song.generation_hints.reference_lyrics.is_some();
        div()
            .id("reference-lyrics-area")
            .flex()
            .flex_col()
            .gap_2()
            .rounded(px(10.0))
            .drag_over::<ExternalPaths>(move |style, _, _, _| style.bg(theme.accent_subtle))
            .on_drop(cx.listener(|this, paths: &ExternalPaths, _, cx| {
                cx.stop_propagation();
                if !this.load_dropped_reference_lyrics(paths.paths(), cx) {
                    this.add_song_paths(paths.paths().to_vec(), cx);
                }
            }))
            .child(
                div()
                    .flex()
                    .items_center()
                    .child(
                        div()
                            .flex_1()
                            .child(body_text(theme, self.text("reference-lyrics"))),
                    )
                    .when(has_reference, |element| {
                        element.child(icon_button(
                            theme,
                            IconButton::new(
                                "clear-reference-lyrics",
                                Icon::X,
                                self.text("clear-reference-lyrics"),
                            )
                            .enabled(editable),
                            cx.listener(|this, _, _, cx| this.clear_reference_lyrics(cx)),
                        ))
                    })
                    .child(icon_button(
                        theme,
                        IconButton::new(
                            "open-reference-lyrics",
                            Icon::FileText,
                            self.text("open-reference-lyrics"),
                        )
                        .enabled(editable),
                        cx.listener(|this, _, _, cx| this.open_reference_lyrics_picker(cx)),
                    )),
            )
            .child(self.text_inputs.reference_lyrics.clone())
            .into_any_element()
    }
}
